//! Conservative source guard: new output/return sites need an explicit boundary
//! review. Existing typed propagation and protected owner handoffs are frozen in
//! the manifest; the manifest is never automatically accepted by this test.
use std::{collections::BTreeMap, path::Path};

fn risky(line: &str) -> bool {
    [
        "eprintln!",
        "println!",
        "print!",
        "writeln!",
        "Err(",
        "map_err(",
        "ok_or",
        "return ",
    ]
    .iter()
    .any(|pattern| line.contains(pattern))
}
fn hash(line: &str) -> u64 {
    line.split_whitespace()
        .collect::<String>()
        .bytes()
        .fold(14695981039346656037, |state, byte| {
            (state ^ u64::from(byte)).wrapping_mul(1099511628211)
        })
}
fn scan(path: &Path, root: &Path, found: &mut BTreeMap<String, usize>) {
    for entry in std::fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            scan(&path, root, found);
        } else if path.extension().is_some_and(|extension| extension == "rs")
            && path != root.join("failure.rs")
        {
            let source = std::fs::read_to_string(&path).unwrap();
            for line in source.lines().filter(|line| risky(line)) {
                let key = format!(
                    "{}|{:016x}",
                    path.strip_prefix(root).unwrap().display(),
                    hash(line)
                );
                *found.entry(key).or_default() += 1;
            }
        }
    }
}
#[test]
fn new_output_and_unformatted_return_sites_require_boundary_review() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = BTreeMap::new();
    scan(&root, &root, &mut found);
    let actual = found
        .iter()
        .map(|(key, count)| format!("{key}|{count}\n"))
        .collect::<String>();
    assert_eq!(
        actual,
        include_str!("failure_source_guard.manifest"),
        "New or changed presentation/return sites require review. Route failures through failure.rs; document protected-source handoffs. Do not blindly refresh this manifest."
    );
}
#[test]
fn guard_detects_raw_error_prints_and_returns() {
    for raw in [
        "eprintln!(\"{error}\");",
        "return Err(error.to_string());",
        "Err(\"raw HTTP body\".into())",
    ] {
        assert!(risky(raw));
    }
    assert_ne!(hash("return Err(old);"), hash("return Err(raw_body);"));
}
