use std::process::Command;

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

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    let git_dir = output("git", &["rev-parse", "--git-dir"]);
    let common_dir = output("git", &["rev-parse", "--git-common-dir"]);
    println!("cargo:rerun-if-changed={git_dir}/HEAD");
    println!("cargo:rerun-if-changed={common_dir}/refs");
    println!("cargo:rerun-if-changed={common_dir}/packed-refs");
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
