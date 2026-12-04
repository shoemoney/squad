#![cfg(unix)]
use std::process::Command;
const SCRIPT: &str = include_str!("../../../setup.sh");
#[test]
fn setup_defaults_to_runtime_and_offers_os_config() {
    assert!(SCRIPT.contains("runtime_only=true"));
    assert!(SCRIPT.contains("--dev-tools) runtime_only=false"));
    assert!(SCRIPT.contains("--config-dir"));
    assert!(SCRIPT.contains("cargo install --path crates/squad-cli"));
    assert!(SCRIPT.contains("Missing .env.example"));
    assert!(
        SCRIPT.find("Running: brew install").unwrap()
            < SCRIPT
                .find("HOMEBREW_NO_AUTO_UPDATE=1 brew install")
                .unwrap()
    );
}
#[test]
fn missing_key_only_is_a_successful_install() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::write(root.join("setup.sh"), SCRIPT).unwrap();
    std::fs::write(root.join(".env.example"), "OPENROUTER_API_KEY=\n").unwrap();
    std::fs::write(root.join("rust-toolchain.toml"), "channel = \"1.90.0\"\n").unwrap();
    let bin = root.join("bin");
    std::fs::create_dir(&bin).unwrap();
    let stub = |name: &str, body: &str| {
        use std::os::unix::fs::PermissionsExt;
        let path = bin.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    for name in ["cc", "make", "pkg-config", "git", "curl", "apt-get"] {
        stub(name, "exit 0");
    }
    stub(
        "uname",
        "case $1 in -s) echo Linux;; -m) echo x86_64;; esac",
    );
    stub(
        "rustup",
        "case \"$*\" in *--version*) echo 'cargo 1.90.0 (fixture)' ;; esac",
    );
    let release = root.join("target/release");
    std::fs::create_dir_all(&release).unwrap();
    let binary = release.join("squad");
    std::fs::write(&binary, "#!/bin/sh\ncase \"$*\" in *--help*) echo doctor;; *) printf 'Credential presence: missing\\nOverall: FAIL\\nMost important next step: set OPENROUTER_API_KEY using the setup instructions.\\nSQUAD_DOCTOR_STATUS=missing_api_key\\n'; exit 1;; esac\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = Command::new("bash")
        .arg(root.join("setup.sh"))
        .arg("--yes")
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("set your key, then run squad doctor"));
    let out = Command::new("bash")
        .arg(root.join("setup.sh"))
        .args(["--yes", "--config-dir"])
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let config_file = root.join(".config/squad/.env");
    assert!(config_file.is_file());
    assert_eq!(
        std::fs::metadata(&config_file)
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );

    std::fs::write(&binary, "#!/bin/sh\ncase \"$*\" in *--help*) echo doctor;; *) printf 'Credential presence: missing\\nData directory: FAIL - permission denied\\nOverall: FAIL\\nSQUAD_DOCTOR_STATUS=failed\\n'; exit 1;; esac\n").unwrap();
    let out = Command::new("bash")
        .arg(root.join("setup.sh"))
        .arg("--yes")
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(!String::from_utf8_lossy(&out.stdout).contains("Install complete"));
    std::fs::remove_file(root.join(".env.example")).unwrap();
    std::fs::remove_file(root.join(".env")).unwrap();
    let out = Command::new("bash")
        .arg(root.join("setup.sh"))
        .args(["--yes", "--no-build"])
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Missing .env.example"));
    assert!(!root.join(".env").exists());
}
