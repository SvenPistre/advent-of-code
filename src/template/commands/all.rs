use crate::template::{all_days, run_multi::run_multi};

pub fn handle(year: u16, is_release: bool) {
    run_multi(year, &all_days().collect(), is_release, false);
}
