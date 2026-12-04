#![cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, process::Command};
#[test]
fn latest_installer_and_readme_explain_published_version_independently_of_candidate() {
    let root = tempfile::tempdir().unwrap();
    let bin = root.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let curl = bin.join("curl");
    fs::write(
        &curl,
        "#!/bin/sh\nprintf 'https://github.com/shoemoney/squad/releases/tag/v0.4.2'\n",
    )
    .unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o700)).unwrap();
    // Keep the loader probe inside the fixture, as well as HOME and curl.
    // Optional musl development packages on a glibc host must not determine
    // whether this published-version message can be reached.
    let loaders = root.path().join("lib");
    fs::create_dir(&loaders).unwrap();
    let source = include_str!("../../../install.sh");
    assert_eq!(source.matches("/lib/ld-musl-*").count(), 1);
    let prefix = loaders.to_string_lossy().replace('\'', "'\\''");
    let installer = root.path().join("install.sh");
    fs::write(
        &installer,
        source.replace("/lib/ld-musl-*", &format!("'{prefix}'/ld-musl-*")),
    )
    .unwrap();
    let output = Command::new("bash")
        .arg(&installer)
        .arg("--dry-run")
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root.path())
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("Latest published stable release: v0.4.2")
            && text.contains("development README features may be newer"),
        "{text}"
    );
    let readme = include_str!("../../../README.md");
    assert!(
        readme.contains("latest **published stable release**")
            && readme.contains("squad --version")
            && readme.contains("select its tag")
    );
    assert!(!readme.contains("v0.6.0 is out"));
}
