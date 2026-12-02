pub mod aoc_cli;
pub mod commands;
pub mod paths;
pub mod runner;

pub use ansi::{ANSI_BOLD, ANSI_ITALIC, ANSI_RESET};
pub use day::{AllDays, Day, DayFromStrError, all_days};
pub use input::{read_file, read_file_part};

mod ansi;
mod day;
mod input;
mod readme_benchmarks;
mod run_multi;
mod solution;
mod timings;

#[cfg(test)]
mod test_support;
