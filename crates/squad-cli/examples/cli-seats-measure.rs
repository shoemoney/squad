//! Offline PRD word counts and the same section check Squad uses during a run.
use squad::{modes::Mode, prompts};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 {
        return Err("Usage: cli-seats-measure RUN_FOLDER plan|feature|review; Next: choose a folder and mode, or exit".into());
    }
    let mode = match args[2].as_str() {
        "plan" => Mode::Plan,
        "feature" => Mode::Feature,
        "review" => Mode::Review,
        _ => return Err("Mode must be plan, feature or review".into()),
    };
    let mut entries = Vec::new();
    for file in std::fs::read_dir(&args[1])? {
        let path = file?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if !name.ends_with(".prd.md") {
            continue;
        }
        let text = std::fs::read_to_string(&path)?;
        let master_missing = prompts::missing_master_sections(&text);
        let missing =
            if mode == Mode::Plan && name.contains("-ultimate") && master_missing.is_empty() {
                master_missing
            } else {
                prompts::missing_sections_for(mode, &text)
            };
        entries.push(serde_json::json!({"file":name,"words":text.split_whitespace().count(),"missingSections":missing,"complete":missing.is_empty()}));
    }
    entries.sort_by_key(|v| v["file"].as_str().unwrap_or_default().to_owned());
    println!("{}", serde_json::to_string_pretty(&entries)?);
    Ok(())
}
