use std::io::{self, BufRead, Write};
use std::path::Path;

use crate::matcher::Matcher;

pub(crate) fn search<R: BufRead>(
    mut reader: R,
    matcher: &impl Matcher,
    filename: Option<&Path>,
    output: &mut impl Write,
    flush_each_match: bool,
) -> io::Result<bool> {
    let mut line: Vec<u8> = Vec::new();
    let mut found_match = false;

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

            if let Some(path) = filename {
                write!(output, "{}:", path.display())?;
            }

            output.write_all(&line)?;

            if flush_each_match {
                output.flush()?;
            }
        }
    }

    Ok(found_match)
}
