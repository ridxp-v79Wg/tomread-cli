mod cli;
mod lookup;
mod toml;

use std::collections::HashMap;
use std::env;
use std::fs;
use std::process::ExitCode;

use toml::Value;

const USAGE: &str = "usage: tomread <file> <dotted.key> [--type-only]\n       tomread --list <file>";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match cli::parse(&args) {
        Ok(command) => run(command),
        Err(message) => {
            eprintln!("tomread: {}", message);
            eprintln!("{}", USAGE);
            ExitCode::from(2)
        }
    }
}

fn run(command: cli::Command) -> ExitCode {
    match command {
        cli::Command::Help => {
            println!("{}", USAGE);
            ExitCode::SUCCESS
        }
        cli::Command::List { file } => match load(&file) {
            Err(message) => fail(&message),
            Ok(table) => {
                for key in lookup::sorted_keys(&table) {
                    println!("{}", key);
                }
                ExitCode::SUCCESS
            }
        },
        cli::Command::Read { file, key, type_only } => match load(&file) {
            Err(message) => fail(&message),
            Ok(table) => match lookup::resolve(&table, &key) {
                Err(message) => fail(&message),
                Ok(None) => {
                    eprintln!("tomread: no such key: {}", key);
                    ExitCode::from(1)
                }
                Ok(Some(value)) => {
                    if type_only {
                        println!("{}", value.type_name());
                    } else {
                        println!("{} = {} ({})", key, lookup::render(value), value.type_name());
                    }
                    ExitCode::SUCCESS
                }
            },
        },
    }
}

fn load(path: &str) -> Result<HashMap<String, Value>, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {}", path, error))?;
    toml::parse(&text).map_err(|error| format!("{}:{}: {}", path, error.line, error.message))
}

fn fail(message: &str) -> ExitCode {
    eprintln!("tomread: {}", message);
    ExitCode::from(2)
}
