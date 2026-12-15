import os
from pathlib import Path
import shutil
import subprocess
import ast

repo = Path.cwd()
root = Path('/tmp/squad-media')
for p in ('work', 'private', 'bin', 'outside', 'data'):
    (root / p).mkdir(parents=True, exist_ok=True)
# Use precisely the fake CLI embedded in the repository's real-terminal fixture.
tree = ast.parse((repo/'scripts/dev/test_cli_seat_walkthrough_pty.py').read_text())
fake = next(n.args[0].value for n in ast.walk(tree) if isinstance(n,ast.Call) and isinstance(n.func,ast.Attribute) and n.func.attr=='write_text' and n.args and isinstance(n.args[0],ast.Constant) and isinstance(n.args[0].value,str) and n.args[0].value.startswith('#!/usr/bin/python3'))
(root/'outside/fake-muse').write_text(fake)
(root/'outside/fake-muse').chmod(0o700)
(root/'outside/.muse-version').write_text('fixture')
(root/'outside/muse-bin-fixture').write_text('synthetic payload')
auth=root/'private/.config/muse/auth.json'
auth.parent.mkdir(parents=True,exist_ok=True)
auth.write_text('{"providers":{"meta":{"mechanism":"oauth"}}}')
shutil.copyfile(repo/'install.sh',root/'work/install.sh')
(root/'session.sh').write_text('''
for n in $(compgen -e); do
  case "$n" in OPENROUTER_*|SQUAD_*|XDG_*) unset "$n";; esac
done
export HOME=/tmp/squad-media/private
export XDG_CONFIG_HOME=/tmp/squad-media/private/.config
export SQUAD_DATA_DIR=/tmp/squad-media/data
export PATH=/tmp/squad-media/bin:/usr/bin:/bin
export OPENROUTER_API_KEY=demo
export OPENROUTER_BASE_URL=http://127.0.0.1:18765/api/v1/
export SQUAD_JUDGE_MODEL='~anthropic/claude-fable-latest'
export SQUAD_FX=off
export SQUAD_DAILY_MAX_USD=50
export SQUAD_DEBATE_ROUNDS=1
export SET_YOLO=0
export PS1='demo $ '
cd /tmp/squad-media/work
clear || true
''')
print('Prepared isolated terminal demo with repository fake CLI.')

shutil.copyfile(repo/'docs/media/tapes/mcp-client.py',root/'work/demo-mcp.py')
