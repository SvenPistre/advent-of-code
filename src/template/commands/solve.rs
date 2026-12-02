use std::process::{Command, Stdio};

use crate::template::{Day, paths};

pub fn handle(year: u16, day: Day, release: bool, dhat: bool, submit_part: Option<u8>) {
    let mut cmd_args = vec![
        "run".to_string(),
        "--bin".to_string(),
        paths::bin_name(year, day),
    ];

    if dhat {
        cmd_args.extend([
            "--profile".to_string(),
            "dhat".to_string(),
            "--features".to_string(),
            "dhat-heap".to_string(),
        ]);
    } else if release {
        cmd_args.push("--release".to_string());
    }

    cmd_args.push("--".to_string());

    if let Some(submit_part) = submit_part {
        cmd_args.push("--submit".to_string());
        cmd_args.push(submit_part.to_string());
    }

    let result = Command::new("cargo")
        .current_dir(paths::root())
        .args(&cmd_args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status();

    match result {
        Ok(status) if status.success() => {}
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!("Failed to run {year} day {day}: {error}");
            std::process::exit(1);
        }
    }
}
