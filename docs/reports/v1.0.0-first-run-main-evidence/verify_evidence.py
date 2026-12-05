"""Scan retained evidence, including decompressed SQLite checkpoints."""
from pathlib import Path
import gzip,json,sqlite3,hashlib,subprocess,datetime
r=Path(__file__).resolve().parent
marker=b'sk-'+b'or-'
checked=0;matches=[];dbs=[];oversize=[]
for p in r.rglob('*'):
 if not p.is_file():continue
 assert p.name!='.env', 'Credential file retained'
 raw=p.read_bytes();data=gzip.decompress(raw) if p.suffix=='.gz' else raw
 checked+=1
 if marker in data:matches.append(str(p.relative_to(r)))
 if len(raw)>95_000_000:oversize.append(str(p.relative_to(r)))
 if p.name=='squad.db':
  db=sqlite3.connect(p);q=db.execute('pragma quick_check').fetchone()[0];db.close();dbs.append({'path':str(p.relative_to(r)),'quick_check':q});assert q=='ok'
report=r.parent/'v1.0.0-first-run-main.md';assert marker not in report.read_bytes()
a=json.loads((r/'final-audit.json').read_text());hi=json.loads((r/'accounting-high-water.json').read_text())
assert a['total_job_model_requests']==127==hi['max_model_requests']
assert hi['max_HTTP_upper']==173<=200
assert not matches and not oversize
assert all(v=={'completion':'0','prompt':'0'} for v in a['main_catalog_prices'].values())
product=subprocess.check_output(['git','diff','bad0fc581a51733c39722e302d57052834c56e57','--','crates','Cargo.toml','Cargo.lock'])
assert not product
prd=r/'saved/design-a-local-first-1-prd.md';sha=hashlib.sha256(prd.read_bytes()).hexdigest();assert sha=='2491d731d173d627729881e7c7b8dace07bc5fedf62e0fe495a4410c2f178924'
first=r/'checkpoints/0407-prd-saved-result/working-results'/prd.name
assert first.read_bytes()==prd.read_bytes(), 'Saved file changed across resume'
meta=json.loads((r/'credential-metadata.json').read_text());assert all(x['mode']=='0o600' and x['uid']==x['owner'] and not x['contents_read'] for x in meta)
result={'checked_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'files_scanned':checked+1,'credential_prefix_matches':matches,'scan_includes_decompressed_gzip':True,'retained_uncompressed_database_checks':dbs,'model_requests':127,'provider_HTTP_upper':173,'hard_cap':200,'corrected_main_spent_micros':0,'corrected_main_unknown_calls':2,'wrong_binary_spent_micros':1424,'no_paid_requirement_pass':False,'product_diff_empty':True,'saved_prd_sha256':sha,'saved_prd_unchanged_across_resume':True,'owned_scratch_removed':not Path('/home/shoemoney/.t3/scratch/first-run-main').exists(),'boost_off':Path('/sys/devices/system/cpu/cpufreq/boost').read_text().strip()=='0'}
assert result['boost_off'];(r/'verification.json').write_text(json.dumps(result,indent=2));print(json.dumps({k:v for k,v in result.items() if k!='retained_uncompressed_database_checks'},indent=2))
