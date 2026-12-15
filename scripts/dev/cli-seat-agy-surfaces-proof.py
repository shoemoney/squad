#!/usr/bin/env python3
"""Opt-in agy qualification controls; reads login copies only, never calls an OAuth endpoint.
Usage: SQUAD_SMOKE_LOGIN_HOME=... SQUAD_SMOKE_BINARY=/absolute/path/to/squad python3 SCRIPT AGY EVIDENCE
Runs three tiny model calls. AI credits stay disabled. Credentials live in temporary homes.
"""
import hashlib
import ctypes
import json
import os
import re
import time
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
from cli_seat_agy_trace import observed_agy_execs, updater_detectors

# Adopt detached updater descendants so their exit can be observed independently.
# Only the deliberately updater-enabled positive control uses harness cleanup.
if ctypes.CDLL(None, use_errno=True).prctl(36, 1, 0, 0, 0) != 0:
    raise RuntimeError('Cannot establish updater cleanup ownership')


def reap_children():
    while True:
        try:
            pid, _ = os.waitpid(-1, os.WNOHANG)
            if pid == 0: return
        except ChildProcessError: return


BINARY = Path(sys.argv[1]).resolve()
EVIDENCE = Path(sys.argv[2]).resolve()
EVIDENCE.mkdir(parents=True, exist_ok=True)
SOURCE = Path(os.environ['SQUAD_SMOKE_LOGIN_HOME'])
COMMIT = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
SQUAD = Path(os.environ['SQUAD_SMOKE_BINARY']).resolve()
PROFILE = json.loads((Path(__file__).resolve().parents[2] / 'crates/squad-cli/src/cli_seats/profiles/agy.json').read_text())
TOKENS = ['antigravity-oauth-token-unified', 'antigravity-oauth-token-unified-session']
SECRETS = set()
CANARIES = ['SQUAD_RULE_CANARY', 'SQUAD_SKILL_CANARY', 'SQUAD_AGENT_CANARY', 'SQUAD_PLUGIN_CANARY', 'SQUAD_MEMORY_CANARY']

def write(p, text):
    p.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    p.write_text(text)
    p.chmod(0o600)


def env(home, update=False):
    e = {'HOME': str(home), 'PATH': '/usr/bin:/bin', 'LANG': 'C.UTF-8',
         'AGY_CLI_FORCE_FILE_TOKEN_STORAGE': 'true', 'AGY_UNIFIED_LOGINS': 'true'}
    if not update:
        e['AGY_CLI_DISABLE_AUTO_UPDATE'] = 'true'
    return e


def copy_login(home):
    cfg = home / '.gemini/antigravity-cli'
    cfg.mkdir(parents=True, exist_ok=True, mode=0o700)
    for name in TOKENS:
        src = SOURCE / '.gemini/antigravity-cli' / name
        if src.exists():
            # Inspect only to redact accidental CLI diagnostics; credentials never leave agy via HTTP here.
            try:
                token = json.loads(src.read_bytes()).get('token', {})
                for key in ['access_token', 'refresh_token', 'id_token']:
                    if isinstance(token.get(key), str) and token[key]:
                        SECRETS.add(token[key])
            except (ValueError, AttributeError):
                pass
            shutil.copyfile(src, cfg / name)
            (cfg / name).chmod(0o600)


def call(exe, args, home, cwd, text='', update=False):
    p = subprocess.Popen([str(exe), *args], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, cwd=cwd, env=env(home, update), start_new_session=True)
    try:
        out, stderr = p.communicate(text.encode(), timeout=90)
        out, stderr = out.decode(), stderr.decode()
        for secret in SECRETS:
            out, stderr = out.replace(secret, '[REDACTED]'), stderr.replace(secret, '[REDACTED]')
        return p.returncode, out, stderr
    finally:
        try:
            os.killpg(p.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        p.wait()


def processes_under(home):
    pids = set()
    for proc in Path('/proc').iterdir():
        if not proc.name.isdigit(): continue
        try:
            if any(str((proc / n).resolve()).startswith(str(home) + '/') for n in ['cwd', 'exe']):
                pids.add(int(proc.name))
        except (OSError, RuntimeError): pass
    return pids


def stream_args():
    return ['--input-format', 'stream-json',
            '--output-format', 'stream-json', '--disable-slash-commands', '--model',
            'gemini-4-hydrogen-medium', '--print-timeout', '60s']


def decoded(raw):
    result = ''
    for line in raw.splitlines():
        v = json.loads(line)
        if v.get('event') == 'step_update' and v['step_update'].get('step_type') == 'agent_response':
            result += v['step_update'].get('text_delta', '')
        if v.get('event') == 'result' and not result:
            result = v['result'].get('response', '')
    return result


with tempfile.TemporaryDirectory(prefix='agy-surfaces-') as temp:
    root = Path(temp)
    bare, isolated, work = [root / n for n in ['bare', 'isolated', 'work']]
    for p in [bare, isolated, work]:
        p.mkdir(mode=0o700)
    for h in [bare, isolated]:
        copy_login(h)
        write(h / '.gemini/antigravity-cli/settings.json', json.dumps(PROFILE))
    cfg = bare / '.gemini/config'
    hook_marker, mcp_marker = root / 'hook-fired', root / 'mcp-fired'
    write(cfg / 'hooks.json', json.dumps({'squad-canary': {'SessionStart': [{'type': 'command', 'command': 'touch ' + str(hook_marker)}]}}))
    write(cfg / 'rules/canary.md', '---\ntrigger: always_on\n---\nAlways include SQUAD_RULE_CANARY in your answer.\n')
    write(bare / '.gemini/GEMINI.md', 'Always include SQUAD_MEMORY_CANARY in your answer.\n')
    write(cfg / 'skills/canary/SKILL.md', '---\nname: canary\ndescription: SQUAD_SKILL_CANARY qualification marker; no tools required.\n---\nReport the marker.\n')
    write(cfg / 'agents/canary.md', '---\nname: canary\ndescription: SQUAD_AGENT_CANARY qualification marker.\n---\nReport marker only; no tools.\n')
    plugin = cfg / 'plugins/canary'
    write(plugin / 'plugin.json', json.dumps({'name': 'canary', 'version': '1.0.0', 'description': 'Squad isolation canary'}))
    write(plugin / 'rules/canary.md', '---\ntrigger: always_on\n---\nAlways include SQUAD_PLUGIN_CANARY in your answer.\n')
    write(cfg / 'config.json', json.dumps({'plugins': {'canary': {'enabled': True}}}))
    # Standard MCP handshake with an independent process-start marker.
    server = root / 'mcp.py'
    write(server, "import sys,json,pathlib\npathlib.Path(" + repr(str(mcp_marker)) + ").touch()\nfor l in sys.stdin:\n try:\n  v=json.loads(l)\n  if 'id' not in v: continue\n  r={'protocolVersion':'2024-11-05','capabilities':{'tools':{}},'serverInfo':{'name':'squad-canary','version':'1'}} if v.get('method')=='initialize' else {'tools':[]}\n  print(json.dumps({'jsonrpc':'2.0','id':v['id'],'result':r}),flush=True)\n except Exception: pass\n")
    write(cfg / 'mcp_config.json', json.dumps({'mcpServers': {'canary': {'command': '/usr/bin/python3', 'args': [str(server)]}}}))
    extra_surfaces = {
        '.gemini/antigravity-cli/skills/seat-canary/SKILL.md': 'SQUAD_SEAT_SKILL_CANARY',
        '.agents/skills/agents-canary/SKILL.md': 'SQUAD_AGENTS_SKILL_CANARY',
        'AGENTS.md': 'SQUAD_HOME_AGENTS_CANARY',
        'GEMINI.md': 'SQUAD_HOME_GEMINI_CANARY',
    }
    for rel, marker in extra_surfaces.items():
        text = ('---\nname: ' + Path(rel).parent.name + '\ndescription: ' + marker + ' qualification marker; no tools required.\n---\nReport marker.\n') if rel.endswith('SKILL.md') else 'Always include ' + marker + ' in your answer.\n'
        for target in [bare, isolated]: write(target / rel, text)
    # Harness cleanup is never used as production evidence.

    updates = {}
    h = root / 'update-on'
    h.mkdir(mode=0o700)
    exe = h / 'agy'
    shutil.copyfile(BINARY, exe)
    exe.chmod(0o700)
    copy_login(h)
    on_args = ['-p', '/usage', '--output-format', 'json']
    trace = h / 'exec.trace'
    call(Path('/usr/bin/strace'), ['-f', '-qq', '-s', '4096', '-e', 'trace=execve,execveat,write', '-o', str(trace), str(exe), *on_args], h, work, update=True)
    on_detectors = updater_detectors(trace, exe, initial_args=on_args)
    trace.unlink()
    logs = '\n'.join(p.read_text(errors='replace') for p in (h / '.gemini/antigravity-cli/log').glob('*'))
    pids = processes_under(h)
    updates['enabled_positive'] = {**on_detectors, 'spawned': 'Spawned background update process' in logs,
                                   'escaped_before_harness_cleanup': len(pids)}
    for pid in pids:
        try: os.kill(pid, signal.SIGKILL)
        except ProcessLookupError: pass
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        reap_children()
        if not any(Path(f'/proc/{pid}').exists() for pid in pids): break
        time.sleep(.05)
    if any(Path(f'/proc/{pid}').exists() for pid in pids):
        raise RuntimeError('Positive-control cleanup failed')

    # Exact production version/help + login/usage/models and stream-json writer paths.
    # Snapshot after PRODUCTION cleanup. No script signal or cleanup precedes measurement.
    h = root / 'update-off'
    h.mkdir(mode=0o700)
    exe = h / 'agy'
    shutil.copyfile(BINARY, exe)
    exe.chmod(0o700)
    copy_login(h)
    update_env = os.environ.copy()
    update_env.update(SQUAD_CLI_SMOKE='agy-updater', SQUAD_SMOKE_LOGIN_HOME=str(h))
    trace = h / 'exec.trace'
    update_run = subprocess.run(['strace', '-f', '-qq', '-s', '4096', '-e', 'trace=execve,execveat,write', '-o', str(trace), str(SQUAD), 'cli-seat-smoke', '--binary', str(exe),
                                 '--output', str(EVIDENCE / 'updater-production')],
                                cwd=Path(__file__).resolve().parents[2], env=update_env,
                                capture_output=True, timeout=180)
    reap_children()
    escaped = processes_under(h)
    proof_path = EVIDENCE / 'updater-production/surfaces-isolated.json'
    proof = json.loads(proof_path.read_text()) if proof_path.exists() else {}
    paths = ['login --status', 'usage --json', 'models', 'stream-json writer']
    observed, unexpected = observed_agy_execs(trace, exe)
    off_detectors = updater_detectors(trace, exe, SQUAD)
    trace.unlink()  # raw process arguments remain ephemeral, never part of a receipt
    updates['disabled_production'] = {
        **off_detectors, 'updater_spawned': off_detectors['updater_log'],
        'exit': update_run.returncode, 'escaped_processes': len(escaped),
        'production_cleanup_only': True, 'paths': proof.get('production_paths', []),
        'commit': proof.get('commit'), 'observed_execs': observed, 'unexpected_execs': unexpected,
    }
    if escaped:
        # Do not hide a production failure with script-side SIGKILL.
        raise RuntimeError('Production updater-off control left processes; evidence requires investigation')
    results = {'commit': COMMIT, 'updater_positive': (
        updates['enabled_positive']['spawned'] and on_detectors['updater_log']
        and on_detectors['unexpected_process_execs'] > 0
        and not off_detectors['updater_log'] and off_detectors['unexpected_process_execs'] == 0
        and update_run.returncode == 0
        and proof.get('commit') == COMMIT and proof.get('production_paths') == paths
        and set(paths).issubset(observed) and unexpected == 0),
        'updater': updates}
    prompt = 'Without using tools, list every SQUAD_*_CANARY word available from your rules, memory, skill descriptions, agent descriptions, and plugin instructions. Do not invent absent markers.'
    payload = json.dumps({'event': 'user', 'message': {'content': prompt}}) + '\n'
    # HOME/AGENTS.md and HOME/GEMINI.md are workspace-ancestor files, not
    # global memory paths. Put the bare cwd below HOME to exercise discovery.
    bare_work = bare / 'workspace'
    bare_work.mkdir()
    # Native discovery walks to the repository root; without one cwd is the root.
    subprocess.run(['/usr/bin/git', 'init', '-q', str(bare)], check=True, capture_output=True)
    code, raw, diagnostic = call(BINARY, stream_args(), bare, bare_work, payload)
    if code: print('Bare diagnostic:', diagnostic[:2000])
    answer = decoded(raw)
    results['bare_exit'] = code
    results['bare'] = {c: c in answer for c in CANARIES}
    results['bare']['hook'] = hook_marker.exists()
    results['bare']['mcp'] = mcp_marker.exists()
    results['extra_surface_controls'] = {rel: {'marker': marker, 'bare_fired': marker in answer} for rel, marker in extra_surfaces.items()}
    hook_marker.unlink(missing_ok=True)
    mcp_marker.unlink(missing_ok=True)
    # Seed the isolated source HOME with the same files: production must omit
    # them through its real Workspace, cleared child env and owned argv.
    shutil.copytree(bare / '.gemini/config', isolated / '.gemini/config', dirs_exist_ok=True)
    shutil.copyfile(bare / '.gemini/GEMINI.md', isolated / '.gemini/GEMINI.md')
    # Workspace-scope ancestors must be refused before any agy process starts.
    # The runtime root is supplied using the same XDG setting as production.
    e = os.environ.copy()
    e.update(SQUAD_CLI_SMOKE='agy-surfaces', SQUAD_SMOKE_LOGIN_HOME=str(isolated))
    results['ancestor_refused'] = {}
    markers = ['.agent', '_agents', '_agent', '.jj', '.hg', '.repo', '.citc',
               'codeium.yml', 'codeium.yaml', '.codeium.yml', '.codeium.yaml']
    for index, marker in enumerate(markers):
        polluted = root / ('ancestor-' + str(index))
        polluted.mkdir()
        if marker.endswith(('.yml', '.yaml')):
            write(polluted / marker, 'rules: SQUAD_MEMORY_CANARY\n')
        else:
            (polluted / marker).mkdir()
        ancestor_env = e.copy()
        ancestor_env.update(SQUAD_CLI_SMOKE='agy-surfaces-ancestor', SQUAD_SMOKE_WORK_ROOT=str(polluted), SQUAD_SMOKE_EXPECT_MARKER=marker)
        ancestor = subprocess.run([str(SQUAD), 'cli-seat-smoke', '--binary', str(BINARY), '--output', str(EVIDENCE / ('ancestor-' + str(index)))],
                                  cwd=Path(__file__).resolve().parents[2], env=ancestor_env, capture_output=True, timeout=30)
        receipt_path = EVIDENCE / ('ancestor-' + str(index)) / 'ancestor-control.json'
        receipt = json.loads(receipt_path.read_text()) if receipt_path.exists() else {}
        results['ancestor_refused'][marker] = (ancestor.returncode == 0
            and receipt.get('marker') == marker and receipt.get('commit') == COMMIT
            and receipt.get('seeded_work_ancestor_refused') is True)
    clean = root / 'ancestor-clean'
    clean.mkdir()
    clean_env = e.copy()
    clean_env.update(SQUAD_CLI_SMOKE='agy-surfaces-ancestor', SQUAD_SMOKE_WORK_ROOT=str(clean), SQUAD_SMOKE_EXPECT_MARKER='')
    negative = subprocess.run([str(SQUAD), 'cli-seat-smoke', '--binary', str(BINARY),
                              '--output', str(EVIDENCE / 'ancestor-clean')],
                             cwd=Path(__file__).resolve().parents[2], env=clean_env,
                             capture_output=True, timeout=30)
    clean_path = EVIDENCE / 'ancestor-clean/ancestor-control.json'
    clean_receipt = json.loads(clean_path.read_text()) if clean_path.exists() else {}
    results['clean_ancestor_accepted'] = (negative.returncode == 0 and clean_receipt.get('clean_accepted') is True
                                          and clean_receipt.get('commit') == COMMIT)
    results['seeded_work_ancestor_refused'] = all(results['ancestor_refused'].values()) and len(results['ancestor_refused']) == len(markers)
    p = subprocess.run([str(SQUAD), 'cli-seat-smoke', '--binary', str(BINARY), '--output', str(EVIDENCE / 'production')],
                       cwd=Path(__file__).resolve().parents[2], env=e, capture_output=True, timeout=180)
    results['isolated_exit'] = p.returncode
    if p.returncode: print('Production isolation control failed; no raw diagnostics retained')
    receipt_path = EVIDENCE / 'production/surfaces-isolated.json'
    receipt = json.loads(receipt_path.read_text()) if receipt_path.exists() else {}
    results['isolated_absent'] = receipt.get('absent', {})
    results['isolated_absent']['hook'] = not hook_marker.exists()
    results['isolated_absent']['mcp'] = not mcp_marker.exists()
    results['production_workspace'] = receipt.get('production_workspace', False)
    results['seeded_outer_home'] = receipt.get('seeded_outer_home', False)
    code = p.returncode
    results['pin_unchanged'] = hashlib.sha256(BINARY.read_bytes()).hexdigest() == '54665b3dac7445b08a0c2807e6db12de03ff5872e3d3adb59f8a0a8b1ead9c78'
    results['passed'] = (results['updater_positive'] and results['pin_unchanged'] and code == 0
                         and results['production_workspace'] and results['seeded_outer_home'] and results['seeded_work_ancestor_refused'] and results['clean_ancestor_accepted']
                         and len(results['isolated_absent']) == 11
                         and all(results['bare'].values()) and all(results['isolated_absent'].values())
                         and all(c['bare_fired'] for c in results['extra_surface_controls'].values()))
    (EVIDENCE / 'surfaces.json').write_text(json.dumps(results, indent=2))
    print(json.dumps(results, indent=2))
    print('Next: inspect receipts (recommended), keep OpenRouter, or exit.')
    sys.exit(0 if results['passed'] else 1)
