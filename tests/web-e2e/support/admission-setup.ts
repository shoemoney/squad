import { execFileSync } from 'node:child_process';
import { writeFileSync, chmodSync } from 'node:fs';
import path from 'node:path';
import { repoRoot } from './stack';
export default function setup() {
  const output = execFileSync('cargo', ['test','-p','squad-cli','--lib','--no-run','--message-format=json'], { cwd:repoRoot, encoding:'utf8', maxBuffer:16*1024*1024 });
  const artifacts = output.split('\n').filter(s=>s.startsWith('{')).map(s=>JSON.parse(s));
  const binary = artifacts.find(a=>a.reason==='compiler-artifact' && a.target.name==='squad' && a.executable)?.executable;
  if (!binary) throw new Error('Missing test-only browser admission host');
  const wrapper = path.join(process.env.CARGO_TARGET_DIR || path.join(repoRoot,'target'), 'seat-admission-host.py');
  writeFileSync(wrapper, `#!/usr/bin/python3
import os,sys,json
os.environ['SQUAD_TEST_WEB_ARGS']=json.dumps(['squad']+sys.argv[1:])
os.execv(${JSON.stringify(binary)},[${JSON.stringify(binary)},'--exact','cli_seats::browser_admission_test_host','--ignored','--nocapture'])
`);
  chmodSync(wrapper,0o700);
  process.env.SQUAD_SEAT_TEST_BIN = wrapper;
}
