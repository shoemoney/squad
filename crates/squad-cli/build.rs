use std::{path::Path, process::Command};

fn output(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

fn watch_existing(path: &str) {
    if path != "unknown" && Path::new(path).exists() {
        println!("cargo:rerun-if-changed={path}");
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    // Other worktrees and remote fetches must not invalidate this executable.
    // Watch this checkout's HEAD and active branch, plus existing packed refs.
    let head = output("git", &["rev-parse", "--git-path", "HEAD"]);
    watch_existing(&head);
    let branch = output("git", &["symbolic-ref", "--quiet", "HEAD"]);
    if branch != "unknown" {
        let reference = output("git", &["rev-parse", "--git-path", &branch]);
        if Path::new(&reference).exists() {
            watch_existing(&reference);
        } else if reference != "unknown" {
            // A packed branch gains a loose ref on its next commit. Watch the
            // nearest existing parent rather than an always-missing file.
            let mut parent = Path::new(&reference).parent();
            while let Some(path) = parent {
                if path.exists() {
                    println!("cargo:rerun-if-changed={}", path.display());
                    break;
                }
                parent = path.parent();
            }
        }
    }
    let packed = output("git", &["rev-parse", "--git-path", "packed-refs"]);
    watch_existing(&packed);
    let commit = output("git", &["rev-parse", "HEAD"]);
    // UTC, with SOURCE_DATE_EPOCH support for reproducible release builds.
    let date = std::env::var("SOURCE_DATE_EPOCH")
        .map(|epoch| format!("{epoch} UTC Unix seconds"))
        .unwrap_or_else(|_| output("date", &["-u", "+%Y-%m-%dT%H:%M:%SZ"]));
    println!("cargo:rustc-env=SQUAD_BUILD_COMMIT={commit}");
    println!("cargo:rustc-env=SQUAD_BUILD_DATE={date}");
    println!(
        "cargo:rustc-env=SQUAD_BUILD_TARGET={}",
        std::env::var("TARGET").expect("Cargo target")
    );
}
