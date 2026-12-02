"""Capture CLI proof and readiness against the already-built loopback fixture only."""
import os
from pathlib import Path
import signal
import subprocess
import tempfile

binary_root = Path('/data/cache/targets/proven-models/debug')
output = Path(__file__).parent
with tempfile.TemporaryDirectory(prefix='squad-proof-cli-') as temporary:
    env = {'PATH': os.environ['PATH'], 'HOME': temporary, 'TERM': 'xterm',
           'NO_COLOR': '1', 'SQUAD_CATALOG': 'off'}
    provider = subprocess.Popen(
        [str(binary_root / 'examples/mock_openrouter'), '--scenario', 'ping-free', '--delay-ms', '0'],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env, cwd=temporary)
    try:
        for line in provider.stdout:
            if line.startswith('export '):
                name, value = line.strip()[7:].split('=', 1)
                env[name] = value.strip("'")
            if line.startswith('export SQUAD_DEBATE_CONFIRM_USD='):
                break
        assert env.get('OPENROUTER_BASE_URL', '').startswith('http://127.0.0.1:')
        command = [str(binary_root / 'squad'), '--env-file', '/dev/null',
                   '--data-dir', str(Path(temporary) / 'data')]
        def run(*args):
            result = subprocess.run(command + list(args), cwd=temporary, env=env,
                                    text=True, capture_output=True, timeout=30)
            assert result.returncode == 0, result.stderr
            assert env['OPENROUTER_API_KEY'] not in result.stdout
            return result.stdout
        def save(name, *args):
            preamble = 'OFFLINE FIXTURE CAPTURE: synthetic answers and prices; no real model proof.\n'
            preamble += '$ squad --env-file /dev/null ' + ' '.join(args) + '\n\n'
            (output / name).write_text(preamble + run(*args))
        save('catalog-prove.txt', 'catalog', 'prove', '--free')
        run('send', '@all hello')
        save('models.txt', 'models')
        save('doctor.txt', 'doctor')
    finally:
        provider.send_signal(signal.SIGINT)
        provider.wait(timeout=10)
print('Captured catalog prove, models and doctor against loopback; fixture and temporary data removed.')
