mod config;
mod matcher;
mod search;

use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};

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

    let stdout = io::stdout();
    let mut output = BufWriter::new(stdout.lock());

    if config.file_paths.is_empty() {
        let stdin = io::stdin();
        return Ok(search(stdin.lock(), &matcher, None, &mut output, true)?);
    }

    let show_filename = config.file_paths.len() > 1;
    let mut found_match = false;
    let mut had_error = false;

    for path in &config.file_paths {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(err) => {
                eprintln!("greprs: {}: {err}", path.display());
                had_error = true;
                continue;
            }
        };
        let reader = BufReader::new(file);

        let filename = if show_filename {
            Some(path.as_path())
        } else {
            None
        };

        match search(reader, &matcher, filename, &mut output, false) {
            Ok(true) => found_match = true,
            Ok(false) => {}
            Err(err) => {
                eprintln!("greprs: {}: {err}", path.display());
                had_error = true;
            }
        }
    }

    output.flush()?;

    if had_error {
        Err("one or more inputs failed".into())
    } else {
        Ok(found_match)
    }
}
