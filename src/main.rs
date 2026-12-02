use advent_of_code::template::commands::{all, download, read, scaffold, solve, time};
use args::{AppArguments, Command, parse};

#[cfg(feature = "today")]
use advent_of_code::template::Day;

mod args;

fn main() {
    let AppArguments { year, command } = match parse() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("Error: {error}");
            std::process::exit(1);
        }
    };

    match command {
        Command::All { release } => all::handle(year, release),
        Command::Time { day, all, store } => time::handle(year, day, all, store),
        Command::Download { day } => download::handle(year, day),
        Command::Read { day } => read::handle(year, day),
        Command::Scaffold {
            day,
            download,
            overwrite,
        } => {
            scaffold::handle(year, day, overwrite);
            if download {
                download::handle(year, day);
            }
        }
        Command::Solve {
            day,
            release,
            dhat,
            submit,
        } => {
            solve::handle(year, day, release, dhat, submit);
        }
        #[cfg(feature = "today")]
        Command::Today => {
            let Some((year, day)) = Day::today() else {
                eprintln!("`today` is only available December 1-25 in the AoC timezone.");
                std::process::exit(1);
            };
            scaffold::handle(year, day, false);
            download::handle(year, day);
            read::handle(year, day);
        }
    }
}
