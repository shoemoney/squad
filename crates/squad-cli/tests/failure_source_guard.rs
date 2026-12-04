//! Full-source review guard across the six product crates. Whole files (including
//! the boundary and dependency Display implementations) are frozen, so changing
//! a macro argument, panic, wrapper or new output site requires explicit review.
//! This is a review gate, not a proof about data flow; never blindly refresh it.
use std::{collections::BTreeMap, path::Path};

fn hash(source: &str) -> u64 {
    source.bytes().fold(14695981039346656037, |state, byte| {
        (state ^ u64::from(byte)).wrapping_mul(1099511628211)
    })
}
fn scan(path: &Path, root: &Path, found: &mut BTreeMap<String, usize>) {
    for entry in std::fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            scan(&path, root, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let source = std::fs::read_to_string(&path).unwrap();
            let key = format!(
                "{}|{:016x}",
                path.strip_prefix(root).unwrap().display(),
                hash(&source)
            );
            *found.entry(key).or_default() += 1;
        }
    }
}
#[test]
fn new_output_and_unformatted_return_sites_require_boundary_review() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = BTreeMap::new();
    for name in [
        "squad-cli",
        "squad-protocol",
        "squad-agents",
        "squad-core",
        "squad-store",
        "squad-tui",
    ] {
        scan(&root.join(name).join("src"), root, &mut found);
    }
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
fn guard_preserves_whitespace_and_format_strings() {
    assert_ne!(hash("format!(\"a b\")"), hash("format!(\"ab\")"));
    assert_ne!(
        hash("eprintln!(\n\"safe\"\n)"),
        hash("eprintln!(\n\"{:?}\",error\n)")
    );
}

#[test]
fn round_three_guards_complete_expressions_panics_and_boundary_module() {
    for (name, before, after) in [
        (
            "main.rs",
            "fn f() { eprintln!(\n\"safe\"\n); }",
            "fn f() { eprintln!(\n\"{:?}\", error\n); }",
        ),
        ("failure.rs", "fn f() {}", "fn f() { eprintln!(\"raw\"); }"),
        ("worker.rs", "fn f() {}", "fn f() { panic!(\"raw\"); }"),
        (
            "dependency.rs",
            "impl Display for Error { fn fmt() { write!(f, \"safe\") } }",
            "impl Display for Error { fn fmt() { write!(f, \"raw body\") } }",
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join(name);
        std::fs::write(&file, before).unwrap();
        let mut prior = BTreeMap::new();
        scan(root.path(), root.path(), &mut prior);
        std::fs::write(&file, after).unwrap();
        let mut next = BTreeMap::new();
        scan(root.path(), root.path(), &mut next);
        assert_ne!(prior, next, "{name}");
    }
}
