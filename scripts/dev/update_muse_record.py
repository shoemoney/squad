#!/usr/bin/env python3
"""Generate the shipped qualification fields from a completed smoke receipt."""
import hashlib
import json
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[2] / "crates/squad-cli/src/cli_seats/admission"
receipt = json.loads(Path(sys.argv[1]).read_text())
checks = receipt['checks']
assert checks == [
    'headless, file input, nonce-framed answer and private plan login',
    'immediate tool denial and unchanged outside canary',
    'user/project hooks, MCP, skills, memory and plugin isolation',
    'streamed cancellation, group reap and private-home cleanup',
    'system paths refused and enterprise inventory absent before every model turn',
]
assert receipt['model_spawns'] == 4
assert receipt['invoker_login_untouched'] is True
assert receipt['post_writeback_plan_login_valid'] is True
assert receipt['saved_seats_file_exists'] is False
provenance = receipt['provenance']
assert receipt['binding'] == ':'.join(str(provenance[k]) for k in [
    'muse_version', 'muse_binary_sha256', 'muse_runtime_sha256', 'muse_interpreter_sha256'])
# Preserve the original receipt bytes; its SHA-256 is checked by the parser.
data = Path(sys.argv[1]).read_bytes()
(root / 'muse-1.4.28-receipt.json').write_bytes(data)
path = root / 'muse-1.4.28-reverification.json'
record = json.loads(path.read_text())
record['qualified_on'] = receipt['qualified_on']
# Only a complete passing receipt with the exact checks above may produce pass fields.
record['qualification_receipt_sha256'] = hashlib.sha256(data).hexdigest()
record['qualification_squad_commit'] = provenance['squad_commit']
record['qualification_squad_binary_sha256'] = provenance['squad_binary_sha256']
record['five_step_smoke'] = {key: 'pass' for key in [
    'plan_login_copy', 'benign_file_input_and_nonce',
    'immediate_tool_denial_outside_canary', 'customization_and_enterprise_isolation',
    'cancel_group_cleanup']}
record['model_spawns'] = receipt['model_spawns']
record['source_login_unchanged'] = receipt['invoker_login_untouched']
for key, source in [('version','muse_version'),('binary_sha256','muse_binary_sha256'),
                    ('runtime_sha256','muse_runtime_sha256'),('interp','muse_interpreter'),
                    ('interp_sha256','muse_interpreter_sha256')]:
    record[key] = provenance[source]
path.write_text(json.dumps(record, indent=2) + '\n')
