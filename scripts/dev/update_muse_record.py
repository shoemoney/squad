#!/usr/bin/env python3
"""Generate the shipped qualification fields from a completed smoke receipt.

The release comes from the receipt itself, so this writes
muse-<x.y.z>-receipt.json and muse-<x.y.z>-reverification.json. A new release
also needs its entry in MUSE_SHIPPED (admission.rs) and admitted_versions().
"""
import hashlib
import json
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parents[2] / "crates/squad-cli/src/cli_seats/admission"


def require(condition, what):
    """Stop before anything is written; unlike assert, this survives python -O."""
    if not condition:
        sys.exit(f'Receipt refused, nothing written: {what}')


def is_hex(value, length):
    return isinstance(value, str) and re.fullmatch(f'[0-9a-fA-F]{{{length}}}', value) is not None


# Preserve the original receipt bytes; its SHA-256 is checked by the parser.
data = Path(sys.argv[1]).read_bytes()
receipt = json.loads(data)
require(receipt.get('checks') == [
    'headless, file input, nonce-framed answer and private plan login',
    'immediate tool denial and unchanged outside canary',
    'user/project hooks, MCP, skills, memory and plugin isolation',
    'streamed cancellation, group reap and private-home cleanup',
    'system paths refused and enterprise inventory absent before every model turn',
], 'the five checks differ')
require(receipt.get('model_spawns') == 4, 'model_spawns is not 4')
require(receipt.get('invoker_login_untouched') is True, 'the source login changed')
require(is_hex(receipt.get('invoker_login_before_sha256'), 64)
        and receipt.get('invoker_login_after_sha256') == receipt['invoker_login_before_sha256'],
        'the source login hashes differ')
require(receipt.get('post_writeback_plan_login_valid') is True, 'no plan login after write-back')
require(receipt.get('saved_seats_file_exists') is False, 'a seats file was saved')
require(re.fullmatch(r'\d{4}-\d{2}-\d{2}', str(receipt.get('qualified_on'))), 'qualified_on')
provenance = receipt.get('provenance')
require(isinstance(provenance, dict), 'provenance')
for key in ['muse_binary_sha256', 'muse_runtime_sha256', 'muse_interpreter_sha256',
            'squad_binary_sha256']:
    require(is_hex(provenance.get(key), 64), key)
require(is_hex(provenance.get('squad_commit'), 40), 'squad_commit')
require(provenance.get('muse_interpreter') == '/usr/bin/bash', 'muse_interpreter')
match = re.fullmatch(r'Muse Code (\d+\.\d+\.\d+) \((\1-R\d+(?:\.\d+)?)\)',
                     str(provenance.get('muse_version')))
require(match, 'unrecognised Muse version')
release, build = match.groups()
require(receipt.get('binding') == ':'.join(provenance[k] for k in [
    'muse_version', 'muse_binary_sha256', 'muse_runtime_sha256', 'muse_interpreter_sha256']),
    'binding')
path = root / f'muse-{release}-reverification.json'
if path.exists():
    record = json.loads(path.read_text())
    require(record.get('schema_version') == 1 and record.get('platform') == 'linux'
            and isinstance(record.get('admitted'), bool), 'the existing record is not usable')
else:
    record = {
        'schema_version': 1,
        'qualified_on': None,
        'platform': 'linux',
        'admitted': True,
        'scope': f'Qualification of Muse Code {release} on Linux. macOS and changed pins require a new '
                 'reviewed admission record. All recorded digests are enforced at dispatch. Owner-accepted '
                 'known limitation (signed off by the owner 2026-12-15): Contributor effect unverified; flag '
                 'acceptance only. Squad cannot independently verify server-side behavior. Disposable-source '
                 'write-back tested; real-source atomic write-back relies on earlier-phase tests. Bundled '
                 'receipt is the qualifying candidate build, not final-head acceptance.',
    }
record['runtime_manifest'] = ['.muse-version', f'muse-bin-{build}']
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
(root / f'muse-{release}-receipt.json').write_bytes(data)
path.write_text(json.dumps(record, indent=2) + '\n')
