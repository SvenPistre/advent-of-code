use std::{fmt, fs, io, path::Path};

use crate::template::{paths, timings::Timings};

#[derive(Debug)]
pub enum Error {
    Parser(String),
    IO(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parser(message) => f.write_str(message),
            Self::IO(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::IO(error)
    }
}

fn marker(year: u16) -> String {
    format!("<!--- benchmarking table {year} --->")
}

fn locate_table(readme: &str, marker: &str) -> Result<Option<(usize, usize)>, Error> {
    let positions: Vec<_> = readme
        .match_indices(marker)
        .map(|(index, _)| index)
        .collect();
    match positions.as_slice() {
        [] => Ok(None),
        [start, end] => Ok(Some((*start, *end + marker.len()))),
        _ => Err(Error::Parser(format!(
            "Expected exactly two occurrences of {marker}."
        ))),
    }
}

fn construct_table(year: u16, timings: Timings) -> String {
    let marker = marker(year);
    let total_millis = timings.total_millis();
    let mut lines = vec![
        marker.clone(),
        format!("## Benchmarks {year}"),
        String::new(),
        "| Day | Part 1 | Part 2 |".into(),
        "| :---: | :---: | :---:  |".into(),
    ];

    for timing in timings.data {
        let path = paths::source_path(Path::new("."), year, timing.day);
        lines.push(format!(
            "| [Day {}]({}) | `{}` | `{}` |",
            timing.day.into_inner(),
            path.display(),
            timing.part_1.unwrap_or_else(|| "-".into()),
            timing.part_2.unwrap_or_else(|| "-".into())
        ));
    }
    lines.push(String::new());
    lines.push(format!("**Total: {total_millis:.2}ms**"));
    lines.push(marker);
    lines.join("\n")
}

fn update_content(readme: &mut String, year: u16, timings: Timings) -> Result<(), Error> {
    let position = locate_table(readme, &marker(year))?;
    let table = construct_table(year, timings);
    if let Some((start, end)) = position {
        readme.replace_range(start..end, &table);
    } else {
        let position = readme.find("\n---\n").unwrap_or(readme.len());
        readme.insert_str(position, &format!("\n\n{table}\n"));
    }
    Ok(())
}

pub fn update(year: u16, timings: Timings) -> Result<(), Error> {
    let path = paths::root().join("README.md");
    let mut readme = fs::read_to_string(&path)?;
    update_content(&mut readme, year, timings)?;
    fs::write(path, readme)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Error, marker, update_content};
    use crate::{
        day,
        template::timings::{Timing, Timings},
    };

    fn mock_timings() -> Timings {
        Timings {
            data: vec![Timing {
                day: day!(1),
                part_1: Some("10ms".into()),
                part_2: Some("20ms".into()),
                total_nanos: 30_000_000.0,
            }],
        }
    }

    #[test]
    fn given_no_year_table_when_updating_then_inserts_before_setup() -> Result<(), Error> {
        // Arrange
        let mut readme = "# AoC\n\n---\nSetup".to_string();
        // Act
        update_content(&mut readme, 2025, mock_timings())?;
        // Assert
        assert!(readme.starts_with("# AoC\n"));
        assert!(readme.ends_with("\n---\nSetup"));
        assert!(readme.contains("| [Day 1](./src/bin/2025-01.rs) | `10ms` | `20ms` |"));
        assert!(readme.contains("**Total: 30.00ms**"));
        Ok(())
    }

    #[test]
    fn given_two_years_when_updating_one_then_other_is_preserved() -> Result<(), Error> {
        // Arrange
        let mut readme = "# AoC".to_string();
        update_content(&mut readme, 2025, mock_timings())?;
        update_content(&mut readme, 2026, mock_timings())?;
        let first_year = super::construct_table(2025, mock_timings());

        // Act
        update_content(&mut readme, 2026, Timings::default())?;
        update_content(&mut readme, 2026, Timings::default())?;

        // Assert
        assert!(readme.contains(&first_year));
        assert_eq!(readme.matches(&marker(2025)).count(), 2);
        assert_eq!(readme.matches(&marker(2026)).count(), 2);
        assert_eq!(readme.matches("## Benchmarks 2026").count(), 1);
        assert!(!readme.contains("./src/bin/2026-01.rs"));
        Ok(())
    }

    #[test]
    fn given_malformed_year_markers_when_updating_then_returns_error() {
        // Arrange
        let marker = marker(2025);
        let mut single = marker.clone();
        let mut extra = format!("{marker}{marker}{marker}");
        let original_single = single.clone();
        let original_extra = extra.clone();

        // Act
        let single_result = update_content(&mut single, 2025, mock_timings());
        let extra_result = update_content(&mut extra, 2025, mock_timings());

        // Assert
        assert!(matches!(single_result, Err(Error::Parser(_))));
        assert!(matches!(extra_result, Err(Error::Parser(_))));
        assert_eq!(single, original_single);
        assert_eq!(extra, original_extra);
    }
}
