use std::io::{self, BufRead, Write};

use crate::matcher::Matcher;

pub(crate) fn search<R: BufRead>(mut reader: R, matcher: &impl Matcher) -> io::Result<bool> {
    let mut line: Vec<u8> = Vec::new();
    let mut found_match = false;

    let stdout = io::stdout();
    let mut output = stdout.lock();

    loop {
        line.clear();

        let bytes_read = reader.read_until(b'\n', &mut line)?;
        if bytes_read == 0 {
            break;
        }

        // remove trailing \n if present from the line
        let line_content = line.strip_suffix(b"\n").unwrap_or(&line);

        if matcher.is_match(line_content) {
            found_match = true;
            output.write_all(&line)?;
        }
    }

    Ok(found_match)
}
