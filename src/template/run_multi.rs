use std::{collections::HashSet, fmt, io, process::ExitStatus};

use crate::template::{ANSI_BOLD, ANSI_ITALIC, ANSI_RESET, Day};

use super::{
    all_days,
    timings::{Timing, Timings},
};

pub fn run_multi(
    year: u16,
    days_to_run: &HashSet<Day>,
    is_release: bool,
    is_timed: bool,
) -> Option<Timings> {
    let mut timings: Vec<Timing> = Vec::with_capacity(days_to_run.len());

    let mut need_space = false;

    // NOTE: use non-duplicate, sorted day values.
    all_days()
        .filter(|day| days_to_run.contains(day))
        .for_each(|day| {
            if need_space {
                println!();
            }
            need_space = true;

            println!("{ANSI_BOLD}{year} Day {day}{ANSI_RESET}");
            println!("------");

            let output = match child_commands::run_solution(year, day, is_timed, is_release) {
                Ok(output) => output,
                Err(error) => {
                    eprintln!("Failed to run {year} day {day}: {error}");
                    std::process::exit(1);
                }
            };

            if output.is_empty() {
                println!("Not solved.");
            } else {
                let val = child_commands::parse_exec_time(&output, day);
                timings.push(val);
            }
        });

    if is_timed {
        let timings = Timings { data: timings };
        let total_millis = timings.total_millis();
        println!(
            "\n{ANSI_BOLD}Total (Run):{ANSI_RESET} {ANSI_ITALIC}{total_millis:.2}ms{ANSI_RESET}"
        );
        Some(timings)
    } else {
        None
    }
}

#[derive(Debug)]
pub enum Error {
    BrokenPipe,
    IO(io::Error),
    ReaderThread,
    Failed(ExitStatus),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BrokenPipe => write!(f, "Missing child output pipe"),
            Self::IO(error) => error.fmt(f),
            Self::ReaderThread => write!(f, "Child output reader failed"),
            Self::Failed(status) => write!(f, "Child process exited with {status}"),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::IO(e)
    }
}

/// All solutions live in isolated binaries.
/// This module encapsulates interaction with these binaries, both invoking them as well as parsing the timing output.
pub mod child_commands {
    use super::Error;
    use crate::template::{Day, paths};
    use std::{
        io::{BufRead, BufReader},
        process::{Command, Stdio},
        thread,
    };

    /// Run the solution bin for a given day
    pub fn run_solution(
        year: u16,
        day: Day,
        is_timed: bool,
        is_release: bool,
    ) -> Result<Vec<String>, Error> {
        // skip command invocation for days that have not been scaffolded yet.
        if !paths::source_path(paths::root(), year, day).exists() {
            return Ok(vec![]);
        }

        let bin_name = paths::bin_name(year, day);
        let mut args = vec!["run", "--quiet", "--bin", &bin_name];

        if is_release {
            args.push("--release");
        }

        if is_timed {
            // mirror `--time` flag to child invocations.
            args.push("--");
            args.push("--time");
        }

        // spawn child command with piped stdout/stderr.
        // forward output to stdout/stderr while grabbing stdout lines.

        let mut cmd = Command::new("cargo")
            .current_dir(paths::root())
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let stdout = BufReader::new(cmd.stdout.take().ok_or(super::Error::BrokenPipe)?);
        let stderr = BufReader::new(cmd.stderr.take().ok_or(super::Error::BrokenPipe)?);

        let mut output = vec![];

        let thread = thread::spawn(move || -> std::io::Result<()> {
            for line in stderr.lines() {
                eprintln!("{}", line?);
            }
            Ok(())
        });

        for line in stdout.lines() {
            let line = line?;
            println!("{line}");
            output.push(line);
        }

        thread.join().map_err(|_| Error::ReaderThread)??;
        let status = cmd.wait()?;
        if !status.success() {
            return Err(Error::Failed(status));
        }

        Ok(output)
    }

    pub fn parse_exec_time(output: &[String], day: Day) -> super::Timing {
        let mut timings = super::Timing {
            day,
            part_1: None,
            part_2: None,
            total_nanos: 0_f64,
        };

        output
            .iter()
            .filter_map(|l| {
                if !l.contains(" samples)") {
                    return None;
                }

                let Some((timing_str, nanos)) = parse_time(l) else {
                    eprintln!("Could not parse timings from line: {l}");
                    return None;
                };

                let part = l.split(':').next()?;
                Some((part, timing_str, nanos))
            })
            .for_each(|(part, timing_str, nanos)| {
                if part.contains("Part 1") {
                    timings.part_1 = Some(timing_str.into());
                } else if part.contains("Part 2") {
                    timings.part_2 = Some(timing_str.into());
                }

                timings.total_nanos += nanos;
            });

        timings
    }

    fn parse_to_float(s: &str, postfix: &str) -> Option<f64> {
        s.split(postfix).next()?.parse().ok()
    }

    fn parse_time(line: &str) -> Option<(&str, f64)> {
        // for possible time formats, see: https://github.com/rust-lang/rust/blob/1.64.0/library/core/src/time.rs#L1176-L1200
        let str_timing = line
            .split(" samples)")
            .next()?
            .split('(')
            .next_back()?
            .split('@')
            .next()?
            .trim();

        let parsed_timing = match str_timing {
            s if s.contains("ns") => s.split("ns").next()?.parse::<f64>().ok(),
            s if s.contains("µs") => parse_to_float(s, "µs").map(|x| x * 1000_f64),
            s if s.contains("ms") => parse_to_float(s, "ms").map(|x| x * 1_000_000_f64),
            s => parse_to_float(s, "s").map(|x| x * 1_000_000_000_f64),
        }?;

        Some((str_timing, parsed_timing))
    }

    /// Copied from <https://github.com/rust-lang/rust/blob/1.64.0/library/std/src/macros.rs#L328-L333>.
    #[cfg(test)]
    macro_rules! assert_approx_eq {
        ($a:expr, $b:expr) => {{
            let (a, b) = (&$a, &$b);
            assert!(
                (*a - *b).abs() < 1.0e-6,
                "{} is not approximately equal to {}",
                *a,
                *b
            );
        }};
    }

    #[cfg(test)]
    mod tests {
        use super::parse_exec_time;

        use crate::day;

        #[test]
        fn parses_execution_times() {
            let res = parse_exec_time(
                &[
                    "Part 1: 0 (74.13ns @ 100000 samples)".into(),
                    "Part 2: 10 (74.13ms @ 99999 samples)".into(),
                    String::new(),
                ],
                day!(1),
            );
            assert_approx_eq!(res.total_nanos, 74_130_074.13_f64);
            assert_eq!(res.part_1.unwrap(), "74.13ns");
            assert_eq!(res.part_2.unwrap(), "74.13ms");
        }

        #[test]
        fn parses_with_patterns_in_input() {
            let res = parse_exec_time(
                &[
                    "Part 1: @ @ @ ( ) ms (2s @ 5 samples)".into(),
                    "Part 2: 10s (100ms @ 1 samples)".into(),
                    String::new(),
                ],
                day!(1),
            );
            assert_approx_eq!(res.total_nanos, 2_100_000_000_f64);
            assert_eq!(res.part_1.unwrap(), "2s");
            assert_eq!(res.part_2.unwrap(), "100ms");
        }

        #[test]
        fn parses_missing_parts() {
            let res = parse_exec_time(
                &[
                    "Part 1: ✖        ".into(),
                    "Part 2: ✖        ".into(),
                    String::new(),
                ],
                day!(1),
            );
            assert_approx_eq!(res.total_nanos, 0_f64);
            assert!(res.part_1.is_none());
            assert!(res.part_2.is_none());
        }
    }
}
