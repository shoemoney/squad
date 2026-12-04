"""Check retained evidence and write a reproducible hash/secret-scan receipt."""
from pathlib import Path
import gzip,zlib,json,hashlib,subprocess,datetime
root=Path(__file__).resolve().parent
marker=b'sk-'+b'or-'
bad=[];manifest=[];frames=0;scanned_bytes=0;redacted_captures=[]
for p in sorted(root.rglob('*')):
    if not p.is_file() or p.name in ['verification.json','manifest.json']:continue
    raw=p.read_bytes()
    content=(zlib.decompressobj(16+zlib.MAX_WBITS).decompress(raw) if p.name.endswith('.reset-truncated') else gzip.decompress(raw)) if raw.startswith(b'\x1f\x8b') else raw
    if marker in content:bad.append(str(p.relative_to(root)))
    if (p.suffix=='.txt' or p.name.startswith('frames-')) and b'[REDACTED]' in content:
        redacted_captures.append(str(p.relative_to(root)))
    scanned_bytes+=len(content)
    if p.name.startswith('frames-') and p.suffix=='.gz':
        for line in content.splitlines():
            row=json.loads(line);assert isinstance(row['screen'],str);frames+=1
    manifest.append({'path':str(p.relative_to(root)),'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest()})
account=json.loads((root/'accounting.json').read_text())
rows=[a for v in account.values() if isinstance(v,dict) for d in v['databases'] for a in d.get('attempts',[])]
assert all(a['model'].endswith(':free') for a in rows)
assert all(a['reported_cost_micros']==0 and a['unresolved']==0 for a in rows)
checks=[d['quick_check'] for v in account.values() if isinstance(v,dict) for d in v['databases']]
assert all(c=='ok' for c in checks)
spend=[s for v in account.values() if isinstance(v,dict) for d in v['databases'] for s in d.get('spend',[])]
assert all(s['spent_micros']==0 and s['reserved_micros']==0 and s['unknown_calls']==0 for s in spend)
request_bound=json.loads((root/'request-bound.json').read_text())
assert request_bound['model_requests']==len(rows)
assert request_bound['all_provider_HTTP_upper_bound']<200
assert not bad,bad
assert not redacted_captures,redacted_captures
actions=[json.loads(l) for l in (root/'A-80x24/actions.jsonl').read_text().splitlines()]
brief=next(a['t'] for a in actions if a['label']=='original-brief')
# Exiting/returning after saved PRD is separately labelled and is not chain work.
chain=[a for a in actions if brief<a['t']<2616.901]
assert all(a['input']=='\r' for a in chain),chain
assert not subprocess.check_output(['git','diff','--name-only','--','crates','Cargo.toml','Cargo.lock'],text=True).strip()
receipt={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'files_scanned':len(manifest)+2,'hash_manifest_files':len(manifest),
    'uncompressed_bytes_scanned':scanned_bytes,'credential_prefix_matches':len(bad),'gzip_frames_validated':frames,
    'capture_key_redaction_markers':len(redacted_captures),
    'model_requests':len(rows),'all_requested_models_free':True,'all_model_attempt_costs_zero':True,
    'provider_HTTP_upper_bound':request_bound['all_provider_HTTP_upper_bound'],
    'all_model_attempts_settled':True,'sqlite_quick_checks':len(checks),'sqlite_all_ok':True,
    'A_chain_choices_enter_only':True,'product_worktree_unchanged':True,
    'branch':subprocess.check_output(['git','branch','--show-current'],text=True).strip()}
(root/'manifest.json').write_text(json.dumps(manifest,indent=2))
(root/'verification.json').write_text(json.dumps(receipt,indent=2))
for p in root.rglob('*'):
    if not p.is_file():continue
    raw=p.read_bytes()
    content=zlib.decompressobj(16+zlib.MAX_WBITS).decompress(raw) if raw.startswith(b'\x1f\x8b') else raw
    assert marker not in content,p
print(json.dumps(receipt,indent=2))
