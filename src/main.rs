use std::{env, fs};

use greprs::search;

fn main() {
    let config = match Config::build(env::args()) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Problem parsing arguments: {err}");
            std::process::exit(2);
        }
    };

    println!("Searching for query: {}", config.query);
    println!("In the file {}", config.file_path);

    match run(config) {
        Ok(()) => (),
        Err(_) => std::process::exit(2),
    }
}

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        if args.next().is_some() {
            return Err("extra arguments are not currently supported");
        }

        Ok(Config { query, file_path })
    }
}

fn run(config: Config) -> Result<(), std::io::Error> {
    let contents = match fs::read_to_string(config.file_path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("Failed reading the file: {err}");
            return Err(err);
        }
    };

    for line in search(&config.query, &contents) {
        println!("{line}");
    }

    Ok(())
}
