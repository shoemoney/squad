// Starts the fake OpenRouter and `squad -w local --no-open --port 0` for one test, and stops exactly those two
// processes afterwards (by PID: never by name).
import { spawn, execFileSync, type ChildProcess } from 'node:child_process';
import { createServer } from 'node:net';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

// Two pieces, so that a code review does not leave this file out as a possible secret.
const FAKE_KEY = 'sk-or-' + 'e2e-not-a-real-key-123456';

export const repoRoot = path.resolve(__dirname, '../../..');
const mockScript = path.join(repoRoot, 'scripts/dev/mock-openrouter.py');

export function squadBinary(): string {
  const bin = process.env.SQUAD_BIN || path.join(process.env.CARGO_TARGET_DIR || path.join(repoRoot, 'target'), 'release/squad');
  if (!existsSync(bin)) throw new Error(`No squad binary at ${bin}. Run \`cargo build --release\` first, or set SQUAD_BIN.`);
  return bin;
}

export type StackOptions = {
  /** Extra mock environment: MOCK_FAIL, MOCK_SMALL, MOCK_DELAY. */
  mock?: Record<string, string>;
  /** The mock also answers the leader's question call (`mock: { MOCK_ASK: 'none' }` for no questions). */
  ask?: boolean;
  /** Extra environment for squad: SQUAD_DAILY_MAX_USD, SQUAD_CHROME. */
  env?: Record<string, string>;
  /** Extra arguments, for example ['-y']. */
  args?: string[];
  /** `-w all` over self-signed HTTPS with a token file, instead of `-w local`. */
  all?: boolean;
};

export type Stack = {
  /** The link squad printed, token included. Works once. */
  url: string;
  origin: string;
  token: string;
  /** Where the self-signed certificate is, for `all` stacks. */
  certFile?: string;
  /** The folder squad runs in. It is a git repository with a few files. */
  work: string;
  /** Selected trusted --env-file, for precedence and no-edit proofs. */
  envFile: string;
  /** Saved runs live here: squad-prds, squad-debates. */
  dataDir: string;
  /** Every chat request the model got: {model, messages}. */
  requests(): { model: string; messages: { role: string; content: unknown }[] }[];
  /** The text of every message of every request, joined (for "was the text sent as typed"). */
  sentText(): string[];
  stderr(): string;
  /** Hold mock streams after their first content chunk until the page observes it. */
  holdStreams(): void;
  releaseStreams(): void;
  /** Stops the two processes this stack started (by PID), waits for them to be gone, and deletes its folder. */
  stop(): Promise<void>;
};

function lines(child: ChildProcess, stream: 'stdout' | 'stderr', sink: (line: string) => void) {
  let buf = '';
  child[stream]!.on('data', (d: Buffer) => {
    buf += d.toString();
    let at: number;
    while ((at = buf.indexOf('\n')) >= 0) { sink(buf.slice(0, at)); buf = buf.slice(at + 1); }
  });
}

function waitFor<T>(what: string, ms: number, poll: () => T | undefined, child: ChildProcess): Promise<T> {
  return new Promise((resolve, reject) => {
    const started = Date.now();
    const timer = setInterval(() => {
      const v = poll();
      if (v !== undefined) { clearInterval(timer); resolve(v); }
      else if (child.exitCode !== null) { clearInterval(timer); reject(new Error(`${what}: process exited with ${child.exitCode}`)); }
      else if (Date.now() - started > ms) { clearInterval(timer); reject(new Error(`${what}: not ready after ${ms} ms`)); }
    }, 25);
  });
}

/** A small git repository: enough text files that Squad does not call it the wrong folder. */
export function makeRepo(dir: string) {
  mkdirSync(path.join(dir, 'src'), { recursive: true });
  mkdirSync(path.join(dir, 'tests'), { recursive: true });
  writeFileSync(path.join(dir, 'README.md'), '# Demo\nA tiny repository for the end-to-end suite.\n');
  writeFileSync(path.join(dir, 'src/lib.rs'), 'pub fn greet(name: &str) -> String { format!("Hello, {name}") }\n');
  writeFileSync(path.join(dir, 'tests/greet.rs'), '#[test]\nfn greets() { assert_eq!(demo::greet("a"), "Hello, a"); }\n');
  writeFileSync(path.join(dir, 'Cargo.toml'), '[package]\nname = "demo"\nversion = "0.1.0"\nedition = "2021"\n');
  for (const f of ['a', 'b', 'c', 'd', 'e', 'f']) writeFileSync(path.join(dir, `notes-${f}.txt`), `text ${f}\n`);
  const git = (...a: string[]) => execFileSync('git', ['-c', 'user.name=e2e', '-c', 'user.email=e2e@example.com', ...a], { cwd: dir, stdio: 'ignore' });
  git('init', '-q', '.');
  git('add', '-A');
  git('commit', '-q', '-m', 'fixture');
}

export async function startStack(opts: StackOptions = {}): Promise<Stack> {
  const root = mkdtempSync(path.join(tmpdir(), 'squad-e2e-'));
  const work = path.join(root, 'work');
  const home = path.join(root, 'home');
  const dataDir = path.join(root, 'data');
  for (const d of [work, home, dataDir]) mkdirSync(d, { recursive: true });
  makeRepo(work);
  const logFile = path.join(root, 'mock-requests.jsonl');
  const streamHold = path.join(root, 'stream-hold');
  const children: ChildProcess[] = [];
  let stderrText = '';
  const stop = async () => {
    const gone = (c: ChildProcess) => new Promise<void>((resolve) => {
      if (c.exitCode !== null || c.signalCode !== null) { resolve(); return; }
      const hard = setTimeout(() => c.kill('SIGKILL'), 3000); // a run in flight can take a moment to wind down
      c.once('exit', () => { clearTimeout(hard); resolve(); });
      c.kill('SIGTERM');
    });
    await Promise.all(children.map(gone));
    try { rmSync(root, { recursive: true, force: true, maxRetries: 20, retryDelay: 100 }); } catch { /* a temp folder: the system clears it */ }
  };
  try {
    const mock = spawn('python3', [opts.ask ? path.join(__dirname, 'mock-ask.py') : mockScript, '--port', '0'], {
      env: { ...process.env, MOCK_DELAY: '0.004', MOCK_LOG: logFile, MOCK_STREAM_HOLD: streamHold, ...opts.mock },
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    children.push(mock);
    let mockPort = 0;
    lines(mock, 'stdout', (l) => { const m = l.match(/127\.0\.0\.1:(\d+)\//); if (m) mockPort = +m[1]; });
    await waitFor('mock', 10_000, () => mockPort || undefined, mock);

    const envFile = path.join(root, 'squad.env');
    writeFileSync(envFile, [
      `OPENROUTER_API_KEY=${FAKE_KEY}`,
      `OPENROUTER_BASE_URL=http://127.0.0.1:${mockPort}/api/v1/`,
      'SQUAD_MODEL_GEMINI=~google/gemini-neon-latest',
      'SQUAD_MODEL_OPUS=~anthropic/claude-opus-latest',
      'SQUAD_MODEL_GPT=~openai/gpt-sol-latest',
      'SQUAD_MODEL_GROK=~x-ai/grok-latest',
      'SQUAD_MODEL_DEEPSEEK=~deepseek/deepseek-flash-latest',
      'SQUAD_MODEL_KIMI=~moonshotai/kimi-pro-latest',
      'SQUAD_JUDGE_MODEL=~anthropic/claude-fable-latest',
      'SQUAD_FORMAT_MODEL=~deepseek/deepseek-flash-latest',
      'SQUAD_FALLBACK_MODELS=',
      `SQUAD_DAILY_MAX_USD=${opts.env?.SQUAD_DAILY_MAX_USD ?? '50'}`,
      `SQUAD_DATA_DIR=${dataDir}`,
      '',
    ].join('\n'));

    const env: NodeJS.ProcessEnv = { PATH: process.env.PATH, HOME: home, SQUAD_DATA_DIR: dataDir, ...opts.env };
    // Chrome cannot sandbox itself inside a container (the Playwright image); the runner opts out with this.
    if (process.env.SQUAD_CHROME_NO_SANDBOX) env.SQUAD_CHROME_NO_SANDBOX = process.env.SQUAD_CHROME_NO_SANDBOX;
    delete env.SQUAD_DAILY_MAX_USD; // set in the env file
    let webArgs = ['-w', 'local', '--no-open', '--port', '0'];
    let token = '';
    let certFile: string | undefined;
    if (opts.all) {
      const port = await freePort();
      certFile = path.join(root, 'cert.pem');
      const keyFile = path.join(root, 'key.pem');
      execFileSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '2', '-subj', '/CN=localhost',
        '-addext', 'subjectAltName=DNS:localhost,IP:127.0.0.1', '-keyout', keyFile, '-out', certFile], { stdio: 'ignore' });
      token = 'e2e-token-'.padEnd(48, 'x');
      const tokenFile = path.join(root, 'token');
      writeFileSync(tokenFile, token + '\n', { mode: 0o600 });
      webArgs = ['-w', 'all', '--no-open', '--port', String(port), '--tls-cert', certFile, '--tls-key', keyFile,
        '--public-origin', `https://127.0.0.1:${port}`, '--web-token-file', tokenFile];
    }
    const squad = spawn(opts.env?.SQUAD_TEST_ADMISSION ? process.env.SQUAD_SEAT_TEST_BIN! : squadBinary(), ['--env-file', envFile, ...(opts.args ?? []), ...webArgs], {
      cwd: work, env, stdio: ['ignore', 'pipe', 'pipe'],
    });
    children.push(squad);
    let url = '';
    lines(squad, 'stderr', (l) => { stderrText += l + '\n'; const m = l.match(/Squad web: (https?:\/\/\S+)/); if (m) url = m[1]; });
    lines(squad, 'stdout', () => {});
    await waitFor('squad', 20_000, () => url || undefined, squad);
    const u = new URL(url);
    if (!opts.all) token = u.hash.replace(/^#token=/, '');
    const requests = () => (existsSync(logFile) ? readFileSync(logFile, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)) : []);
    return {
      holdStreams: () => writeFileSync(streamHold, ''),
      releaseStreams: () => rmSync(streamHold, { force: true }),
      url, origin: u.origin, token, certFile, work, envFile, dataDir, requests,
      sentText: () => requests().flatMap((r) => r.messages.map((m: { content: unknown }) => (typeof m.content === 'string' ? m.content : JSON.stringify(m.content)))),
      stderr: () => stderrText,
      stop,
    };
  } catch (e) {
    await stop();
    throw e;
  }
}

/** A Chrome Squad can screenshot with: SQUAD_CHROME, an installed Chrome or Chromium, or Playwright's own Chromium. */
export function findChrome(): string | undefined {
  const named = process.env.SQUAD_CHROME;
  if (named && existsSync(named)) return named;
  for (const dir of (process.env.PATH ?? '').split(path.delimiter)) {
    for (const exe of ['google-chrome', 'google-chrome-stable', 'chromium', 'chromium-browser']) {
      const p = path.join(dir, exe);
      if (existsSync(p)) return p;
    }
  }
  try {
    // eslint-disable-next-line @typescript-eslint/no-require-imports
    const p: string = require('@playwright/test').chromium.executablePath();
    return p && existsSync(p) ? p : undefined;
  } catch { return undefined; }
}

function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const srv = createServer();
    srv.listen(0, '127.0.0.1', () => { const { port } = srv.address() as { port: number }; srv.close(() => resolve(port)); });
    srv.on('error', reject);
  });
}

/** Runs squad with these arguments and no server: for refusals. Resolves with its exit code and everything it said. */
export function runSquad(args: string[], env: Record<string, string> = {}): Promise<{ code: number | null; said: string }> {
  const home = mkdtempSync(path.join(tmpdir(), 'squad-e2e-run-'));
  return new Promise((resolve, reject) => {
    const child = spawn(squadBinary(), args, {
      cwd: home, stdio: ['ignore', 'pipe', 'pipe'],
      env: { PATH: process.env.PATH, HOME: home, SQUAD_DATA_DIR: path.join(home, 'data'), OPENROUTER_API_KEY: FAKE_KEY, OPENROUTER_BASE_URL: 'http://127.0.0.1:9/api/v1/', ...env },
    });
    let said = '';
    child.stdout.on('data', (d) => { said += d; });
    child.stderr.on('data', (d) => { said += d; });
    const timer = setTimeout(() => { child.kill('SIGTERM'); reject(new Error(`squad ${args.join(' ')} did not exit:\n${said}`)); }, 15_000);
    child.on('exit', (code) => { clearTimeout(timer); rmSync(home, { recursive: true, force: true }); resolve({ code, said }); });
  });
}
