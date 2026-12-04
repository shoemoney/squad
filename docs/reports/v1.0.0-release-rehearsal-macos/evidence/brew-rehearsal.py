#!/usr/bin/env python3
import functools
import http.server
import json
import os
from pathlib import Path
import shutil
import subprocess as sp
import tempfile
import threading
root = Path.cwd()
evidence = root / 'docs/reports/v1.0.0-release-rehearsal-macos/evidence'
scratch = Path(tempfile.mkdtemp(prefix='brew-rehearsal-', dir=Path.home() / 'squad-build/release-verifier-mac'))
server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(root / 'target/distrib')))
threading.Thread(target=server.serve_forever, daemon=True).start()
mirror = 'http://127.0.0.1:' + str(server.server_port)
tap = 'squad-rehearsal/local-verifier-mac'
formula = tap + '/squad'
env = dict(os.environ, HOME=str(scratch / 'home'), HOMEBREW_NO_AUTO_UPDATE='1', HOMEBREW_NO_ANALYTICS='1',
           HOMEBREW_NO_INSTALL_CLEANUP='1', HOMEBREW_NO_INSTALL_UPGRADE='1', HOMEBREW_NO_INSTALLED_DEPENDENTS_CHECK='1',
           XDG_CONFIG_HOME=str(scratch / 'home/.config'), HOMEBREW_CACHE=str(scratch / 'cache'), HOMEBREW_LOGS=str(scratch / 'logs'), HOMEBREW_TEMP=str(scratch / 'tmp'))
Path(env['HOME']).mkdir()
results = {}
def run(label, command, environment=env):
    with (evidence / ('brew-' + label + '.log')).open('w') as log:
        log.write('$ ' + ' '.join(map(str, command)) + '\n'); log.flush()
        rc = sp.call(list(map(str, command)), stdout=log, stderr=sp.STDOUT, env=environment, cwd=scratch)
    results[label] = rc
    return rc
try:
    assert run('render', ['python3', root / 'dist/homebrew/render.py', '--rehearsal-target', 'aarch64-apple-darwin', '--base-url', mirror]) == 0
    assert run('tap-create', ['brew', 'tap-new', '--no-git', tap]) == 0
    tapdir = Path(sp.check_output(['brew', '--repository', tap], env=env, text=True).strip())
    (tapdir / 'Formula').mkdir(exist_ok=True)
    shutil.copy2(root / 'target/homebrew/squad.rb', tapdir / 'Formula/squad.rb')
    shutil.copy2(root / 'target/homebrew/squad.rb', evidence / 'squad-local.rb')
    assert run('trust', ['brew', 'trust', '--formula', formula]) == 0
    assert run('ruby-syntax', ['/usr/bin/ruby', '-c', tapdir / 'Formula/squad.rb']) == 0
    run('audit', ['brew', 'audit', '--strict', formula])
    assert run('install', ['brew', 'install', formula]) == 0
    prefix = Path(sp.check_output(['brew', '--prefix', 'squad'], env=env, text=True).strip())
    factory = dict(HOME=env['HOME'], PATH='/usr/bin:/bin:/usr/sbin:/sbin', TERM='dumb', SQUAD_PING='off', SQUAD_CATALOG='off',
                   HTTP_PROXY='http://127.0.0.1:9', HTTPS_PROXY='http://127.0.0.1:9')
    assert run('version', [prefix / 'bin/squad', '--version'], factory) == 0
    assert run('offline', [prefix / 'bin/squad', '--env-file', '/dev/null', '--no-ping', '--no-catalog-update', 'modes'], factory) == 0
    run('test', ['brew', 'test', formula])
    run('linkage', ['brew', 'linkage', '--test', 'squad'])
finally:
    # No shared package existed in the recorded baseline; only our formula is removed.
    run('uninstall', ['brew', 'uninstall', formula])
    run('untrust', ['brew', 'untrust', '--formula', formula])
    run('untap', ['brew', 'untap', tap])
    server.shutdown(); server.server_close()
    (evidence / 'brew-receipt.json').write_text(json.dumps(results, indent=2) + '\n')
    shutil.rmtree(scratch)
assert all(rc == 0 for rc in results.values()), results
