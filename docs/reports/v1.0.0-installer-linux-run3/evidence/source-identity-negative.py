"""Installation-stage negative only; never an acceptance-pass substitute."""
import hashlib,importlib.util,json,shutil,subprocess,sys
from pathlib import Path
repo=Path(sys.argv[1]);artifacts=Path(sys.argv[2]);report=Path(sys.argv[3]);report.mkdir()
spec=importlib.util.spec_from_file_location('verify_release',repo/'scripts/release/verify_release.py');v=importlib.util.module_from_spec(spec);spec.loader.exec_module(v)
pin=subprocess.check_output(['git','-C',repo,'rev-parse','dd0a3a8df'],text=True).strip()
args=v.arguments(['v0.9.0-beta.1','--artifacts-dir',str(artifacts),'--source-ref',pin,'--method','archive'])
probe=v.Verification(args,report);probe.data['release_tag_commit']=pin
error=None
try:
    probe.install()
except RuntimeError as exc:
    error=str(exc);print('EXPECTED_REJECTION:',error,flush=True)
finally:
    probe.uninstall()
    if probe.artifact_server:probe.artifact_server.shutdown();probe.artifact_server.server_close()
    shutil.rmtree(probe.work)
    try:probe.work.parent.rmdir()
    except OSError:pass
result=dict(scope='production install() stage isolated from the known missing-CLI-inventory preflight; not a full verifier acceptance run',expected_source=pin,expected_version='0.9.0-beta.1',checks=probe.data['checks'],error=error,refused=error=='development binary source/version differs from candidate')
(report/'result.json').write_text(json.dumps(result,indent=2)+'\n');assert result['refused']
