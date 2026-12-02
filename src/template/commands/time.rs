use std::collections::HashSet;

use crate::template::run_multi::run_multi;
use crate::template::timings::Timings;
use crate::template::{Day, all_days, readme_benchmarks};

pub fn handle(year: u16, day: Option<Day>, run_all: bool, store: bool) {
    if let Err(error) = run(year, day, run_all, store) {
        eprintln!("Failed to benchmark {year}: {error}");
        std::process::exit(1);
    }
}

fn run(
    year: u16,
    day: Option<Day>,
    run_all: bool,
    store: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let stored_timings = Timings::read_from_file(year)?;

    let days_to_run = day.map_or_else(
        || {
            if run_all {
                all_days().collect()
            } else {
                // when the `--all` flag is not set, filter out days that are fully benched.
                all_days()
                    .filter(|day| !stored_timings.is_day_complete(*day))
                    .collect()
            }
        },
        |day| HashSet::from([day]),
    );

    let timings = run_multi(year, &days_to_run, true, true);

    if store {
        let merged_timings = stored_timings.merge(&timings);
        merged_timings.store_file(year)?;

        println!();
        readme_benchmarks::update(year, merged_timings)?;
        println!("Stored updated benchmarks.");
    }
    Ok(())
}
