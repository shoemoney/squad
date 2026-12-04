//! Negative client compilation protects financial authority from duplication.
//! These red contracts wait for the coordinator's revised shared API.
use std::{
    path::{Path, PathBuf},
    process::Command,
};
fn compile(source: &str) -> std::process::Output {
    let root = PathBuf::from(std::env::var_os("CARGO_TARGET_DIR").expect("explicit test target"))
        .join("debug");
    fn libraries(path: &Path, files: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(path).unwrap().flatten() {
            let kind = entry.file_type().unwrap();
            let path = entry.path();
            if kind.is_dir() {
                libraries(&path, files)
            } else if path.extension().is_some_and(|e| {
                matches!(e.to_str(), Some("rlib" | "rmeta" | "dylib" | "so" | "dll"))
            }) {
                files.push(path);
            }
        }
    }
    let mut files = Vec::new();
    libraries(&root, &mut files);
    let dirs = files
        .iter()
        .map(|p| p.parent().unwrap().to_path_buf())
        .collect::<std::collections::BTreeSet<_>>();
    let mut candidates = files
        .iter()
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("libsquad_core-")
                && p.extension().is_some_and(|e| e == "rlib")
        })
        .collect::<Vec<_>>();
    candidates.sort_by_key(|p| std::fs::metadata(p).unwrap().modified().unwrap());
    let core = candidates.last().expect("built core library");
    let temp = tempfile::tempdir().unwrap();
    let input = temp.path().join("client.rs");
    std::fs::write(&input, source).unwrap();
    let rustc = std::env::var_os("SQUAD_TEST_RUSTC")
        .or_else(|| std::env::var_os("RUSTC"))
        .unwrap_or_else(|| "rustc".into());
    let mut command = Command::new(rustc);
    command
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--crate-name=admission_client",
            "--emit=metadata",
            "--extern",
        ])
        .arg(format!("squad_core={}", core.display()));
    for dir in dirs {
        command
            .arg("-L")
            .arg(format!("dependency={}", dir.display()));
    }
    command
        .arg("-o")
        .arg(temp.path().join("client.rmeta"))
        .arg(input)
        .output()
        .unwrap()
}
fn negative_client(source: &str) {
    let positive = compile("pub use squad_core::admission::RunPermit;");
    assert!(
        positive.status.success(),
        "positive import control failed: {}",
        String::from_utf8_lossy(&positive.stderr)
    );
    let negative = compile(source);
    assert!(
        !negative.status.success(),
        "forbidden reusable authority compiled successfully"
    );
}
#[test]
#[ignore = "Waiting for revised admission authority types, per coordinator instruction"]
fn a_run_permit_cannot_be_cloned_by_a_client() {
    negative_client(
        "use squad_core::admission::RunPermit; pub fn duplicate(p:&RunPermit)->RunPermit {p.clone()}",
    );
}
#[test]
#[ignore = "Waiting for revised admission authority types, per coordinator instruction"]
fn approval_cannot_be_created_without_the_exact_quote_token() {
    negative_client(
        "use squad_core::admission::Approval; pub fn blanket<'a>()->Approval<'a>{Approval::CurrentQuote}",
    );
}

#[test]
#[ignore = "Waiting for revised admission authority types, per coordinator instruction"]
fn approval_cannot_forge_unused_authority_from_a_displayed_quote() {
    negative_client(
        "use squad_core::admission::{Approval,Quote}; pub fn forge<'a>(quote:&'a Quote)->Approval<'a>{Approval::Accepted{quote,unused_micros:quote.upper_bound_micros()}}",
    );
}
