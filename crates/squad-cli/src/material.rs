//! Bounded input ingestion, before opening a room or admitting work.
use std::{
    io::{self, Read},
    path::Path,
};
pub fn read(text: &str, file: Option<&Path>) -> Result<String, String> {
    let mut reader: Box<dyn Read> = match file {
        Some(path) if path != Path::new("-") => Box::new(std::fs::File::open(path).map_err(
            |error| match error.kind() {
                io::ErrorKind::NotFound => "Input file does not exist",
                io::ErrorKind::PermissionDenied => {
                    "File permissions prevent reading the input file"
                }
                _ => "Cannot read input file",
            },
        )?),
        Some(_) => Box::new(io::stdin()),
        None if text == "-" => Box::new(io::stdin()),
        None if !text.trim().is_empty() => return Ok(text.into()),
        None => return Err("Supply a message, - for stdin, or --file <path>".into()),
    };
    let mut bytes = Vec::new();
    reader
        .by_ref()
        .take(1_048_577)
        .read_to_end(&mut bytes)
        .map_err(|_| "Cannot read input file completely")?;
    if bytes.len() > 1_048_576 {
        return Err("Input exceeds 1 MiB".into());
    }
    let text = String::from_utf8(bytes).map_err(|_| "Input file is not UTF-8")?;
    if text.trim().is_empty() {
        return Err("Input is empty".into());
    }
    Ok(text)
}
