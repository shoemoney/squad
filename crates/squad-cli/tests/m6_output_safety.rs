mod support;
use squad_cli::output::Output;

#[test]
fn json_final_remains_roundtrippable_without_raw_escape_bytes() {
    let event = support::reply(1, "before\x1b]52;c;data\x07\u{9d}52;c;data\u{9c}after");
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    Output {
        quiet: false,
        json: true,
        stdout: &mut stdout,
        stderr: &mut stderr,
    }
    .event(&event)
    .unwrap();
    assert!(!stdout.contains(&0x1b));
    assert!(
        !String::from_utf8_lossy(&stdout)
            .chars()
            .any(|c| ('\u{80}'..='\u{9f}').contains(&c))
    );
    let value: serde_json::Value = serde_json::from_slice(&stdout).unwrap();
    assert_eq!(value["event"], serde_json::to_value(event).unwrap());
}
