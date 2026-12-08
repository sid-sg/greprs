use std::path::PathBuf;

pub(crate) struct Config {
    pub(crate) query: String,
    pub(crate) file_paths: Vec<PathBuf>,
}

impl Config {
    pub(crate) fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let file_paths = args.map(|path| PathBuf::from(path)).collect();

        Ok(Config { query, file_paths })
    }
}
