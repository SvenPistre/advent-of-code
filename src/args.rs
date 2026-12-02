use std::{env, error::Error};

use advent_of_code::template::Day;

pub struct AppArguments {
    pub year: u16,
    pub command: Command,
}

pub enum Command {
    Download {
        day: Day,
    },
    Read {
        day: Day,
    },
    Scaffold {
        day: Day,
        download: bool,
        overwrite: bool,
    },
    Solve {
        day: Day,
        release: bool,
        dhat: bool,
        submit: Option<u8>,
    },
    All {
        release: bool,
    },
    Time {
        all: bool,
        day: Option<Day>,
        store: bool,
    },
    #[cfg(feature = "today")]
    Today,
}

pub fn parse() -> Result<AppArguments, Box<dyn Error>> {
    let default_year = match env::var("AOC_YEAR") {
        Ok(value) => Some(value),
        Err(env::VarError::NotPresent) => None,
        Err(error) => return Err(error.into()),
    };
    parse_args(pico_args::Arguments::from_env(), default_year.as_deref())
}

fn parse_args(
    mut args: pico_args::Arguments,
    default_year: Option<&str>,
) -> Result<AppArguments, Box<dyn Error>> {
    let subcommand = args.subcommand()?.ok_or("No command specified.")?;
    let selected_year: Option<String> = args.opt_value_from_str("--year")?;
    let year = selected_year
        .as_deref()
        .or(default_year)
        .ok_or("Specify --year or set AOC_YEAR.")?
        .parse::<u16>()?;
    if year < 2015 {
        return Err("Advent of Code years start at 2015.".into());
    }

    let command = match subcommand.as_str() {
        "all" => Command::All {
            release: args.contains("--release"),
        },
        "time" => Command::Time {
            all: args.contains("--all"),
            store: args.contains("--store"),
            day: args.opt_free_from_str()?,
        },
        "download" => Command::Download {
            day: args.free_from_str()?,
        },
        "read" => Command::Read {
            day: args.free_from_str()?,
        },
        "scaffold" => Command::Scaffold {
            day: args.free_from_str()?,
            download: args.contains("--download"),
            overwrite: args.contains("--overwrite"),
        },
        "solve" => Command::Solve {
            day: args.free_from_str()?,
            release: args.contains("--release"),
            submit: args.opt_value_from_str("--submit")?,
            dhat: args.contains("--dhat"),
        },
        #[cfg(feature = "today")]
        "today" => Command::Today,
        _ => return Err(format!("Unknown command: {subcommand}").into()),
    };

    let remaining = args.finish();
    if !remaining.is_empty() {
        return Err(format!("Unknown argument(s): {remaining:?}.").into());
    }
    Ok(AppArguments { year, command })
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::{Command, parse_args};
    use advent_of_code::day;

    #[test]
    fn given_year_override_when_parsing_solve_then_override_wins() -> Result<(), Box<dyn Error>> {
        // Arrange
        let args =
            pico_args::Arguments::from_vec(["solve", "1", "--year", "2025"].map(Into::into).into());
        // Act
        let result = parse_args(args, Some("2026"))?;
        // Assert
        assert_eq!(result.year, 2025);
        assert!(matches!(result.command, Command::Solve { day, .. } if day == day!(1)));
        Ok(())
    }

    #[test]
    fn given_default_year_when_parsing_all_then_default_is_used() -> Result<(), Box<dyn Error>> {
        // Arrange
        let args = pico_args::Arguments::from_vec(vec!["all".into()]);
        // Act
        let result = parse_args(args, Some("2025"))?;
        // Assert
        assert_eq!(result.year, 2025);
        assert!(matches!(result.command, Command::All { .. }));
        Ok(())
    }

    #[test]
    fn given_invalid_year_when_parsing_then_returns_error() {
        // Arrange
        let invalid_years = ["oops", "2014", "65536"];
        // Act
        let results = invalid_years.map(|year| {
            parse_args(
                pico_args::Arguments::from_vec(vec!["all".into()]),
                Some(year),
            )
        });
        // Assert
        assert!(results.iter().all(Result::is_err));
    }

    #[test]
    fn given_no_year_or_unknown_flags_when_parsing_then_returns_error() {
        // Arrange
        let missing_year = pico_args::Arguments::from_vec(vec!["all".into()]);
        let unknown_flag = pico_args::Arguments::from_vec(vec!["all".into(), "--typo".into()]);
        // Act
        let missing = parse_args(missing_year, None);
        let unknown = parse_args(unknown_flag, Some("2025"));
        // Assert
        assert!(missing.is_err());
        assert!(unknown.is_err());
    }
}
