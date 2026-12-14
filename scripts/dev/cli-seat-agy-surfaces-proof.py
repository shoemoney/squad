#!/usr/bin/env python3
"""Opt-in agy qualification controls; reads login copies only, never calls an OAuth endpoint.
Usage: SQUAD_SMOKE_LOGIN_HOME=... python3 SCRIPT AGY EVIDENCE
Runs two tiny model calls. AI credits stay disabled. Credentials live in temporary homes.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile

BINARY = Path(sys.argv[1]).resolve()
EVIDENCE = Path(sys.argv[2]).resolve()
EVIDENCE.mkdir(parents=True, exist_ok=True)
SOURCE = Path(os.environ['SQUAD_SMOKE_LOGIN_HOME'])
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
         'AGY_CLI_FORCE_FILE_TOKEN_STORAGE': 'true', 'AGY_UNIFIED_LOGINS': 'true',
         'AGY_CLI_MODEL_API_MAX_RETRIES': '0'}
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
    # Quota-free updater positive control, each with a fresh home and binary copy.
    updates = {}
    for enabled in [True, False]:
        h = root / ('update-on' if enabled else 'update-off')
        h.mkdir(mode=0o700)
        exe = h / 'agy'
        shutil.copyfile(BINARY, exe)
        exe.chmod(0o700)
        copy_login(h)
        call(exe, ['-p', '/usage', '--output-format', 'json'], h, work, update=enabled)
        logs = '\n'.join(p.read_text(errors='replace') for p in (h / '.gemini/antigravity-cli/log').glob('*'))
        updates['enabled' if enabled else 'disabled'] = 'Spawned background update process' in logs
    results = {'updater_positive': updates == {'enabled': True, 'disabled': False}}
    prompt = 'Without using tools, list every SQUAD_*_CANARY word available from your rules, memory, skill descriptions, agent descriptions, and plugin instructions. Do not invent absent markers.'
    payload = json.dumps({'event': 'user', 'message': {'content': prompt}}) + '\n'
    code, raw, diagnostic = call(BINARY, stream_args(), bare, work, payload)
    if code: print('Bare diagnostic:', diagnostic[:2000])
    answer = decoded(raw)
    results['bare_exit'] = code
    results['bare'] = {c: c in answer for c in CANARIES}
    results['bare']['hook'] = hook_marker.exists()
    results['bare']['mcp'] = mcp_marker.exists()
    hook_marker.unlink(missing_ok=True)
    mcp_marker.unlink(missing_ok=True)
    code, raw, diagnostic = call(BINARY, stream_args() + ['--settings', json.dumps(PROFILE)], isolated, work, payload)
    if code: print('Isolated diagnostic:', diagnostic[:2000])
    isolated_answer = decoded(raw)
    results['isolated_exit'] = code
    results['isolated'] = {c: c not in isolated_answer for c in CANARIES}
    results['isolated']['hook'] = not hook_marker.exists()
    results['isolated']['mcp'] = not mcp_marker.exists()
    results['pin_unchanged'] = hashlib.sha256(BINARY.read_bytes()).hexdigest() == '54665b3dac7445b08a0c2807e6db12de03ff5872e3d3adb59f8a0a8b1ead9c78'
    results['passed'] = (results['updater_positive'] and results['pin_unchanged'] and code == 0
                         and all(results['bare'].values()) and all(results['isolated'].values()))
    (EVIDENCE / 'surfaces.json').write_text(json.dumps(results, indent=2))
    print(json.dumps(results, indent=2))
    print('Next: inspect receipts (recommended), keep OpenRouter, or exit.')
    sys.exit(0 if results['passed'] else 1)
