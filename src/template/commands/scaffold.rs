use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
    process,
};

use crate::template::{Day, paths};

const MODULE_TEMPLATE: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/template.txt"));

fn create_data_file(path: &Path) -> io::Result<()> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(_) => println!("Created empty data file \"{}\"", path.display()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            println!("Preserved existing data file \"{}\"", path.display());
        }
        Err(error) => return Err(error),
    }
    Ok(())
}

fn scaffold(root: &Path, year: u16, day: Day, overwrite: bool) -> io::Result<()> {
    let module_path = paths::source_path(root, year, day);
    let input_dir = paths::data_dir(root, "inputs", year);
    let example_dir = paths::data_dir(root, "examples", year);

    fs::create_dir_all(root.join("src/bin"))?;
    fs::create_dir_all(&input_dir)?;
    fs::create_dir_all(&example_dir)?;

    let mut file = OpenOptions::new()
        .write(true)
        .create(overwrite)
        .create_new(!overwrite)
        .truncate(overwrite)
        .open(&module_path)?;

    file.write_all(
        MODULE_TEMPLATE
            .replace("%YEAR%", &year.to_string())
            .replace("%DAY_NUMBER%", &day.into_inner().to_string())
            .as_bytes(),
    )?;
    println!("Created module file \"{}\"", module_path.display());

    create_data_file(&input_dir.join(format!("{day}.txt")))?;
    create_data_file(&example_dir.join(format!("{day}.txt")))?;
    Ok(())
}

pub fn handle(year: u16, day: Day, overwrite: bool) {
    if let Err(error) = scaffold(paths::root(), year, day, overwrite) {
        eprintln!("Failed to scaffold {year} day {day}: {error}");
        process::exit(1);
    }

    println!("---");
    println!("Type `cargo solve {day} --year {year}` to run your solution.");
}

#[cfg(test)]
mod tests {
    use std::{fs, io};

    use super::scaffold;
    use crate::{
        day,
        template::{paths, test_support::TestDirectory},
    };

    #[test]
    fn given_two_years_when_scaffolding_same_day_then_files_are_separate() -> io::Result<()> {
        // Arrange
        let directory = TestDirectory::new()?;
        let root = directory.path();

        // Act
        scaffold(root, 2025, day!(1), false)?;
        scaffold(root, 2026, day!(1), false)?;

        // Assert
        for year in [2025, 2026] {
            let source = fs::read_to_string(paths::source_path(root, year, day!(1)))?;
            assert!(source.contains(&format!("solution!({year}, 1)")));
            assert!(
                paths::data_dir(root, "inputs", year)
                    .join("01.txt")
                    .is_file()
            );
            assert!(
                paths::data_dir(root, "examples", year)
                    .join("01.txt")
                    .is_file()
            );
        }
        Ok(())
    }

    #[test]
    fn given_existing_data_when_overwriting_solution_then_data_is_preserved() -> io::Result<()> {
        // Arrange
        let directory = TestDirectory::new()?;
        let root = directory.path();
        scaffold(root, 2025, day!(1), false)?;
        let input = paths::data_dir(root, "inputs", 2025).join("01.txt");
        let example = paths::data_dir(root, "examples", 2025).join("01.txt");
        fs::write(&input, "existing input")?;
        fs::write(&example, "existing example")?;
        fs::write(paths::source_path(root, 2025, day!(1)), "existing solution")?;

        // Act
        let refused = scaffold(root, 2025, day!(1), false);
        let preserved_source = fs::read_to_string(paths::source_path(root, 2025, day!(1)))?;
        scaffold(root, 2025, day!(1), true)?;

        // Assert
        assert!(matches!(refused, Err(error) if error.kind() == io::ErrorKind::AlreadyExists));
        assert_eq!(preserved_source, "existing solution");
        assert_eq!(fs::read_to_string(input)?, "existing input");
        assert_eq!(fs::read_to_string(example)?, "existing example");
        Ok(())
    }
}
