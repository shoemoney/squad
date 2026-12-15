#![cfg(unix)]
#[path = "support/fakecli.rs"]
mod fakecli;
#[test]
fn fake_cli_writes_assert_json() {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let script = fakecli::write(dir.path(), "success");
    let env = fakecli::env(dir.path());
    let mut child = std::process::Command::new(fakecli::interpreter())
        .arg(script)
        .args(["exec", "--json", "-"])
        .current_dir(dir.path())
        .env_clear()
        .envs(env)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"<<<SQUAD_ANSWER:0123456789abcdef>>>")
        .unwrap();
    assert!(child.wait().unwrap().success());
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.path().join("assert.json")).unwrap()).unwrap();
    assert_eq!(record["argv"], serde_json::json!(["exec", "--json", "-"]));
    assert_eq!(record["stdin_bytes"], 35);
    assert_eq!(
        std::fs::canonicalize(record["cwd"].as_str().unwrap()).unwrap(),
        std::fs::canonicalize(dir.path()).unwrap()
    );
    assert!(record["env"]["OPENROUTER_API_KEY"].is_null());
}

#[test]
fn case_23b_doctor_refuses_muse_proof_before_consent_spend_or_save() {
    use squad::cli_seats::{CliKind, CliSettings, detect, workspace};
    use std::{collections::BTreeMap, path::PathBuf};
    for (mode, answer) in [
        ("muse-proof", "prove\n"),
        ("muse-proof", "\n"),
        ("muse-proof-fail", "prove\n"),
    ] {
        let t = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(t.path()).unwrap();
        let bin = fakecli::write(&root.join("fixture"), mode);
        let mut env = fakecli::env(&root);
        env.insert("OPENROUTER_API_KEY".into(), "synthetic-doctor".into());
        env.insert(
            "XDG_CONFIG_HOME".into(),
            root.join("config").display().to_string(),
        );
        env.insert(
            "SQUAD_DATA_DIR".into(),
            root.join("data").display().to_string(),
        );
        let home = PathBuf::from(&env["XDG_CONFIG_HOME"]);
        std::fs::create_dir_all(home.join("muse")).unwrap();
        squad::config::write_private(
            &home.join("muse/auth.json"),
            r#"{"providers":{"meta":{"mechanism":"oauth"}}}"#,
        )
        .unwrap();
        let launch = root.join("launch");
        std::fs::create_dir(&launch).unwrap();
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let pin = runtime
            .block_on(detect::confirm(
                CliKind::Muse,
                &bin,
                &launch,
                &CliSettings::default(),
                &env,
            ))
            .unwrap();
        let seat_file = squad::config::seats_file(&env).unwrap();
        squad::config::save_seat_lines(&seat_file, &detect::pin_lines(CliKind::Muse, &pin))
            .unwrap();
        let before = std::fs::read(&seat_file).unwrap();
        let mut child_env: BTreeMap<String, String> = env;
        child_env.insert("PATH".into(), "/usr/bin:/bin".into());
        let output = std::process::Command::new(fakecli::interpreter())
            .args(["-c",r#"
import os,sys,subprocess,select,time,errno
master,slave=os.openpty()
p=subprocess.Popen([sys.argv[1],'doctor','--seats','--prove','muse'],stdin=slave,stdout=slave,stderr=slave,cwd=sys.argv[2])
# Keep our slave descriptor alive until the child exits. A transient master
# EOF must never close the terminal on a live child or discard buffered output.
# Process completion, not platform-specific PTY readiness/EOF, owns teardown.
os.set_blocking(master,False)
data=b'';sent=False;deadline=time.monotonic()+60
try:
 while p.poll() is None:
  if time.monotonic()>=deadline:
   p.kill();p.wait()
   raise RuntimeError('doctor proof timed out before exit; output='+repr(data))
  if select.select([master],[],[],.05)[0]:
   try: chunk=os.read(master,65536)
   except BlockingIOError: continue
   if chunk: data+=chunk
   if b'type prove' in data and not sent:
    os.write(master,sys.argv[3].encode());sent=True
 status=p.wait()
 # Keep the slave open while draining: macOS may discard unread PTY output
 # when the last slave closes. The nonblocking master stops at EAGAIN.
 # After exit all output is buffered; drain it before closing either end.
 while True:
  try: chunk=os.read(master,65536)
  except BlockingIOError: break
  except OSError as e:
   if e.errno==errno.EIO: break
   raise
  if not chunk: break
  data+=chunk
 os.close(slave);slave=None
finally:
 if p.poll() is None: p.kill();p.wait()
 if slave is not None: os.close(slave)
 os.close(master)
sys.stdout.buffer.write(data)
if not data:
 print('empty doctor PTY capture: child_status='+str(status)+'; interpreter='+sys.executable+'; PATH='+repr(os.environ.get('PATH'))+'; argv='+repr(sys.argv[1:3]),file=sys.stderr)
sys.exit(status)
"#,env!("CARGO_BIN_EXE_squad"),root.to_str().unwrap(),answer])
            .env_clear().envs(child_env).output().unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let diagnostics = format!(
            "fixture={mode:?}, answer={answer:?}, wrapper_status={:?}, interpreter={}, PATH={:?}, stdout={:?}, stderr={:?}",
            output.status,
            fakecli::interpreter().display(),
            "/usr/bin:/bin",
            output.stdout,
            output.stderr,
        );
        assert!(!text.contains("type prove"), "{diagnostics}; {text}");
        assert_eq!(
            output.status.code(),
            Some(1),
            "doctor must exit normally with a refusal: {diagnostics}; {text}"
        );
        assert!(
            text.contains("Local proof cannot change this refusal"),
            "{diagnostics}; {text}"
        );
        assert!(
            text.contains("Use OpenRouter (recommended)"),
            "{diagnostics}; {text}"
        );
        assert_eq!(std::fs::read(&seat_file).unwrap(), before);
        assert!(!root.join("fixture/spawns").exists());
        assert!(workspace::check_private(&root.join("runtime")).is_ok());
    }
}
