use std::process;

use crate::template::{Day, aoc_cli};

pub fn handle(year: u16, day: Day) {
    if aoc_cli::check().is_err() {
        eprintln!(
            "command \"aoc\" not found or not callable. Try running \"cargo install aoc-cli\" to install it."
        );
        process::exit(1);
    }

    if let Err(e) = aoc_cli::read(year, day) {
        eprintln!("failed to call aoc-cli: {e}");
        process::exit(1);
    }
}
