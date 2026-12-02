use std::path::{Path, PathBuf};

use super::Day;

#[must_use]
pub fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[must_use]
pub fn bin_name(year: u16, day: Day) -> String {
    format!("{year}-{day}")
}

#[must_use]
pub fn source_path(root: &Path, year: u16, day: Day) -> PathBuf {
    root.join("src/bin")
        .join(format!("{}.rs", bin_name(year, day)))
}

#[must_use]
pub fn data_dir(root: &Path, folder: &str, year: u16) -> PathBuf {
    root.join("data").join(folder).join(year.to_string())
}

#[must_use]
pub fn timings_path(root: &Path, year: u16) -> PathBuf {
    root.join("data/timings").join(format!("{year}.json"))
}
