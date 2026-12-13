//! Synthetic CLI used only by offline tests. It never reads the user's login.
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};
pub fn write(dir: &Path, mode: &str) -> PathBuf {
    fs::create_dir_all(dir).unwrap();
    let script = dir.join("fake-cli.py");
    let template = r#"import os, sys, json, re, time, subprocess
ROOT = __ROOT__
MODE = __MODE__
args = sys.argv[1:]
if args == ['--version']:
    print('synthetic-1'); sys.exit(0)
if args == ['--help']:
    print('--disable --sandbox --skip-git-repo-check --ephemeral --ignore-rules --json'); sys.exit(0)
if args == ['login', 'status']:
    print('synthetic plan login'); sys.exit(0)
text = sys.stdin.read()
record = {'argv': args, 'cwd': os.getcwd(), 'env': dict(os.environ), 'stdin_bytes': len(text.encode()), 'stdin': text, 'started': time.time(), 'files': os.listdir('.')}
if os.environ.get('CODEX_HOME'):
    record['owned_config'] = open(os.environ['CODEX_HOME']+'/config.toml').read()
with open(ROOT + '/assert.json', 'w') as f: json.dump(record, f)
with open(ROOT + '/spawns', 'a') as f: f.write('spawn\n')
with open(ROOT + '/timeline', 'a') as f: f.write(json.dumps({'event':'start','at':time.time()})+'\n')
if MODE == 'quota': print('quota exceeded', file=sys.stderr); sys.exit(1)
if MODE == 'logout': print('not logged in', file=sys.stderr); sys.exit(1)
if MODE == 'overflow': print('context length exceeded', file=sys.stderr); sys.exit(1)
if MODE == 'unknown': sys.exit(17)
if MODE == 'hang': time.sleep(60)
if MODE == 'tool': print(json.dumps({'type':'item.started','item':{'type':'command_execution'}}),flush=True); time.sleep(60)
if MODE == 'eventcap': print('x' * (1024*1024+1),flush=True); time.sleep(60)
if MODE == 'stderr': print('x' * 70000,file=sys.stderr,flush=True); time.sleep(60)
if MODE == 'update':
    with open(__file__, 'a') as f: f.write('\n# updated\n')
if MODE == 'grandchild':
    p = subprocess.Popen(['/bin/sh','-c',"trap '' TERM; exec sleep 60"])
    with open(ROOT+'/pid','w') as f: f.write(str(p.pid))
    time.sleep(60)
if MODE in ['delay','plain-delay']: time.sleep(.15)
nonce = re.findall(r'<<<SQUAD_ANSWER:([0-9a-f]{16})>>>',text)[-1]
answer = 'A synthetic PRD with Unicode: café.'
if os.path.exists(ROOT+'/answer'): answer = open(ROOT+'/answer').read()
if MODE == 'empty': answer = ''
if MODE == 'protocol': answer = 'no markers'
else: answer = '<<<SQUAD_ANSWER:'+nonce+'>>>\n'+answer+'\n<<<END_SQUAD_ANSWER:'+nonce+'>>>'
if MODE == 'plain-delay': print(answer,flush=True)
else: print(json.dumps({'type':'item.completed','item':{'type':'agent_message','text':answer}}),flush=True)
record['finished'] = time.time()
with open(ROOT+'/timeline','a') as f: f.write(json.dumps({'event':'end','at':time.time()})+'\n')
with open(ROOT+'/assert.json','w') as f: json.dump(record,f)
"#;
    let script_text = template
        .replace(
            "__ROOT__",
            &serde_json::to_string(dir.to_str().unwrap()).unwrap(),
        )
        .replace("__MODE__", &serde_json::to_string(mode).unwrap());
    fs::write(
        &script,
        format!("#!{}\n{script_text}", interpreter().display()),
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
    fs::canonicalize(script).unwrap()
}
pub fn interpreter() -> PathBuf {
    let out = std::process::Command::new("python3")
        .args(["-c", "import sys; print(sys.executable)"])
        .output()
        .unwrap();
    assert!(out.status.success());
    fs::canonicalize(String::from_utf8(out.stdout).unwrap().trim()).unwrap()
}
pub fn env(dir: &Path) -> BTreeMap<String, String> {
    let home = dir.join("real-home");
    fs::create_dir_all(home.join(".codex")).unwrap();
    fs::write(home.join(".codex/auth.json"), "synthetic credential").unwrap();
    let runtime = dir.join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    fs::set_permissions(&runtime, fs::Permissions::from_mode(0o700)).unwrap();
    [
        ("HOME", home),
        ("XDG_RUNTIME_DIR", runtime.clone()),
        ("TMPDIR", runtime),
        ("XDG_DATA_HOME", dir.join("data")),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v.to_string_lossy().into_owned()))
    .collect()
}
