mod config;
mod matcher;
mod search;

use std::env;
use std::error::Error;
use std::fs::File;
use std::io::BufReader;

use config::Config;
use matcher::RustRegexMatcher;
use search::search;

fn main() {
    let config = match Config::build(env::args()) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Problem parsing arguments: {err}");
            std::process::exit(2);
        }
    };

    match run(config) {
        Ok(true) => std::process::exit(0),
        Ok(false) => std::process::exit(1),
        Err(err) => {
            eprintln!("greprs: {err}");
            std::process::exit(2)
        }
    }
}

fn run(config: Config) -> Result<bool, Box<dyn Error>> {
    let matcher = RustRegexMatcher::new(&config.query)?;
    let file = File::open(&config.file_path)?;
    let reader = BufReader::new(file); // 8192 bytes buffer

    let found_match = search(reader, &matcher)?;

    Ok(found_match)
}
