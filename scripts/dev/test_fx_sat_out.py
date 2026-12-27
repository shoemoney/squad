"""Run the web battle view over a small fake page: a model that sat out has its line in the story."""
import pathlib
import shutil
import subprocess
import tempfile
import unittest

# Just enough of the page for fx.js: elements that keep their children and text.
PAGE = r'''
const el = () => ({
  children: [], textContent: '', dataset: {}, style: { setProperty() {} },
  classList: { add() {}, remove() {}, toggle() {} },
  setAttribute() {}, addEventListener() {}, getContext: () => ({}),
  getBoundingClientRect: () => ({ left: 0, top: 0, width: 0, height: 0 }),
  appendChild(c) { this.children.push(c); return c; },
  replaceChildren(...c) { this.children = c; },
  get firstChild() { return this.children[0]; },
});
globalThis.window = { devicePixelRatio: 1, innerWidth: 1000 };
globalThis.requestAnimationFrame = () => 0;
globalThis.cancelAnimationFrame = () => {};
export const h = (tag, props, ...kids) => {
  const node = Object.assign(el(), { tag });
  node.children = kids.flat().filter((k) => k && typeof k === 'object');
  node.textContent = kids.filter((k) => typeof k === 'string').join('');
  return node;
};
export const motion = { reduced: true };
export const chars = (n) => String(n);
export const display = (nick) => nick;
export const announce = () => {};
export const icon = () => el();
export const store = {};
export const ui = { camera: false };
export const on = () => {};
export const modeWords = (text) => text;
'''

CHECK = r'''
import assert from 'node:assert/strict';
import { createBattle } from './fx.js';

const lane = (status, reason) => ({ status, reason, text: '' });
const state = (attack, fromDisk) => ({
  from_disk: fromDisk,
  members: [{ nick: 'gem', model: 'vendor/gem', attack }],
  blow: { rule: { status: fromDisk ? 'done' : 'idle' }, findings: '' },
});
const find = (node, name) => (node.className === name || node.tag === name ? node
  : node.children.map((c) => find(c, name)).find(Boolean));
const story = (...states) => {
  const battle = createBattle();
  for (const s of states) battle.update(s);
  return find(battle.el, 'ol').children.map((li) => li.textContent).filter((t) => t.includes('sat out'));
};

const out = lane('skipped', 'too large');
assert.deepEqual(story(state(out, true)), ['gem sat out: too large'], 'a reopened run');
assert.deepEqual(story(state(out, false), state(out, false)), ['gem sat out: too large'], 'a page loaded mid-run');
assert.deepEqual(story(state(lane('idle'), false), state(out, false)), ['gem sat out: too large'], 'live');
'''


class SatOutStory(unittest.TestCase):
    @unittest.skipUnless(shutil.which('node'), 'node is required for the web effects check')
    def test_the_fight_so_far_names_who_sat_out_and_why(self):
        web = pathlib.Path(__file__).resolve().parents[2] / 'crates/squad-cli/web'
        with tempfile.TemporaryDirectory() as tmp:
            tmp = pathlib.Path(tmp)
            shutil.copy(web / 'fx.js', tmp / 'fx.js')
            for name in ('core.js', 'ui.js', 'icons.js'):
                (tmp / name).write_text("export * from './page.js';\n")
            (tmp / 'page.js').write_text(PAGE)
            (tmp / 'check.js').write_text(CHECK)
            (tmp / 'package.json').write_text('{"type": "module"}')
            subprocess.run(['node', 'check.js'], cwd=tmp, check=True)


if __name__ == '__main__':
    unittest.main()
