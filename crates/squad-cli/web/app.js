// Placeholder shell for Phase 2: signs in, then proves the event stream. Phase 3 replaces it.
const $ = (id) => document.getElementById(id);
let csrf = '';

async function signIn(token) {
  const res = await fetch('/api/session', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ token }),
  });
  if (!res.ok) return false;
  csrf = (await res.json()).csrf;
  return true;
}

function log(name, data) {
  const line = `${new Date().toLocaleTimeString()}  ${name}  ${data.length > 160 ? data.slice(0, 160) + '...' : data}\n`;
  $('log').textContent = (line + $('log').textContent).slice(0, 20000);
}

function show(snapshot) {
  $('yolo').textContent = snapshot.yolo && snapshot.yolo.on ? 'ON' : 'off';
  if (snapshot.daily) $('spent').textContent = snapshot.daily.spent + ' of $' + snapshot.daily.cap_usd;
}

function stream() {
  $('login').hidden = true;
  $('live').hidden = false;
  $('status').textContent = 'Connected.';
  const source = new EventSource('/api/events');
  for (const name of ['snapshot', 'resync', 'state', 'stage', 'delta', 'quote', 'approved', 'failed', 'pack', 'fit', 'milestone', 'finale', 'debate', 'started', 'saved', 'pricing', 'blow']) {
    source.addEventListener(name, (e) => {
      log(name, e.data);
      if (name === 'snapshot' || name === 'resync' || name === 'state') show(JSON.parse(e.data));
    });
  }
  source.onerror = () => { $('status').textContent = 'Reconnecting...'; };
  source.onopen = () => { $('status').textContent = 'Connected.'; };
}

async function boot() {
  const match = location.hash.match(/token=([^&]+)/);
  if (match) {
    history.replaceState(null, '', location.pathname + location.search);
    if (!(await signIn(decodeURIComponent(match[1])))) {
      $('status').textContent = 'That link was already used or is not valid. Start Squad again for a new one.';
      return;
    }
  }
  const state = await fetch('/api/state');
  if (state.ok) return stream();
  $('status').textContent = 'Sign in with your token.';
  $('login').hidden = false;
  $('login').addEventListener('submit', async (e) => {
    e.preventDefault();
    if (await signIn($('token').value)) { $('token').value = ''; stream(); }
    else $('status').textContent = 'That token is not valid.';
  });
}

boot();
