use std::{fs, io};

use super::{Day, paths};

/// Read the input or example for one year and day.
///
/// # Errors
/// Returns the file error, including its path.
pub fn read_file(folder: &str, year: u16, day: Day) -> io::Result<String> {
    read_path(&paths::data_dir(paths::root(), folder, year).join(format!("{day}.txt")))
}

/// Read a part-specific example, such as `01-2.txt`.
///
/// # Errors
/// Returns the file error, including its path.
pub fn read_file_part(folder: &str, year: u16, day: Day, part: u8) -> io::Result<String> {
    read_path(&paths::data_dir(paths::root(), folder, year).join(format!("{day}-{part}.txt")))
}

fn read_path(path: &std::path::Path) -> io::Result<String> {
    fs::read_to_string(path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))
}
