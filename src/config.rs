pub(crate) struct Config {
    pub(crate) query: String,
    pub(crate) file_path: String,
}

impl Config {
    pub(crate) fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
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
