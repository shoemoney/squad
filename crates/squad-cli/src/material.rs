//! Bounded input ingestion, before opening a room or admitting work.
use std::{
    io::{self, Read},
    path::Path,
};
pub fn read(text: &str, file: Option<&Path>) -> Result<String, String> {
    let mut reader: Box<dyn Read> = match file {
        Some(path) if path != Path::new("-") => {
            Box::new(std::fs::File::open(path).map_err(|_| "Cannot read input file")?)
        }
        Some(_) => Box::new(io::stdin()),
        None if text == "-" => Box::new(io::stdin()),
        None if !text.trim().is_empty() => return Ok(text.into()),
        None => return Err("Supply a message, - for stdin, or --file <path>".into()),
    };
    let mut text = String::new();
    reader
        .by_ref()
        .take(1_048_577)
        .read_to_string(&mut text)
        .map_err(|_| "Input must be readable UTF-8")?;
    if text.len() > 1_048_576 {
        return Err("Input exceeds 1 MiB".into());
    }
    if text.trim().is_empty() {
        return Err("Input is empty".into());
    }
    Ok(text)
}
