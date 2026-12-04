#!/usr/bin/env python3
"""Published or explicit local candidate acceptance; never builds the candidate.

Harness dependencies and source checkout operations are deliberately separate
from the factory environment passed to the installer and product.
"""
import argparse
import collections
import hashlib
import json
import os
from pathlib import Path
import platform
import pty
import re
import select
import shlex
import shutil
import signal
import struct
import sqlite3
import subprocess as sp
import sys
import tempfile
import time
import uuid
import fcntl
import termios

from archive_snapshot import ArchiveSnapshot

ROOT = Path(__file__).resolve().parents[2]
FACTORY = '/usr/bin:/bin:/usr/sbin:/sbin'
SUITES = {
    'cli': ('test/v1.0.0-e2e-inventory-cli', 'run-all.sh', 'FEATURES.md'),
    'tui': ('test/v1.0.0-e2e-tui', 'run-tui.sh', 'features-tui.md'),
    'mcp-data': ('test/v1.0.0-e2e-mcp-data', 'run-mcp-data.sh', 'features-mcp-data.md'),
}


def arguments(argv=None):
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('tag', help='exact published tag, e.g. v1.0.0')
    p.add_argument('--artifacts-dir', type=Path, help='local archives for explicit rehearsal or strict publication-candidate acceptance')
    p.add_argument('--rehearsal-source', help='UNPUBLISHED ONLY: qualified full source SHA, controller policy/scripts overlay; cannot authorize publication')
    p.add_argument('--publication-candidate', action='store_true', help='strict pre-publication acceptance of local artifacts against the actual tag; no source/suite/tool overrides')
    p.add_argument('--source-ref', help='rehearsal only: exact candidate source commit (no tag required)')
    p.add_argument('--suite-ref', action='append', default=[], metavar='OWNER=REF',
                   help='explicit independent test source; SHA recorded, never substitutes candidate source')
    p.add_argument('--method', choices=('installer', 'homebrew', 'archive'), default='installer')
    p.add_argument('--keep', action='store_true', help='retain isolated sandbox after uninstall')
    p.add_argument('--report', type=Path, help='new, empty evidence directory')
    p.add_argument('--live', action='store_true', help='explicit opt-in to one real free-model request')
    p.add_argument('--image', choices=('ubuntu:24.04', 'debian:stable-slim', 'fedora:latest'),
                   default='ubuntu:24.04', help='clean Linux container image')
    p.add_argument('--linux', action='store_true', help='run in disposable linux/amd64 Docker container')
    args = p.parse_args(argv)
    if not re.fullmatch(r'v\d+\.\d+\.\d+(?:-[A-Za-z0-9.-]+)?', args.tag):
        p.error('TAG must be a full v-prefixed release version')
    if args.live and args.linux:
        p.error('--live must run natively; keys are never forwarded to Docker')
    if args.keep and args.linux:
        p.error('--keep is native-only; disposable Docker containers cannot retain a sandbox')
    if args.rehearsal_source:
        if not args.publication_candidate or not args.artifacts_dir or args.source_ref or not re.fullmatch('[a-f0-9]{40}',args.rehearsal_source):
            p.error('--rehearsal-source requires publication-candidate, artifacts-dir and an exact qualified SHA; no source-ref')
        args.source_ref=args.rehearsal_source
    if args.publication_candidate:
        if not args.artifacts_dir or (args.source_ref and not args.rehearsal_source):
            p.error('--publication-candidate requires --artifacts-dir and forbids --source-ref')
    elif bool(args.artifacts_dir) != bool(args.source_ref):
        p.error('--artifacts-dir and --source-ref are required together')
    if args.source_ref and not re.fullmatch(r'[a-f0-9]{40}', args.source_ref):
        p.error('--source-ref must be the full candidate commit SHA')
    if args.artifacts_dir:
        args.artifacts_dir = args.artifacts_dir.resolve(strict=True)
        if args.method == 'homebrew':
            p.error('local rehearsal supports installer or archive; test a local tap separately')
    refs = {}
    for setting in args.suite_ref:
        owner, separator, ref = setting.partition('=')
        if not separator or owner not in SUITES or not ref or ref.startswith('-') or owner in refs:
            p.error('--suite-ref must be a unique OWNER=REF for cli, tui or mcp-data')
        refs[owner] = ref
    overrides = [k for k in ('SQUAD_VERIFY_FIXTURE', 'SQUAD_VERIFY_TOOLS_MANIFEST', 'SQUAD_VERIFY_MCP_TESTS', 'SQUAD_VERIFY_PTY_HARNESS') if os.environ.get(k)]
    if (not args.artifacts_dir or args.publication_candidate) and (refs or overrides):
        p.error('published tags forbid --suite-ref and externally supplied verifier tooling: ' + ', '.join(overrides))
    args.relaxations = (['--artifacts-dir', '--source-ref'] if args.artifacts_dir and not args.publication_candidate else []) + (['--suite-ref'] if refs else []) + overrides
    if args.rehearsal_source:
        args.relaxations += ['--rehearsal-source', 'controller-policy-scripts-overlay']
    args.suite_refs = refs
    return args


def digest(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for block in iter(lambda: f.read(1024 * 1024), b''):
            h.update(block)
    return h.hexdigest()


def exact_version(output, tag):
    # New releases append compiled provenance after the semantic version.
    # A prefix comparison would incorrectly accept v1.0.0-beta as v1.0.0.
    match = re.fullmatch(r'squad (\S+)(?: \(commit [^\n]+\))?', output)
    return bool(match and match.group(1) == tag[1:])


def check_candidate(raw, binary, sha256):
    manifest = raw.get('manifest', {})
    reported_path = raw.get('binary') or manifest.get('binary')
    reported_hash = raw.get('binarySha256') or manifest.get('binary_sha256')
    if not reported_path or Path(reported_path).resolve() != binary.resolve() or reported_hash != sha256:
        raise RuntimeError('Suite did not attest the installed candidate path and SHA-256; refusing substitute or missing evidence')


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise RuntimeError('duplicate JSON key: ' + key)
        result[key] = value
    return result


def runner_passes(shipping_rc, development_rc):
    return shipping_rc == 0 and development_rc in (None, 0)


def validate_policy(policy, ids):
    if len(ids) != len(set(ids)) or set(policy) != set(ids):
        raise RuntimeError('tagged policy/inventory row set differs or duplicates exist')
    for identifier, row in policy.items():
        if row.get('execution') not in ('shipping', 'development') or not row.get('owner'):
            raise RuntimeError('invalid owner execution policy: ' + identifier)
        if row['execution'] == 'development' and (not row.get('hooks') or not row.get('reason') or
                row.get('shipping_counterpart') not in policy or
                policy[row['shipping_counterpart']]['execution'] != 'shipping'):
            raise RuntimeError('development policy requires hooks, reason and shipping counterpart: ' + identifier)


def check_inventory_manifest(actual, expected, binary=None, version=None, target=None):
    if not expected or {k:v for k,v in actual.items() if k != 'artifact'} != expected:
        raise RuntimeError('packaged CLI inventory differs from tagged source/policy pin')
    if binary is None or not version or not target:
        raise RuntimeError('final artifact hash/version binding is required')
    if not version.endswith(f'; target {target})'):
        raise RuntimeError('embedded binary target differs from selected archive target')
    binding = dict(sha256=digest(binary), version=version, target=target)
    if actual.get('artifact') != binding:
        raise RuntimeError('packaged inventory artifact hash/version differs from observed binary')


def cli_features(raw, expected):
    # Validate the complete observation set before any ownership projection.
    features = raw.get('features', {})
    ids = [r['id'] for r in features] if isinstance(features, list) else list(features)
    if len(ids) != len(set(ids)):
        raise RuntimeError('duplicate result row ids before CLI filtering')
    items = features if isinstance(features, list) else [dict(r, id=k) for k,r in features.items()]
    if any(r['id'] in expected and r.get('area', 'cli') != 'cli' for r in items):
        raise RuntimeError('CLI policy row reported under another owner')
    # Only explicit inventory delegation is metadata rather than an observation.
    delegated = [r for r in items if r['id'] not in expected and r.get('status') == 'DELEGATED' and r.get('area') in ('tui','mcp-data')]
    return dict(raw, features=[r for r in items if r not in delegated], owner_delegations=delegated)


def apply_shipping_proofs(raw, proofs, required):
    original = raw.get('features', {})
    ids = [r['id'] for r in original] if isinstance(original, list) else list(original)
    normalize(raw, ids)  # duplicate check before conversion
    original = {r['id']:r for r in original} if isinstance(original,list) else dict(original)
    observed = proofs.get('features', {})
    if set(observed) != set(required):
        raise RuntimeError('shipping contract proof row set differs from required set')
    for identifier in required:
        prior = dict(original.get(identifier, {}))
        supplemental = dict(observed[identifier])
        status = str(prior.get('status', 'NOT_RUN')).upper().replace(' ', '_')
        child_status, problems = child_problems(raw, identifier, prior)
        if child_status and status in ('PASS', 'NOT_APPLICABLE'):
            proof = dict(prior, status=child_status, detail='\n'.join(problems))
        elif status in ('PASS', 'NOT_APPLICABLE'):
            proof = dict(supplemental)
            if proof.get('status') not in ('PASS', 'FAIL', 'GAP', 'NOT_RUN'):
                proof.update(status='NOT_RUN', detail='required shipping proof did not execute')
        else:
            proof = dict(prior, status=status)
        proof['legacy_inventory_projection'] = prior
        proof['shipping_contract_observation'] = supplemental
        proof['area'] = 'cli'
        original[identifier] = proof
    return dict(raw, features=original)


def child_problems(raw, identifier, row):
    """A claimed pass requires every linked execution to be present and passing."""
    children = []
    development = row.get('execution', {}).get('role') == 'development'
    tests = raw.get('development_tests' if development else 'tests', {})
    # TUI rows use "test" for their registry group and "journeys" for executions.
    if row.get('test') and ('journeys' not in row or tests):
        children.append(('test ' + row['test'], tests.get(row['test'])))
    journeys = raw.get('development_journeys' if development else 'shipping_journeys', raw.get('journeys', []))
    named = set(row.get('journeys', []))
    seen = set()
    for journey in journeys:
        name = journey.get('journey', '?')
        if name in named or identifier in journey.get('feature_ids', []):
            children.append(('journey ' + name, journey))
            seen.add(name)
    for name in sorted(named - seen):
        children.append(('journey ' + name, None))
    if 'journeys' in row and not children:
        return 'NOT_RUN', ['no linked journey executed']
    result = None
    problems = []
    for label, child in children:
        if child is None:
            problems.append(label + ': linked execution missing')
            result = result or 'NOT_RUN'
            continue
        status = str(child.get('status', '')).upper().replace(' ', '_')
        if child.get('error') or status in ('ERROR', 'ERRORED', 'FAIL', 'FAILED', 'XFAIL', 'XPASS'):
            result = 'FAIL'
        elif status != 'PASS':
            result = result or 'NOT_RUN'
        else:
            continue
        problems.append(label + ': ' + str(child.get('error') or child.get('reason') or status or 'missing status'))
    return result, list(dict.fromkeys(problems))


def normalize(raw, inventory, exemptions=None, platform_name=None):
    """Keep all source rows, including rows omitted by prerequisite failures."""
    features = raw.get('features', {})
    if isinstance(features, list):
        if len(features) != len({r['id'] for r in features}):
            raise RuntimeError('duplicate result row ids')
        features = {r['id']: r for r in features}
    if len(inventory) != len(set(inventory)):
        raise RuntimeError('duplicate inventory row ids')
    rows = {}
    for identifier in sorted(set(inventory) | set(features)):
        row = dict(features.get(identifier, {}))
        observations = []
        test = raw.get('tests', {}).get(row.get('test'), {})
        if test.get('error') or test.get('reason'):
            observations.append(test.get('error') or test['reason'])
        for journey in raw.get('journeys', []):
            if identifier in journey.get('feature_ids', []) and journey.get('error'):
                observations.append(journey['journey'] + ': ' + journey['error'])
        if observations:
            row['detail'] = '\n'.join(dict.fromkeys(observations))
        status = row.get('status', 'NOT_RUN').upper().replace(' ', '_')
        child_status, problems = child_problems(raw, identifier, row)
        if child_status:
            row['detail'] = '\n'.join(dict.fromkeys([*observations, *problems]))
            if status in ('PASS', 'NOT_APPLICABLE'):
                status = child_status
        # Delegation is only meaningful in the CLI inventory, whose owner rows
        # are selected before this function. An unexpected delegation is a gap.
        if status == 'DELEGATED':
            status = 'NOT_RUN'
        if status == 'NOT_APPLICABLE':
            reason = (exemptions or {}).get(identifier, {}).get(platform_name)
            if not reason or row.get('reason') != reason:
                status = 'NOT_RUN'
                row['detail'] = 'No matching tagged platform exemption and reason'
        if identifier not in inventory:
            status = 'FAIL'
            row['detail'] = 'Unexpected row outside tagged inventory'
        row['status'] = status
        rows[identifier] = row
    product_counts = dict(collections.Counter(r['status'] for r in rows.values()))
    for identifier, observation in raw.get('additional_observations', {}).items():
        row = dict(observation)
        row['status'] = row.get('status', 'NOT_RUN').upper().replace(' ', '_')
        key = 'development::' + identifier
        suffix = 2
        while key in rows:
            key = f'development::{identifier}::{suffix}'
            suffix += 1
        rows[key] = row
    counts = dict(collections.Counter(r['status'] for r in rows.values()))
    failures = [k for k, r in rows.items() if r['status'] not in ('PASS', 'NOT_APPLICABLE')]
    missing_support = []
    for identifier, row in rows.items():
        if row['status'] == 'NEEDS_DEV_BUILD':
            explanation = str(row.get('detail') or row.get('reason') or row.get('error') or '').lower()
            # Only an explicit absence of a candidate review hook describes
            # an unsupported shipped capability. Missing test tools fail closed.
            if 'review-state' not in explanation or not any(word in explanation for word in ('absent', 'unavailable', 'missing')):
                missing_support.append(identifier)
    skipped = sum(n for s, n in counts.items() if s in ('NOT_RUN', 'SKIP', 'SKIPPED', 'DELEGATED'))
    status = 'FAIL' if failures or missing_support or not product_counts.get('PASS') else 'needs dev build' if counts.get('NEEDS_DEV_BUILD') else 'PASS'
    return dict(status=status, counts=counts, product_counts=product_counts, expected_row_count=len(inventory),
                owner_delegations=raw.get('owner_delegations', []),
                additional_observation_counts=dict(collections.Counter(r.get('status', 'NOT_RUN') for r in raw.get('additional_observations', {}).values())), skipped=skipped, failing_row_ids=failures,
                missing_test_support_row_ids=missing_support,
                needs_dev_build_row_ids=[k for k, r in rows.items() if r['status'] == 'NEEDS_DEV_BUILD'], rows=rows)


def embedded_commit(output):
    # Exactly one identity in the first provenance field, not a later substring.
    match = re.fullmatch(r'squad ([^\s()]+) \(commit ([a-f0-9]{40}); built ([A-Za-z0-9 .:+_-]+)(?:; target ([A-Za-z0-9_.-]+))?\)', output.strip())
    if not match or output.count('commit ') != 1:
        raise RuntimeError('binary source/version differs from candidate: malformed provenance')
    return match[2]


def development_identity(output, commit, tag):
    if embedded_commit(output) != commit or not exact_version(output.strip(), tag):
        raise RuntimeError('development binary source/version differs from candidate')


def binary_rows(rows, role, path, sha, commit):
    for row in rows.values():
        row['execution'] = dict(role=role, binary=str(path), sha256=sha, source_commit=commit)


def merge_development(shipping, observed, selected, binary, sha256, commit, policy=None):
    if policy is None or any(policy.get(k, {}).get("execution") != "development" for k in selected):
        raise RuntimeError("development rows lack owner-approved tagged policy")
    source = shipping.get('features', {})
    source = {r['id']: r for r in source} if isinstance(source, list) else source
    normalized = normalize(shipping, source, {k:r.get('not_applicable', {}) for k,r in policy.items()}, platform.system() + '/' + platform.machine())['rows']
    # Additional observations have their own namespace and must not become
    # product inventory rows when another merge normalizes this result.
    features = {identifier: normalized[identifier] for identifier in source}
    observed_ids = observed.get('features', {})
    observed_ids = [r['id'] for r in observed_ids] if isinstance(observed_ids, list) else observed_ids
    if set(observed_ids) - set(policy):
        raise RuntimeError('unexpected development observations outside tagged policy')
    proofs = normalize(observed, observed_ids)['rows']
    extra = {k:dict(v) for k,v in proofs.items() if k not in selected}
    binary_rows(extra, 'development', binary, sha256, commit)
    for identifier in selected:
        proof = dict(proofs.get(identifier, dict(status='NOT_RUN')))
        if proof.get('status') == 'FAIL' and not proof.get('detail'):
            journeys = {j['journey']: j for j in observed.get('journeys', [])}
            failed = [n + ': failed without a message' for n in proof.get('journeys', []) if journeys.get(n, {}).get('status') == 'FAIL']
            if failed:
                proof['detail'] = '; '.join(failed)
        if proof.get('status') in ('NEEDS_DEV_BUILD', 'NOT_APPLICABLE') or '24 minute suite launch budget exhausted' in str(proof.get('detail', '')) or ('examples/mock_openrouter' in str(proof.get('detail', '')) and 'No such file' in str(proof.get('detail', ''))):
            proof['observed_status'] = proof.get('status')
            proof.update(status='NOT_RUN', reason='required development observation did not execute')
        binary_rows({identifier: proof}, 'development', binary, sha256, commit)
        development_observation = dict(proof)
        proof['shipping_observation'] = features[identifier]
        counterpart = policy[identifier].get('shipping_counterpart')
        proof['shipping_counterpart'] = features.get(counterpart, {'status':'NOT_RUN'})
        if features[identifier]['status'] not in ('PASS', 'NEEDS_DEV_BUILD'):
            extra[identifier] = development_observation
            proof = dict(features[identifier], reason='shipping nonpassing observation is terminal',
                         shipping_observation=features[identifier], development_observation=development_observation,
                         shipping_counterpart=proof['shipping_counterpart'])
        elif proof['shipping_counterpart']['status'] != 'PASS':
            proof.update(status='NOT_RUN', reason='passing shipping counterpart required')
        features[identifier] = proof
    additional = dict(shipping.get('additional_observations', {}))
    for identifier, observation in extra.items():
        key = identifier
        suffix = 2
        while key in additional:
            key = f'{identifier}::{suffix}'
            suffix += 1
        additional[key] = observation
    return dict(shipping, features=features, additional_observations=additional, journeys=[],
                development_tests=observed.get('tests', {}),
                shipping_journeys=shipping.get('journeys', []),
                development_journeys=observed.get('journeys', []))


def inventory(path, name):
    ids = []
    for line in path.read_text().splitlines():
        if not line.startswith('|'):
            continue
        cells = [c.strip().strip('`') for c in line.split('|')[1:-1]]
        if name == 'cli':
            if len(cells) >= 4 and cells[3] == 'cli':
                ids.append(cells[0])
            continue
        if cells and re.match(r'^(tui-|mcp-|data-)', cells[0]):
            ids.append(cells[0])
    return ids


def write_report(report, summary):
    summary.setdefault('relaxations', [])
    (report / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    lines = ['# ' + ('Local candidate verification' if summary.get('rehearsal') else 'Pre-publication candidate acceptance' if summary.get('publication_candidate') else 'Published Squad verification'), '',
             '**Overall: ' + summary['verdict'] + '**', '',
             f"Tag: `{summary['tag']}`; method: `{summary['method']}`; platform: `{summary['platform']}`.",
             '', '## Checks', '', '| Check | Status | Detail |', '| --- | --- | --- |']
    if summary.get('relaxations'):
        lines += ['', '**WARNING: REHEARSAL OVERRIDES ACTIVE: ' + ', '.join(summary['relaxations']) + '; NOT PUBLISHED RELEASE PROOF**', '']
    for name, row in summary['checks'].items():
        detail = row.get('detail', '').replace('|', '\\|').replace('\n', ' ')
        lines.append(f"| {name} | {row['status']} | {detail} |")
    lines += ['', '## Suites', '', '| Suite | Status | Counts | Skipped |', '| --- | --- | --- | --- |']
    for name, row in summary['suites'].items():
        lines.append(f"| {name} | {row['status']} | {json.dumps(row['counts'], sort_keys=True)} | {row['skipped']} |")
    lines += ['', 'Tooling, checkout SHAs, exact failing row IDs and reasons are in `summary.json`.',
              'Install output: `install.log`; smoke output: `smoke-*.log`; suite output: `suite-*.log`.',
              'Raw suite JSON is retained alongside the normalized report. No known failure is waived.',
              '', '## Limitations', '']
    lines += ['- ' + x for x in summary['limitations']]
    for name, row in summary['suites'].items():
        lines += ['', '## ' + name + ' nonpassing rows', '']
        for identifier, item in row['rows'].items():
            if item['status'] != 'PASS':
                reason = item.get('error') or item.get('detail') or item.get('reason') or item.get('gap_reason') or row.get('detail', '')
                reason = str(reason).replace('\n', ' ')[:1200]
                lines.append(f"- `{identifier}`: **{item['status']}** — {reason}")
    (report / 'REPORT.md').write_text('\n'.join(lines) + '\n')


class Verification:
    def __init__(self, args, report):
        self.args, self.report = args, report
        # Homebrew's build sandbox deliberately permits the OS temporary tree.
        # Its own prefix must live outside that tree to prove it is read-only.
        sandboxes = ROOT / '.release-sandboxes'
        sandboxes.mkdir(exist_ok=True)
        self.work = Path(tempfile.mkdtemp(prefix='squad-release-', dir=sandboxes)).resolve()
        self.home = self.work / 'home'
        self.cwd = self.work / 'working'
        self.home.mkdir()
        self.cwd.mkdir()
        (self.work / 'tmp').mkdir()
        self.env = dict(HOME=str(self.home), PATH=FACTORY, TMPDIR=str(self.work / 'tmp'),
                        TERM='xterm-256color', SHELL='/bin/bash', LANG='C',
                        XDG_CONFIG_HOME=str(self.home / '.config'),
                        XDG_DATA_HOME=str(self.home / '.local/share'),
                        XDG_CACHE_HOME=str(self.home / '.cache'),
                        SQUAD_CATALOG='off', SQUAD_PING='off',
                        HTTP_PROXY='http://127.0.0.1:9', HTTPS_PROXY='http://127.0.0.1:9',
                        ALL_PROXY='http://127.0.0.1:9', NO_PROXY='127.0.0.1,localhost')
        self.netenv = {k: v for k, v in self.env.items() if 'PROXY' not in k}
        self.trees = []
        self.bin = self.home / '.local/bin/squad'
        self.brew = None
        self.artifact_server = None
        self.offline_smoke_files = set()
        self.data = dict(schema_version=1, tag=args.tag, method=args.method,
                         platform=platform.platform(), factory_path=FACTORY,
                         checks={}, suites={}, limitations=[], sandbox=str(self.work),
                         execution_uid=os.getuid(),
                         os_release=Path('/etc/os-release').read_text() if Path('/etc/os-release').is_file() else None,
                         controller_sha=sp.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip())
        self.data['tool_versions'] = dict(python=sys.version, bash=sp.check_output(
            ['/bin/bash', '--version'], env=self.env, text=True).splitlines()[0])
        self.data['workflow_run'] = dict(id=os.environ.get('GITHUB_RUN_ID'), attempt=os.environ.get('GITHUB_RUN_ATTEMPT'))
        self.data['controller_sha256'] = digest(Path(__file__))
        for name in SUITES:
            self.data['suites'][name] = dict(normalize({}, ['harness-' + name + '-inventory']),
                                           detail='Source inventory unavailable; suite not executed')

    def check(self, name, status, detail):
        self.data['checks'][name] = dict(status=status, detail=str(detail))
        print(f'{name}: {status}: {detail}', flush=True)

    def run(self, cmd, log, env=None, cwd=None, timeout=180, append=False, umask=-1):
        with open(self.report / log, 'a' if append else 'w') as f:
            f.write('$ ' + ' '.join(map(str, cmd)) + '\n')
            f.flush()
            proc = sp.Popen(list(map(str, cmd)), stdout=f, stderr=sp.STDOUT,
                            cwd=cwd or self.cwd, env=env or self.env, start_new_session=True, umask=umask)
            try:
                return proc.wait(timeout=timeout)
            except BaseException:
                os.killpg(proc.pid, signal.SIGTERM)
                try:
                    proc.wait(timeout=10)
                except sp.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)
                    proc.wait()
                raise

    def fetch(self, url, dest):
        rc = self.run(['/usr/bin/curl', '-qfsSL', '--retry', '2', '--connect-timeout', '20',
                       '--max-time', '120', '-o', dest, url], 'install.log', self.netenv, append=True)
        if rc:
            raise RuntimeError(f'download failed ({rc}): {url}')

    def prepare_sources(self):
        source_ref = self.args.source_ref or self.args.tag
        refs = [source_ref, *self.args.suite_refs.values()]
        rehearsal = self.args.tag in ('v0.9.0-beta.1', 'v0.8.0')
        if rehearsal:
            refs += [v[0] for v in SUITES.values()]
        # Git uses the caller's normal authentication, but no configuration or
        # credentials are ever passed to the installed product.
        if (not self.args.artifacts_dir or self.args.publication_candidate) and self.run(['git', '-C', ROOT, 'fetch', 'origin', *refs], 'sources.log',
                    env={'PATH': os.environ['PATH'], 'HOME': os.environ['HOME']}, timeout=180):
            raise RuntimeError('could not fetch suite sources')
        self.data['release_tag_commit'] = sp.check_output(
            ['git', '-C', ROOT, 'rev-parse', source_ref + '^{commit}'], text=True).strip()
        policy_ref = sp.check_output(['git','-C',ROOT,'rev-parse','HEAD'],text=True).strip() if self.args.rehearsal_source else source_ref
        self.policies = json.loads(sp.check_output(['git', '-C', ROOT, 'show', policy_ref + ':scripts/release/row-policy.json'], text=True), object_pairs_hook=unique_object)
        self.data['row_policy_commit'] = policy_ref if self.args.rehearsal_source else self.data['release_tag_commit']
        self.data['execution_approval_gaps'] = {name:{key:row['approval_gap'] for key,row in rows.items() if 'approval_gap' in row} for name,rows in self.policies.items()}
        self.data['release_source_evidence'] = ('Local candidate source commit; unpublished rehearsal' if self.args.artifacts_dir and (not self.args.publication_candidate or self.args.rehearsal_source) else 'Tag commit and mandatory embedded shipping commit must match')
        self.data['rehearsal'] = bool(self.args.artifacts_dir and (not self.args.publication_candidate or self.args.rehearsal_source))
        self.data['publication_candidate'] = self.args.publication_candidate
        self.data['relaxations'] = self.args.relaxations
        if self.args.relaxations:
            print('WARNING: REHEARSAL OVERRIDES ACTIVE: ' + ', '.join(self.args.relaxations), flush=True)
        for name, (branch, _, _) in SUITES.items():
            ref = self.args.suite_refs.get(name, source_ref)
            tree = self.work / ('source-' + name)
            if self.run(['git', '-C', ROOT, 'worktree', 'add', '--detach', tree, ref],
                        'sources.log', env=self.netenv, append=True, umask=0o022):
                raise RuntimeError('could not prepare ' + ref)
            self.trees.append(tree)
            sha = sp.check_output(['git', '-C', tree, 'rev-parse', 'HEAD'], text=True).strip()
            if sha != self.data['release_tag_commit']:
                raise RuntimeError('suite source must equal candidate/tag commit; --suite-ref cannot relax this')
            table = tree / 'docs/e2e' / SUITES[name][2]
            if name == 'cli':
                table = self.work / 'inventory-cli' / 'FEATURES.md'
                if self.run([sys.executable, self.release_script(tree,'prepare_inventory.py'), '--root', tree, '--output', table, *(['--policy-root', ROOT] if self.args.rehearsal_source else [])],
                            'inventory-cli.log', self.netenv, cwd=tree):
                    raise RuntimeError('CLI inventory generation/policy validation failed; see inventory-cli.log')
                self.data['cli_inventory_manifest'] = json.loads(table.with_name('cli-inventory.json').read_text(), object_pairs_hook=unique_object)
            ids = inventory(table, name) if table.exists() else []
            if not ids:
                raise RuntimeError(f'{name} inventory absent from {ref}; integrate the owner suite or supply --suite-ref {name}=REVIEWED_SHA')
            policy = self.policies[name]
            try:
                validate_policy(policy, ids)
            except RuntimeError as error:
                if not self.args.rehearsal_source or set(ids)!=set(policy):raise
                duplicates=[key for key,count in collections.Counter(ids).items() if count>1]
                self.check('inventory-'+name,'FAIL',str(error)+'; duplicate IDs: '+', '.join(duplicates))
                self.data.setdefault('inventory_failures',{})[name]=dict(duplicate_ids=duplicates,occurrences=ids)
                ids=list(policy)  # Independent pre-run policy denominator; the failure above remains terminal.
            self.data['suites'][name] = dict(normalize({}, ids), source_ref=ref, source_sha=sha,
                                           detail='Suite not yet run')
        self.check('sources', 'PASS', 'separate detached worktrees; source SHAs in summary.json')

    def release_script(self, tree, name):
        return (ROOT if self.args.rehearsal_source else tree) / 'scripts/release' / name

    def prepare_tools(self):
        tree = self.work / 'source-development'
        commit = self.data['release_tag_commit']
        if self.run(['git', '-C', ROOT, 'worktree', 'add', '--detach', tree, commit],
                    'development-build.log', self.netenv, umask=0o022):
            raise RuntimeError('cannot prepare exact development source')
        self.trees.append(tree)
        target = Path(os.environ.get('CARGO_TARGET_DIR', str(self.work / 'build'))).resolve()
        buildenv = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_JOBS='3')
        if self.run([sys.executable, tree / 'scripts/e2e/prepare-mcp-data.py'],
                    'helper-build.log', buildenv, cwd=tree, timeout=1800):
            raise RuntimeError('helper build failed')
        if self.run(['cargo', 'test', '-p', 'squad-cli', '--test', 'pty', '--no-run', '--message-format=json'],
                    'pty-build.jsonl', buildenv, cwd=tree, timeout=1800):
            raise RuntimeError('PTY helper build failed')
        records = [json.loads(line) for line in (self.report / 'pty-build.jsonl').read_text().splitlines() if line.startswith('{')]
        kits = [r['executable'] for r in records if r.get('reason') == 'compiler-artifact' and r.get('target', {}).get('name') == 'pty' and r.get('executable')]
        if len(kits) != 1:
            raise RuntimeError('compiler did not select exactly one PTY helper')
        self.prepared_tools = dict(FIXTURE=str(target / 'debug/examples/mock_openrouter'),
                                   TOOLS_MANIFEST=str(target / 'debug/squad-e2e-tools.json'),
                                   MCP_TESTS=str(target / 'debug/squad-mcp-companion'), PTY_HARNESS=kits[0])
        self.development_tree, self.buildenv, self.target = tree, buildenv, target

    def development(self):
        if hasattr(self, 'devbin'):
            return self.devbin
        if self.run(['git', 'diff', '--exit-code', 'HEAD', '--'], 'development-source.log', self.netenv, cwd=self.development_tree):
            raise RuntimeError('development sources differ from candidate commit')
        if self.run(['cargo', 'build', '--locked', '-p', 'squad-cli', '--features', 'review-state,e2e-hooks', '--message-format=json'],
                    'development-build.jsonl', self.buildenv, cwd=self.development_tree, timeout=1800):
            raise RuntimeError('development build failed')
        if self.run(['git', 'diff', '--exit-code', 'HEAD', '--'], 'development-source.log', self.netenv, cwd=self.development_tree, append=True):
            raise RuntimeError('development sources changed while building')
        records = [json.loads(line) for line in (self.report / 'development-build.jsonl').read_text().splitlines() if line.startswith('{')]
        paths = [r['executable'] for r in records if r.get('reason') == 'compiler-artifact' and r.get('target', {}).get('name') == 'squad' and r.get('executable')]
        if len(paths) != 1:
            raise RuntimeError('compiler did not select one development binary')
        self.devbin = self.work / 'development-squad'
        shutil.copy2(paths[0], self.devbin)
        version = sp.check_output([str(self.devbin), '--version'], env=self.env, cwd=self.cwd, stderr=sp.STDOUT, text=True).strip()
        development_identity(version, self.data['release_tag_commit'], self.args.tag)
        examples = self.devbin.parent / 'examples'
        examples.mkdir(exist_ok=True)
        shutil.copy2(self.work / 'fixture/mock_openrouter', examples / 'mock_openrouter')
        if digest(examples / 'mock_openrouter') != self.data['fixture_sha256']:
            raise RuntimeError('development companion fixture differs from pinned tooling')
        self.devhash = digest(self.devbin)
        self.data['development_binary'] = dict(binary=str(self.devbin), sha256=self.devhash,
            source_commit=self.data['release_tag_commit'], version=version, features=['review-state', 'e2e-hooks'])
        return self.devbin

    def development_rows(self, name, raw, env, tree):
        features = raw.get('features', {})
        features = {r['id']: r for r in features} if isinstance(features, list) else features
        policy = self.policies[name]
        selected = [k for k, r in policy.items() if r['execution'] == 'development']
        normalize(raw, list(policy))  # reject duplicate observations before conversion
        binary_rows(features, 'shipping', self.bin, self.data['binary_sha256'], self.data['release_tag_commit'])
        if any(r.get('status') == 'NEEDS_DEV_BUILD' and k not in selected for k, r in features.items()):
            raise RuntimeError('runtime development request outside tagged owner policy')
        if not selected:
            return raw, None
        binary = self.development()
        if digest(binary) != self.devhash:
            raise RuntimeError('development binary changed before suite')
        development_identity(sp.check_output([str(binary), '--version'], env=self.env, text=True), self.data['release_tag_commit'], self.args.tag)
        destination = self.report / (name + '-development.json')
        devenv = dict(env, SQUAD_BIN=str(binary), SQUAD_E2E_EXPECT_BINARY_SHA256=self.devhash,
                      SQUAD_E2E_RESULTS=str(destination), SQUAD_E2E_RESULT=str(destination))
        if name == 'tui':
            out = self.report / 'tui-development'
            command = ['/bin/bash', tree / 'scripts/e2e/run-tui.sh', '--output', out, '--workers', '6', '--source-commit', self.data['release_tag_commit']]
            destination = out / 'results.json'
        elif name == 'mcp-data':
            devenv['SQUAD_E2E_FILTER'] = '^(?:' + '|'.join(map(re.escape, selected)) + ')$'
            command = ['/bin/bash', tree / 'scripts/e2e/run-mcp-data.sh']
        else:
            raise RuntimeError('no development execution adapter for ' + name)
        rc = self.run(command, 'suite-' + name + '-development.log', devenv, cwd=tree, timeout=2100)
        observed = json.loads(destination.read_text(), object_pairs_hook=unique_object) if destination.is_file() else {}
        check_candidate(observed, binary, self.devhash)
        if digest(binary) != self.devhash:
            raise RuntimeError('development binary changed during suite')
        development_identity(sp.check_output([str(binary), '--version'], env=self.env, text=True), self.data['release_tag_commit'], self.args.tag)
        return merge_development(raw, observed, selected, binary, self.devhash, self.data['release_tag_commit'], policy), rc

    def install(self):
        osname, arch = platform.system(), platform.machine()
        if osname == 'Darwin' and arch in ('arm64', 'aarch64'):
            target = 'aarch64-apple-darwin'
        elif osname == 'Linux' and arch == 'x86_64':
            target = 'x86_64-unknown-linux-gnu'
        else:
            raise RuntimeError(f'unsupported release platform: {osname}/{arch}')
        self.data['release_target'] = target
        archive = 'squad-cli-' + target + '.tar.xz'
        base = 'https://github.com/shoemoney/squad/releases/download/' + self.args.tag
        local_archive = self.work / archive
        if self.args.artifacts_dir:
            source_archive = self.args.artifacts_dir / archive
            self.data['artifact_directory'] = str(self.args.artifacts_dir)
        else:
            for filename in (archive, archive + '.sha256'):
                self.fetch(base + '/' + filename, self.work / filename)
            source_archive = local_archive
        self.archive_snapshot = snapshot = ArchiveSnapshot(source_archive)
        if source_archive != local_archive:
            local_archive.write_bytes(snapshot.body)
        self.data['archive_name'] = archive
        self.data['archive_sha256'] = snapshot.sha256
        self.check('checksum', 'PASS', snapshot.sha256)
        # System tar uses libarchive on macOS, so archive installation does not
        # require Homebrew xz. The public installer is tested without a shim.
        if self.run(['/usr/bin/tar', '-xJf', self.work / archive, '-C', self.work], 'install.log', append=True):
            raise RuntimeError('archive extraction failed')
        reference = self.work / ('squad-cli-' + target) / 'squad'
        packaged_inventory = reference.parent / 'cli-inventory.json'
        manifest = json.loads(packaged_inventory.read_text(), object_pairs_hook=unique_object)
        reference_version = sp.check_output([str(reference), '--version'], env=self.env, cwd=self.cwd, text=True, stderr=sp.STDOUT).strip()
        check_inventory_manifest(manifest, self.data.get('cli_inventory_manifest'), reference, reference_version, target)
        self.check('packaged-cli-inventory', 'PASS', digest(packaged_inventory))
        self.data['binary_sha256'] = digest(reference)
        method = self.args.method
        if method == 'installer':
            self.artifact_server, self.netenv['SQUAD_BASE_URL'] = snapshot.serve()
            self.netenv['SQUAD_EXPECTED_ARCHIVE_SHA256'] = snapshot.sha256
            install_receipt = self.work / 'installer-archive.sha256'
            installer = sp.check_output(['git', '-C', ROOT, 'show', self.data['release_tag_commit'] + ':install.sh'])
            if self.args.artifacts_dir:
                (self.work / 'install.sh').write_bytes(installer)
            else:
                self.fetch('https://raw.githubusercontent.com/shoemoney/squad/' + self.args.tag + '/install.sh', self.work / 'install.sh')
                if (self.work / 'install.sh').read_bytes() != installer:
                    raise RuntimeError('downloaded installer differs from the selected source commit')
            self.data['installer_sha256'] = digest(self.work / 'install.sh')
            rc = self.run(['/bin/bash', self.work / 'install.sh', '--version', self.args.tag],
                          'install.log', dict(self.netenv, SQUAD_INSTALL_RECEIPT=str(install_receipt)), append=True)
        elif method == 'archive':
            self.bin.parent.mkdir(parents=True)
            shutil.copy2(reference, self.bin)
            rc = 0
        else:
            # A disposable Homebrew prefix avoids touching the shared host's
            # Cellar, taps, caches, locks, or an existing Squad installation.
            prefix = self.work / 'brew'
            rc = self.run(['git', 'clone', '--depth=1', 'https://github.com/Homebrew/brew', prefix],
                          'install.log', self.netenv, timeout=300, append=True)
            if rc:
                raise RuntimeError('isolated Homebrew bootstrap failed')
            self.brew = prefix / 'bin/brew'
            self.brewenv = dict(self.netenv, HOMEBREW_NO_AUTO_UPDATE='1', HOMEBREW_NO_ANALYTICS='1',
                                HOMEBREW_CACHE=str(self.work / 'brew-cache'), HOMEBREW_LOGS=str(self.work / 'brew-logs'),
                                HOMEBREW_TEMP=str(self.work / 'brew-tmp'))
            self.data['homebrew_commit'] = sp.check_output(['git', '-C', str(prefix), 'rev-parse', 'HEAD'], text=True).strip()
            rc = self.run([self.brew, 'install', 'shoemoney/tap/squad'], 'install.log',
                          self.brewenv, timeout=600, append=True)
            self.bin = prefix / 'bin/squad'
        if rc or not self.bin.is_file():
            raise RuntimeError(f'{method} install failed (exit {rc}); see install.log')
        if method == 'homebrew':
            self.brew_archive = Path(sp.check_output(
                [str(self.brew), '--cache', 'shoemoney/tap/squad'],
                env=self.brewenv, cwd=self.cwd, text=True).strip())
            if not self.brew_archive.is_relative_to(Path(self.brewenv['HOMEBREW_CACHE'])) or digest(self.brew_archive) != snapshot.sha256:
                raise RuntimeError('Homebrew cached archive differs from independently verified archive')
            self.data['homebrew_cache_sha256'] = digest(self.brew_archive)
        elif method == 'installer':
            self.data['installer_archive_sha256'] = snapshot.confirm_install(install_receipt)
            self.check('installer-archive-use', 'PASS', self.data['installer_archive_sha256'])
        else:
            self.data['copied_archive_sha256'] = snapshot.recheck()
        if digest(self.bin) != digest(reference):
            raise RuntimeError('installed binary differs from independently verified archive')
        self.check('install', 'PASS', 'installed executable matches the reference executable')
        version = sp.check_output([str(self.bin), '--version'], env=self.env, cwd=self.cwd, text=True, stderr=sp.STDOUT).strip()
        development_identity(version, self.data['release_tag_commit'], self.args.tag)
        embedded = re.search(r'commit ([a-f0-9]{40});', version)
        if self.args.artifacts_dir and not embedded:
            raise RuntimeError('local candidate lacks embedded source commit')
        if embedded and embedded[1] != self.data['release_tag_commit']:
            raise RuntimeError('candidate embedded commit differs from selected source')
        self.data['shipping_source_commit'] = embedded[1]
        self.data['installed_version'] = version
        if not exact_version(version, self.args.tag):
            raise RuntimeError('version mismatch: ' + version)
        self.check('version', 'PASS', version)

    def terminal_smoke(self):
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        def controlling_terminal():
            os.setsid()
            fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
        initial_terminal = sp.check_output(['/bin/stty', '-g'], stdin=slave, env=self.env, text=True).strip()
        terminal_receipt = self.work / 'terminal-after.txt'
        # Keep the controlling session alive until stty records the restored state.
        # macOS invalidates the slave ioctl after its session leader exits.
        proc = sp.Popen(['/bin/bash', '-c',
                         '"$1"; result=$?; /bin/stty -g > "$2"; exit "$result"',
                         'verify-pty', str(self.bin), str(terminal_receipt)],
                        stdin=slave, stdout=slave, stderr=slave,
                        env=self.env, cwd=self.cwd, preexec_fn=controlling_terminal)
        output = bytearray()
        screen = False
        sent = False
        confirmed = False
        start = time.monotonic()
        try:
            while time.monotonic() - start < 20:
                if select.select([master], [], [], .1)[0]:
                    try:
                        block = os.read(master, 65536)
                    except OSError:
                        break
                    output.extend(block)
                    text = output.decode(errors='replace')
                    visible = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', text)
                    screen = '\x1b[' in text and bool(re.search(r'Squad|squad|Welcome|setup|API key', visible))
                if screen and not sent and time.monotonic() - start > 2:
                    os.write(master, b'\x1b')
                    sent = True
                if sent and not confirmed and time.monotonic() - start > 3:
                    os.write(master, b'q')
                    confirmed = True
                if proc.poll() is not None:
                    break
            if proc.poll() is None:
                raise RuntimeError('PTY did not quit within 20 seconds after Esc, q')
            # Cancelling an unsaved setup is the CLI's documented 130 exit.
            # Accept it only after using its visible quit menu, never a signal.
            menu_quit = confirmed and b'Quit setup' in output and proc.returncode == 130
            if not screen or not sent or (proc.returncode != 0 and not menu_quit):
                raise RuntimeError(f'PTY first screen/clean quit failed: screen={screen}, exit={proc.returncode}')
            restored = terminal_receipt.read_text().strip()
            if restored != initial_terminal:
                raise RuntimeError('PTY terminal attributes were not restored after quit')
            self.check('terminal-restoration', 'PASS', 'termios attributes equal before launch and after quit')
            self.check('first-screen', 'PASS', f'80x24 controlling PTY rendered Squad; Esc, q exited {proc.returncode} (130 means setup cancelled)')
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait()
            os.close(slave)
            os.close(master)
            (self.report / 'smoke-pty.log').write_bytes(output)

    def smoke(self):
        for label, args in [('help', ['--help']), ('doctor', ['doctor'])]:
            rc = self.run([self.bin, *args], 'smoke-' + label + '.log')
            text = (self.report / ('smoke-' + label + '.log')).read_text()
            # Doctor may return nonzero to describe a missing key. It must
            # explicitly diagnose it, rather than accepting any failure.
            expected = label == 'doctor' and re.search(r'(?i)(missing|not set|not found|no key|not configured)', text) and 'key' in text.lower()
            ok = (rc == 0 and len(text) > 60) or (expected and rc in (1, 2))
            self.check(label, 'PASS' if ok else 'FAIL', f'exit {rc}; ' + ('missing-key diagnostic expected' if expected else 'see smoke log'))
        try:
            self.terminal_smoke()
        except Exception as e:
            self.check('first-screen', 'FAIL', e)
        self.data['limitations'].append('No built-in offline-fixture command is documented by the published CLI. Full offline runs require the development-only mock_openrouter companion; suite evidence is separate from no-key smoke evidence.')

    def migration_fixture(self, env):
        """Provision the owner's immutable legacy release fixture without gh/auth."""
        fetcher = self.work / 'source-mcp-data/scripts/e2e/fetch-v080.py'
        if not fetcher.is_file():
            return
        try:
            cache = self.work / 'migration-fixture'
            cache.mkdir()
            name = 'squad-cli-' + self.data['release_target']
            archive = name + '.tar.xz'
            base = 'https://github.com/shoemoney/squad/releases/download/v0.8.0/'
            for filename in (archive, archive + '.sha256'):
                self.fetch(base + filename, cache / filename)
            # A populated cache avoids the owner's optional gh download path.
            # Its hardcoded reviewed checksum, version and safe extraction are
            # authoritative; the legacy executable is never the candidate.
            rc = self.run([sys.executable, fetcher, cache], 'migration-fixture.log')
            if rc:
                raise RuntimeError('legacy release fixture verification failed; see migration-fixture.log')
            binary = cache / name / 'squad'
            receipt = json.loads((binary.parent / 'verified-release.json').read_text())
            if receipt['version'] != 'v0.8.0' or receipt['binary_sha256'] != digest(binary):
                raise RuntimeError('legacy release fixture receipt mismatch')
            self.data['migration_fixture'] = dict(receipt, binary=str(binary))
            (self.report / 'migration-fixture.json').write_text(json.dumps(receipt, indent=2) + '\n')
            env['SQUAD_E2E_V080'] = str(binary)
            self.check('migration-fixture', 'PASS', 'independently verified published v0.8.0; receipt and hashes retained')
        except Exception as error:
            # Continue the suite: legacy-dependent rows must fail explicitly,
            # while unrelated MCP/data rows still execute.
            self.check('migration-fixture', 'FAIL', error)

    def suites(self):
        # Tool Python/dependencies may be supplied by a venv. Do not put them
        # in product PATH. uv is not used: its implicit cache escapes the sandbox.
        toolbin = self.work / 'harness-bin'
        toolbin.mkdir()
        # A symlink relocated outside a venv loses pyvenv.cfg discovery.
        python = toolbin / 'python3'
        python.write_text('#!/bin/sh\nexec ' + shlex.quote(sys.executable) + ' "$@"\n')
        python.chmod(0o700)
        tmux = shutil.which('tmux')
        if tmux:
            wrapper = toolbin / 'tmux'
            wrapper.write_text('#!/bin/sh\nexec ' + shlex.quote(tmux) + ' \"$@\"\n')
            wrapper.chmod(0o700)
        env = dict(self.env, PATH=str(toolbin) + ':' + FACTORY, SQUAD_BIN=str(self.bin),
                   SQUAD_E2E_EXPECT_BINARY_SHA256=self.data['binary_sha256'],
                   PYTHONDONTWRITEBYTECODE='1')
        if self.data.get('release_tag_commit'):
            env.update(SQUAD_SOURCE_COMMIT=self.data['release_tag_commit'],
                       SQUAD_E2E_EXPECT_BINARY_SOURCE_COMMIT=self.data['release_tag_commit'],
                       SQUAD_E2E_EXPECT_BINARY_VERSION=self.args.tag[1:])
        supplied = os.environ.get('SQUAD_VERIFY_FIXTURE') or getattr(self, 'prepared_tools', {}).get('FIXTURE')
        if supplied:
            fixture = self.work / 'fixture/mock_openrouter'
            fixture.parent.mkdir()
            shutil.copy2(Path(supplied).resolve(strict=True), fixture)
            env.update(SQUAD_E2E_FIXTURE=str(fixture), SQUAD_E2E_PROVIDER=str(fixture))
            self.data['fixture_sha256'] = digest(fixture)
            self.data['limitations'].append('Offline provider fixture supplied as test tooling; candidate bytes are never rebuilt. No companion MCP/PTY Rust test executable is supplied implicitly.')
            self.offline(fixture)
        else:
            self.check('offline-saved-result', 'FAIL', 'Released archives omit mock_openrouter; supply SQUAD_VERIFY_FIXTURE to prove a complete loopback-backed run and export')
        for setting, destination in (('TOOLS_MANIFEST', 'SQUAD_E2E_TOOLS_MANIFEST'),
                                     ('MCP_TESTS', 'SQUAD_E2E_MCP_TESTS'),
                                     ('PTY_HARNESS', 'SQUAD_E2E_PTY_HARNESS')):
            source = os.environ.get('SQUAD_VERIFY_' + setting) or getattr(self, 'prepared_tools', {}).get(setting)
            if source:
                copied = self.work / ('supplied-' + setting.lower())
                shutil.copy2(Path(source).resolve(strict=True), copied)
                env[destination] = str(copied)
                self.data.setdefault('supplied_test_tools', {})[setting] = digest(copied)
        for name, (_, runner, _) in SUITES.items():
            print('Running suite: ' + name, flush=True)
            tree = self.work / ('source-' + name)
            dest = self.report / (name + '-raw.json')
            suiteenv = dict(env, SQUAD_E2E_RESULTS=str(dest), SQUAD_E2E_RESULT=str(dest))
            cmd = ['/bin/bash', tree / 'scripts/e2e' / runner]
            if name == 'cli':
                cmd.append(self.bin)  # backward-compatible installed-binary contract
                if (tree / 'scripts/e2e/run_all.py').is_file():
                    # The newer inventory wrapper also orchestrates sibling
                    # suites. They run below from their own reviewed worktrees.
                    # The aggregate wrapper treats omitted sibling owners as failure.
                    # Run its complete CLI owner directly; siblings run independently below.
                    cmd = [sys.executable, tree / 'scripts/e2e/suite.py', self.bin, '--output', dest]
                    if supplied:
                        cmd += ['--fixture', env['SQUAD_E2E_FIXTURE']]
            if name == 'tui':
                cmd += ['--output', self.report / 'tui', '--workers', '2']
                if self.data.get('release_tag_commit'):
                    cmd += ['--source-commit', self.data['release_tag_commit']]
                dest = self.report / 'tui/results.json'
            if name == 'mcp-data':
                cmd = [sys.executable, self.release_script(tree,'mcp_contract_rows.py'), self.bin, '--suite-root', tree]
            old = self.data['suites'][name]
            started = time.monotonic()
            try:
                if name == 'tui':
                    privacy_rc=self.run([sys.executable,self.release_script(tree,'journal_privacy.py'),self.bin], 'journal-privacy.log',suiteenv,cwd=tree,timeout=60)
                    self.check('journal-privacy','FAIL' if privacy_rc else 'PASS','supplied shipping binary; prompt/key absent, unset journal disabled')
                if name == 'mcp-data':
                    self.migration_fixture(suiteenv)
                if digest(self.bin) != self.data['binary_sha256']:
                    raise RuntimeError('Installed binary changed before suite execution')
                rc = self.run(cmd, 'suite-' + name + '.log', suiteenv, cwd=tree, timeout=2100)
                if digest(self.bin) != self.data['binary_sha256']:
                    raise RuntimeError('Installed binary changed during suite execution')
                raw = json.loads(dest.read_text(), object_pairs_hook=unique_object) if dest.is_file() else {}
                if raw:
                    check_candidate(raw, self.bin, self.data['binary_sha256'])
                if name == 'cli':
                    raw = cli_features(raw, old['rows'])
                    proof_file = self.report / 'cli-platform-contracts.json'
                    proof_rc = self.run([sys.executable, self.release_script(tree,'cli_platform_rows.py'), self.bin, '--output', proof_file],
                                        'cli-platform-contracts.log', suiteenv, cwd=tree, timeout=180)
                    proof = json.loads(proof_file.read_text(), object_pairs_hook=unique_object) if proof_file.exists() else {}
                    check_candidate(proof, self.bin, self.data['binary_sha256'])
                    raw = apply_shipping_proofs(raw, proof, ['env.APPDATA', 'env.LOCALAPPDATA'])
                    self.check('cli-platform-contracts', 'FAIL' if proof_rc else 'PASS', 'Runnable shared Unix non-UTF8 environment guard; no platform waiver')
                try:
                    raw, devrc = self.development_rows(name, raw, suiteenv, tree)
                except Exception as error:
                    devrc = 1
                    items = raw.get('features', {})
                    items = items.values() if isinstance(items, dict) else items
                    for item in items:
                        if item.get('status') == 'NEEDS_DEV_BUILD':
                            item.update(status='NOT_RUN', detail=str(error))
                    self.check('development-' + name, 'FAIL', error)
                (self.report / (name + '-combined.json')).write_text(json.dumps(raw, indent=2) + '\n')
                row = normalize(raw, old['rows'], {k:r.get('not_applicable', {}) for k,r in self.policies[name].items()}, platform.system() + '/' + platform.machine())
                row['development_exit_code'] = devrc
                row.update(exit_code=rc, source_ref=old['source_ref'], source_sha=old['source_sha'],
                           candidate_sha256=self.data['binary_sha256'] if raw else None,
                           detail='See suite-' + name + '.log and raw JSON; absent rows are NOT_RUN')
                if not runner_passes(rc, devrc) and row['status'] in ('PASS', 'needs dev build'):
                    row['status'] = 'FAIL'
                    row['detail'] = 'Runner exited nonzero despite passing feature rows'
                if not dest.is_file():
                    row['status'] = 'FAIL'
                    row['detail'] = 'Runner produced no JSON; see suite-' + name + '.log'
                self.data['suites'][name] = row
            except Exception as e:
                old.update(status='FAIL', detail=str(e))
            finally:
                self.data['suites'][name]['elapsed_seconds'] = round(time.monotonic() - started, 3)
                after = digest(self.bin) if self.bin.is_file() else None
                self.data['suites'][name]['installed_sha256_after'] = after
                if after != self.data['binary_sha256']:
                    self.data['suites'][name].update(status='FAIL', detail='Installed binary changed or disappeared during suite')
                    self.check('binary-integrity-' + name, 'FAIL', 'Installed candidate changed; refusing further execution')
                else:
                    self.check('binary-integrity-' + name, 'PASS', after)
            if after != self.data['binary_sha256']:
                break
            write_report(self.report, dict(self.data, verdict='INCOMPLETE'))

    def offline(self, fixture):
        """One complete tournament and a nonempty private Markdown export."""
        proc = sp.Popen([str(fixture), '--scenario', 'happy', '--delay-ms', '1'],
                        stdout=sp.PIPE, stderr=sp.DEVNULL, env=self.env)
        try:
            content = b''
            deadline = time.monotonic() + 15
            while b'export SQUAD_DEBATE_CONFIRM_USD=100\n' not in content:
                if proc.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError('fixture startup failed')
                if select.select([proc.stdout], [], [], .1)[0]:
                    content += os.read(proc.stdout.fileno(), 65536)
            env = dict(self.env)
            for line in content.decode().splitlines():
                if line.startswith('export '):
                    key, value = line[7:].split('=', 1)
                    env[key] = shlex.split(value)[0]
            if not env.get('OPENROUTER_BASE_URL', '').startswith('http://127.0.0.1:'):
                raise RuntimeError('fixture endpoint is not loopback')
            data = self.cwd / 'offline-data'
            common = [self.bin, '--env-file', '/dev/null', '--data-dir', data]
            rc = self.run([*common, 'send', '@all $tournament Choose a safe backup policy', '--yes', '--json'],
                          'smoke-offline.log', env, timeout=240)
            if rc:
                raise RuntimeError(f'offline tournament exited {rc}; see smoke-offline.log')
            databases = list(data.glob('sessions/*/squad.db'))
            if len(databases) != 1:
                raise RuntimeError('offline run did not create exactly one session database')
            with sqlite3.connect(databases[0]) as db:
                row = db.execute('SELECT contest_id,active,state_json FROM contests ORDER BY rowid DESC LIMIT 1').fetchone()
            if not row or row[1] or json.loads(row[2]).get('status', json.loads(row[2]).get('state')) not in ('COMPLETE', 'COMPLETED'):
                raise RuntimeError('offline tournament did not reach a terminal complete state')
            output = self.report / 'offline-result.md'
            rc = self.run([*common, 'export', 'tournament', row[0], '-o', output],
                          'smoke-offline.log', env, append=True)
            if rc or not output.is_file() or output.stat().st_size < 50 or output.stat().st_mode & 0o077:
                raise RuntimeError('offline result was not exported as private nonempty Markdown')
            expected = (data / 'sessions.db', data / 'sessions.lock', data / 'logs/squad.jsonl',
                        databases[0], databases[0].with_name('main.lock'))
            self.offline_smoke_files = {path for path in expected if path.is_file() and path.resolve() == path}
            self.check('offline-saved-result', 'PASS', 'Complete tournament state and private offline-result.md; loopback provider only')
        except Exception as e:
            self.check('offline-saved-result', 'FAIL', e)
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except sp.TimeoutExpired:
                proc.kill()
                proc.wait()
            proc.stdout.close()

    def live(self):
        # No key is inspected by the controller, and neither request nor reply
        # is logged. The caller must supply OPENROUTER_API_KEY in the environment.
        env = dict(self.netenv)
        env.update({k: v for k, v in os.environ.items() if k == 'OPENROUTER_API_KEY'})
        env.update(SQUAD_DAILY_MAX_USD='0', SQUAD_JUDGE_MODEL='openrouter/free',
                   SQUAD_JUDGE_FALLBACKS='member0,member1,member2,member3',
                   **{'SQUAD_MODEL_MEMBER' + str(i): 'openrouter/free' for i in range(4)})
        proc = sp.run([str(self.bin), '--env-file', '/dev/null', 'send', '@all $decide Choose tea or water', '--yes', '--json'],
                      env=env, cwd=self.cwd, stdout=sp.DEVNULL, stderr=sp.DEVNULL, timeout=120)
        self.check('live', 'PASS' if proc.returncode == 0 else 'FAIL', f'one decide mode using free-router models; exit {proc.returncode}; output discarded')

    def uninstall(self):
        if self.args.method == 'homebrew' and self.brew and self.bin.exists():
            rc = self.run([self.brew, 'uninstall', 'shoemoney/tap/squad'], 'uninstall.log', self.brewenv)
        elif self.args.method == 'installer' and (self.work / 'install.sh').is_file():
            rc = self.run(['/bin/bash', self.work / 'install.sh', '--uninstall'], 'uninstall.log', self.netenv)
        else:
            self.bin.unlink(missing_ok=True)
            rc = 0
        if self.args.method == 'homebrew':
            # Bootstrap metadata belongs to the disposable package manager,
            # not Squad. Record it, then remove it before auditing product files.
            tooling = self.home / '.config/homebrew'
            self.data['homebrew_bootstrap_files'] = [str(p.relative_to(self.home)) for p in tooling.rglob('*') if p.is_file()]
            shutil.rmtree(tooling, ignore_errors=True)
        # Product promises to keep regular config/data files. Special files and
        # symlinks are unexpected, including inside those retained directories.
        kept = []
        unexpected = []
        for path in self.home.rglob('*'):
            if path.is_dir() and not path.is_symlink():
                continue
            rel = str(path.relative_to(self.home))
            if path.is_file() and not path.is_symlink() and rel.startswith(('.config/squad/', '.local/share/squad/', 'Library/Application Support/squad/')):
                kept.append(rel)
            else:
                unexpected.append(rel)
        if self.args.method == 'homebrew':
            prefix = self.work / 'brew'
            residue = [p for pattern in ('Cellar/squad', 'opt/squad', 'bin/squad', 'share/man/man1/squad*',
                                        'share/zsh/site-functions/_squad', 'share/fish/vendor_completions.d/squad.fish',
                                        'etc/bash_completion.d/squad') for p in prefix.glob(pattern)]
            unexpected += [str(p.relative_to(self.work)) for p in residue]
        working_files = []
        for directory in (self.cwd, self.work / 'tmp'):
            for path in directory.rglob('*'):
                if path.is_dir() and not path.is_symlink():
                    continue
                if directory == self.cwd:
                    working_files.append(str(path.relative_to(self.cwd)))
                    if path in self.offline_smoke_files and path.is_file() and path.resolve() == path:
                        # Only known files from the completed offline smoke are retained.
                        continue
                unexpected.append(str(path.relative_to(self.work)))
        self.data['uninstall'] = dict(retained_product_files=kept, unexpected=unexpected,
                                     working_directory_files=working_files)
        self.check('uninstall', 'PASS' if not rc and not self.bin.exists() and not unexpected else 'FAIL',
                   f'exit {rc}; retained config/data: {kept}; unexpected: {unexpected}')

    def execute(self):
        try:
            self.prepare_sources()
            self.install()
            self.smoke()
            self.prepare_tools()
            self.suites()
            if self.args.live:
                self.live()
        except Exception as e:
            self.check('execution', 'FAIL', e)
        finally:
            try:
                self.uninstall()
            except Exception as e:
                self.check('uninstall', 'FAIL', e)
            if hasattr(self, 'archive_snapshot'):
                try:
                    method = self.args.method
                    final_hash = self.archive_snapshot.recheck(require_delivery=method == 'installer')
                    self.data['archive_sha256_after'] = final_hash
                    if method == 'homebrew':
                        if digest(self.brew_archive) != final_hash:
                            raise RuntimeError('Homebrew cached archive changed')
                        self.check('archive-integrity', 'NOT_RUN', 'Homebrew cache observation does not identify the extracted archive')
                    else:
                        field = 'installer_archive_sha256' if method == 'installer' else 'copied_archive_sha256'
                        if self.data.get(field) != final_hash:
                            raise RuntimeError('no matching install-time archive measurement')
                        self.check('archive-integrity', 'PASS', final_hash)
                except Exception as error:
                    self.check('archive-integrity', 'FAIL', error)
            for tree in self.trees:
                rc = self.run(['git', '-C', ROOT, 'worktree', 'remove', '--force', tree],
                              'cleanup.log', self.netenv, append=True)
                if rc:
                    self.check('checkout-cleanup', 'FAIL', f'could not unregister owned worktree: {tree}')
            if self.artifact_server:
                self.artifact_server.shutdown()
                self.artifact_server.server_close()
            if not self.args.keep:
                shutil.rmtree(self.work)
                try:
                    self.work.parent.rmdir()
                except OSError:
                    pass
            self.data['sandbox_retained'] = self.args.keep
        for suite in self.data['suites'].values():
            for row in suite['rows'].values():
                execution = row.setdefault('execution', dict(role='not-run', binary=None, sha256=None, source_commit=None))
                execution['shipping_commit'] = self.data.get('shipping_source_commit')
                execution['development_commit'] = self.data.get('development_binary', {}).get('source_commit')
        checks = self.data['checks']
        suites = self.data['suites']
        passed = (all(c['status'] == 'PASS' for c in checks.values()) and
                  len(suites) == 3 and all(s['status'] == 'PASS' for s in suites.values()))
        self.data['verdict'] = ('REHEARSAL_PASS' if self.data.get('rehearsal') else 'CANDIDATE_PASS' if self.data.get('publication_candidate') else 'PASS') if passed else 'FAIL'
        write_report(self.report, self.data)
        print(f"Report: {self.report / 'REPORT.md'}\nOverall: {self.data['verdict']}", flush=True)
        return 0 if passed else 1


def container_run(args, report):
    # The only writable host mount is the requested report directory. Source is
    # copied into the container so git metadata/worktrees never cross machines.
    name = 'squad-prv-' + uuid.uuid4().hex[:12]
    cmd = ['docker', 'run', '--rm', '--name', name, '--network', 'bridge',
           '--platform', 'linux/amd64',
           '-v', str(ROOT / 'scripts/release') + ':/input:ro', '-v', str(report) + ':/report']
    if args.artifacts_dir:
        cmd += ['-v', str(args.artifacts_dir) + ':/candidate-artifacts:ro']
    exports = []
    if platform.system() == 'Linux':
        for setting in ('FIXTURE', 'TOOLS_MANIFEST', 'MCP_TESTS', 'PTY_HARNESS'):
            supplied = os.environ.get('SQUAD_VERIFY_' + setting)
            if supplied:
                source = Path(supplied).resolve(strict=True)
                destination = '/supplied-' + setting.lower()
                cmd += ['-v', str(source) + ':' + destination + ':ro']
                exports.append('SQUAD_VERIFY_' + setting + '=' + destination)
    bootstrap = (
        'set -eu; '
        'if command -v apt-get >/dev/null; then '
        'apt-get update -qq; apt-get install -y -qq bash curl git python3 python3-venv xz-utils ca-certificates util-linux build-essential pkg-config; '
        'else dnf install -y bash curl git python3 python3-pip xz ca-certificates util-linux shadow-utils gcc gcc-c++ make pkgconf-pkg-config; fi; '
        'git clone https://github.com/shoemoney/squad /repo; ' +
        ('git -C /repo fetch origin ' + shlex.quote(args.source_ref) + '; ' if args.source_ref else '') +
        ''.join('git -C /repo fetch origin ' + shlex.quote(ref) + '; ' for ref in args.suite_refs.values()) +
        'mkdir -p /repo/scripts/release; cp -R /input/. /repo/scripts/release/; cd /repo; '
        'python3 -m venv /tools; /tools/bin/pip install pyte==0.8.2 pillow==12.3.0; '
        'curl -qfsSL https://sh.rustup.rs -o /tools/rustup-init.sh; '
        'RUSTUP_HOME=/tools/rustup CARGO_HOME=/tools/cargo sh /tools/rustup-init.sh -y --profile minimal --default-toolchain 1.99.1 --no-modify-path; '
        'useradd -m verifier; install -d -o verifier -g verifier /proof; '
        'chown -R verifier:verifier /repo /tools; '
        'set +e; runuser -u verifier -- env RUSTUP_HOME=/tools/rustup CARGO_HOME=/tools/cargo PATH=/tools/bin:/tools/cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin '
        + ' '.join(shlex.quote(value) for value in exports) + ' '
        '/bin/bash scripts/release/verify-release.sh "$@"; result=$?; '
        'cp -R /proof/. /report/; '
        + 'chown -R ' + str(os.getuid()) + ':' + str(os.getgid()) + ' /report; '
        + 'exit "$result"')
    cmd += [args.image, '/bin/bash', '-c', bootstrap,
            'verify-linux', args.tag, '--method', args.method, '--report', '/proof']
    if args.artifacts_dir:
        cmd += ['--artifacts-dir', '/candidate-artifacts']
        if args.publication_candidate:
            cmd += ['--publication-candidate']
            if args.rehearsal_source:cmd += ['--rehearsal-source',args.rehearsal_source]
        else:
            cmd += ['--source-ref', args.source_ref]
    for owner, ref in args.suite_refs.items():
        cmd += ['--suite-ref', owner + '=' + ref]
    controller_commit = sp.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    controller_sha256 = digest(Path(__file__))
    started = time.monotonic()
    rc = sp.call(cmd)
    if not (report / 'summary.json').exists():
        summary = dict(schema_version=1, tag=args.tag, method=args.method, platform='linux/amd64 Docker',
                       verdict='FAIL', checks={'container': dict(status='FAIL', detail=f'container setup exited {rc}')},
                       suites={name: dict(normalize({}, ['harness-' + name + '-inventory']), detail='Container setup failed before suite execution') for name in SUITES},
                       limitations=['Container setup failed before product verification.'])
        write_report(report, summary)
    metadata = dict(container=name, image=args.image, network='bridge',
                    controller_commit=controller_commit, controller_sha256=controller_sha256,
                    elapsed_seconds=round(time.monotonic() - started, 3), exit_code=rc,
                    removed=sp.run(['docker', 'inspect', name], stdout=sp.DEVNULL,
                                   stderr=sp.DEVNULL).returncode != 0)
    (report / 'container.json').write_text(json.dumps(metadata, indent=2) + '\n')
    return rc or (0 if json.loads((report / 'summary.json').read_text())['verdict'] in ('PASS', 'REHEARSAL_PASS', 'CANDIDATE_PASS') else 1)


def main(argv=None):
    args = arguments(argv)
    report = (args.report or Path('release-verification-' + args.tag + '-' + args.method + '-' + time.strftime('%Y%m%d-%H%M%S'))).resolve()
    report.mkdir(parents=True, exist_ok=True)
    if any(report.iterdir()):
        raise SystemExit('report directory must be empty: ' + str(report))
    os.chmod(report, 0o700)
    os.umask(0o077)
    docker = shutil.which('docker')
    docker_ok = docker and sp.run([docker, 'info'], stdout=sp.DEVNULL, stderr=sp.DEVNULL, timeout=15).returncode == 0
    if args.linux or (platform.system() == 'Linux' and docker_ok and not args.publication_candidate and not args.keep and not args.live and not Path('/.dockerenv').exists()):
        if not docker_ok:
            write_report(report, dict(schema_version=1, tag=args.tag, method=args.method, platform='linux/amd64 Docker',
                                     verdict='FAIL', checks={'docker': dict(status='FAIL', detail='Docker daemon unavailable; no service was started')},
                                     suites={name: dict(normalize({}, ['harness-' + name + '-inventory']), detail='Docker daemon unavailable; suite not executed') for name in SUITES},
                                     limitations=['Run natively on a Linux x86_64 host.']))
            print('Docker daemon unavailable. Report: ' + str(report / 'REPORT.md'), file=sys.stderr)
            return 1
        return container_run(args, report)
    return Verification(args, report).execute()


if __name__ == '__main__':
    sys.exit(main())
