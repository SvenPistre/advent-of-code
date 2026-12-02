/// Wrapper module around the "aoc-cli" command-line.
use std::{
    fmt::Display,
    fs, io,
    process::{Command, Output, Stdio},
};

use crate::template::{Day, paths};

#[derive(Debug)]
pub enum AocCommandError {
    CommandNotFound,
    CommandNotCallable,
    BadExitStatus(Output),
    IO(io::Error),
}

impl Display for AocCommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CommandNotFound => write!(f, "aoc-cli is not present in environment."),
            Self::CommandNotCallable => write!(f, "aoc-cli could not be called."),
            Self::BadExitStatus(_) => {
                write!(f, "aoc-cli exited with a non-zero status.")
            }
            Self::IO(error) => write!(f, "Failed to prepare data directory: {error}"),
        }
    }
}

#[expect(
    clippy::missing_errors_doc,
    reason = "This is code from the template repo"
)]
pub fn check() -> Result<(), AocCommandError> {
    Command::new("aoc")
        .arg("-V")
        .output()
        .map_err(|_| AocCommandError::CommandNotFound)?;
    Ok(())
}

#[expect(
    clippy::missing_errors_doc,
    reason = "This is code from the template repo"
)]
pub fn read(year: u16, day: Day) -> Result<Output, AocCommandError> {
    fs::create_dir_all(paths::data_dir(paths::root(), "puzzles", year))
        .map_err(AocCommandError::IO)?;
    let puzzle_path = get_puzzle_path(year, day);

    let args = build_args(
        "read",
        &[
            "--description-only".into(),
            "--puzzle-file".into(),
            puzzle_path,
        ],
        year,
        day,
    );

    call_aoc_cli(&args)
}

#[expect(
    clippy::missing_errors_doc,
    reason = "This is code from the template repo"
)]
pub fn download(year: u16, day: Day) -> Result<Output, AocCommandError> {
    for folder in ["inputs", "puzzles"] {
        fs::create_dir_all(paths::data_dir(paths::root(), folder, year))
            .map_err(AocCommandError::IO)?;
    }
    let input_path = get_input_path(year, day);
    let puzzle_path = get_puzzle_path(year, day);

    let args = build_args(
        "download",
        &[
            "--overwrite".into(),
            "--input-file".into(),
            input_path.clone(),
            "--puzzle-file".into(),
            puzzle_path.clone(),
        ],
        year,
        day,
    );

    let output = call_aoc_cli(&args)?;
    println!("---");
    println!("🎄 Successfully wrote input to \"{input_path}\".");
    println!("🎄 Successfully wrote puzzle to \"{puzzle_path}\".");
    Ok(output)
}

#[expect(
    clippy::missing_errors_doc,
    reason = "This is code from the template repo"
)]
pub fn submit(year: u16, day: Day, part: u8, result: &str) -> Result<Output, AocCommandError> {
    // workaround: the argument order is inverted for submit.
    let mut args = build_args("submit", &[], year, day);
    args.push(part.to_string());
    args.push(result.to_string());
    call_aoc_cli(&args)
}

fn get_input_path(year: u16, day: Day) -> String {
    paths::data_dir(paths::root(), "inputs", year)
        .join(format!("{day}.txt"))
        .display()
        .to_string()
}

fn get_puzzle_path(year: u16, day: Day) -> String {
    paths::data_dir(paths::root(), "puzzles", year)
        .join(format!("{day}.md"))
        .display()
        .to_string()
}

fn build_args(command: &str, args: &[String], year: u16, day: Day) -> Vec<String> {
    let mut cmd_args = args.to_vec();

    cmd_args.push("--year".into());
    cmd_args.push(year.to_string());

    cmd_args.append(&mut vec!["--day".into(), day.to_string(), command.into()]);

    cmd_args
}

fn call_aoc_cli(args: &[String]) -> Result<Output, AocCommandError> {
    // println!("Calling >aoc with: {}", args.join(" "));
    let output = Command::new("aoc")
        .args(args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|_| AocCommandError::CommandNotCallable)?;

    if output.status.success() {
        Ok(output)
    } else {
        Err(AocCommandError::BadExitStatus(output))
    }
}

#[cfg(test)]
mod tests {
    use super::{build_args, get_input_path, get_puzzle_path};
    use crate::day;

    #[test]
    fn given_solution_year_when_building_submission_then_year_is_explicit() {
        // Arrange
        let year = 2025;
        // Act
        let args = build_args("submit", &[], year, day!(1));
        // Assert
        assert_eq!(args, ["--year", "2025", "--day", "01", "submit"]);
    }

    #[test]
    fn given_two_years_when_locating_downloads_then_paths_are_separate() {
        // Arrange
        let day = day!(1);
        // Act
        let input = get_input_path(2025, day);
        let puzzle = get_puzzle_path(2026, day);
        // Assert
        assert!(std::path::Path::new(&input).ends_with("data/inputs/2025/01.txt"));
        assert!(std::path::Path::new(&puzzle).ends_with("data/puzzles/2026/01.md"));
        assert_ne!(get_input_path(2025, day), get_input_path(2026, day));
    }
}
