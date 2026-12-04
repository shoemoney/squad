"""Regenerate metadata only from immutable completed-run observations."""
import collections
import json
from pathlib import Path
import sys
sys.path.insert(0, str(Path.cwd() / 'scripts/release'))
import verify_release as v
base = Path(__file__).resolve().parent
report = base / 'dual-six'
original = report / 'summary.json'
data = json.loads(original.read_text())
assert data['verdict'] != 'INCOMPLETE'
(report / 'summary-controller.json').write_bytes(original.read_bytes())
commit = data['release_tag_commit']
dev = data['development_binary']
v.development_identity(dev['version'], commit, data['tag'])
shipping = Path(data['sandbox']) / 'home/.local/bin/squad'
receipts = {}
rows = []
counts = collections.defaultdict(collections.Counter)
for owner, old in data['suites'].items():
    path = report / ('tui/results.json' if owner == 'tui' else owner + '-raw.json')
    receipts[str(path.relative_to(report))] = v.digest(path)
    raw = json.loads(path.read_text())
    v.check_candidate(raw, shipping, data['binary_sha256'])
    if owner == 'cli':
        raw['features'] = [r for r in raw['features'] if r.get('area') == 'cli']
    features = raw['features']
    features = {r['id']: r for r in features} if isinstance(features, list) else features
    v.binary_rows(features, 'shipping', shipping, data['binary_sha256'], commit)
    selected = [k for k, r in features.items() if r['status'] == 'NEEDS_DEV_BUILD']
    if selected:
        devpath = report / ('tui-development/results.json' if owner == 'tui' else owner + '-development.json')
        receipts[str(devpath.relative_to(report))] = v.digest(devpath)
        observed = json.loads(devpath.read_text())
        v.check_candidate(observed, Path(dev['binary']), dev['sha256'])
        if owner == 'tui':
            retry_path = report / 'tui-companion-recheck/results.json'
            retry_receipt = report / 'companion-recheck-receipt.json'
            if retry_path.exists():
                retry = json.loads(retry_path.read_text())
                receipt = json.loads(retry_receipt.read_text())
                v.check_candidate(retry, Path(dev['binary']), dev['sha256'])
                assert receipt['sourceCommit'] == commit and receipt['sha256'] == dev['sha256']
                assert receipt['exit'] == 0 and all(value == 'PASS' for value in receipt['executedJourneys'].values())
                receipts[str(retry_path.relative_to(report))] = v.digest(retry_path)
                receipts[str(retry_receipt.relative_to(report))] = v.digest(retry_receipt)
                retry_rows = {r['id']: r for r in retry['features']}
                original_journeys = {r['journey']: r for r in observed['journeys']}
                retry_journeys = {r['journey']: r for r in retry['journeys']}
                assert set(retry_journeys) == set(receipt['selectedJourneys'])
                changed = []
                for feature in observed['features']:
                    new = retry_rows.get(feature['id'], {})
                    names = feature.get('journeys', [])
                    missing_fixture = any('examples/mock_openrouter' in (original_journeys[n].get('error') or '') for n in names)
                    fully_observed = names and all((retry_journeys.get(n) or original_journeys[n])['status'] == 'PASS' for n in names)
                    if missing_fixture and fully_observed and new.get('status') == 'PASS':
                        feature['prior_development_observation'] = dict(feature)
                        feature['status'] = 'PASS'
                        feature['observation_recheck'] = str(retry_path.relative_to(report))
                        changed.append(feature['id'])
                observed['prior_development_journeys'] = [original_journeys[n] for n in retry_journeys]
                observed['journeys'] = [r for r in observed['journeys'] if r['journey'] not in retry_journeys] + retry['journeys']
                observed['companion_rechecked_rows'] = changed
                (report / 'tui-reconciled-observations.json').write_text(json.dumps(observed, indent=2) + '\n')
        raw = v.merge_development(raw, observed, selected, Path(dev['binary']), dev['sha256'], commit)
    (report / (owner + '-combined.json')).write_text(json.dumps(raw, indent=2) + '\n')
    normalized = v.normalize(raw, old['rows'])
    if normalized['status'] == 'PASS' and (old.get('development_exit_code') or (old['exit_code'] and not (selected and old['exit_code'] == 1))):
        normalized.update(status='FAIL', detail='nonzero runner was not explained by development-only shipping rows')
    old.update(normalized)
    for identifier, row in old['rows'].items():
        execution = row.setdefault('execution', dict(role='not-run', binary=None, sha256=None, source_commit=None))
        execution.update(shipping_commit=commit, development_commit=dev['source_commit'])
        record = dict(owner=owner, id=identifier, status=row['status'], **execution)
        rows.append(record)
        counts[(owner, execution['role'])][row['status']] += 1
assert len(rows) == 1638
assert all(r['shipping_commit'] == r['development_commit'] == commit for r in rows)
data['verdict'] = 'PASS' if all(r['status'] == 'PASS' for r in data['checks'].values()) and all(r['status'] == 'PASS' for r in data['suites'].values()) else 'FAIL'
data['report_aggregation'] = dict(formatter_sha256=v.digest(Path(v.__file__)), raw_receipt_sha256=receipts,
    detail='Metadata regenerated from unchanged raw observations; original controller summary retained.')
v.write_report(report, data)
(base / 'rows-by-binary.json').write_text(json.dumps(dict(candidateCommit=commit, developmentCommit=dev['source_commit'], rows=rows), indent=2) + '\n')
result = [dict(owner=k[0], binary=k[1], counts=dict(value)) for k, value in sorted(counts.items())]
(base / 'owner-binary-counts.json').write_text(json.dumps(result, indent=2) + '\n')
p = base.parent.parent / 'v1.0.0-release-rehearsal-macos-dual.md'
text = p.read_text()
table = ['| Owner | Binary | Row results |', '| --- | --- | --- |']
for r in result:
    table.append('| ' + r['owner'] + ' | ' + r['binary'] + ' | ' + ', '.join(str(n)+' '+status for status,n in r['counts'].items()) + ' |')
text = text.replace('FINAL_RESULTS', '\n'.join(table) + '\n\nOverall **'+data['verdict']+'**. All 1,638 rows are accounted for. The [per-row binary receipt](v1.0.0-release-rehearsal-macos/evidence/rows-by-binary.json) records both commits for every row. The [full report](v1.0.0-release-rehearsal-macos/evidence/dual-six/REPORT.md) lists every nonpassing row; raw observations and the original controller summary are retained. Combined metadata was regenerated with the corrected diagnostic association; raw test results and their SHA-256 receipts are unchanged.')
p.write_text(text)
print(json.dumps(result, indent=2))
print('Verdict:', data['verdict'])
