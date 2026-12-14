"""Exercise the text mask cache without a browser or animation timing."""
import pathlib
import shutil
import subprocess
import unittest


class TextHoles(unittest.TestCase):
    @unittest.skipUnless(shutil.which('node'), 'node is required for the web effects check')
    def test_rectangles_are_cached_until_text_layout_or_viewport_changes(self):
        source = (pathlib.Path(__file__).resolve().parents[2] / 'crates/squad-cli/web/fx.js').read_text()
        cache = source[source.index('let holesCache ='):source.index('\nexport function fxStart')]
        start = source[source.index('export function fxStart'):source.index('\nexport function ', source.index('export function fxStart') + 1)]
        # Run the real cache and real observer registration; stub only the DOM and renderer.
        script = r'''
const assert = require('node:assert/strict');
let walks = 0, mutation, resize;
const listeners = {};
const shell = {};
const document = {
  getElementById: () => shell,
  createTreeWalker: () => { walks++; return { nextNode: () => null }; },
  createRange: () => ({}),
  fonts: {addEventListener: (name, fn) => { (listeners[name] ??= []).push(fn); }},
};
const window = {innerHeight: 100, innerWidth: 100, addEventListener: (name, fn) => {(listeners[name] ??= []).push(fn);}};
const NodeFilter = {SHOW_ELEMENT: 1, SHOW_TEXT: 4};
class MutationObserver { constructor(fn) {mutation = fn;} observe() {} }
class ResizeObserver { constructor(fn) {resize = fn;} observe() {} }
class Sparks { constructor() { this.ctx = {save(){},resetTransform(){},clearRect(){},restore(){}}; } size() {} }
let layer, banner, card, zone;
const h = () => ({});
const ui = {}; const on = () => {};
'''
        # fxStart contains only setup; stop before the next exported function.
        script += cache + '\n' + start.replace('export function', 'function') + r'''
fxStart({});
const first = textHoles();
assert.equal(textHoles(), first);
assert.equal(walks, 1);
for (const invalidate of [mutation, resize, ...listeners.resize, ...listeners.scroll, ...listeners.loadingdone]) {
  assert.equal(typeof invalidate, 'function');
  invalidate(); textHoles();
  const before = walks; textHoles(); assert.equal(walks, before);
}
assert.equal(walks, 7);
'''
        result = subprocess.run(['node', '-e', script], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)


class SeatDocumentation(unittest.TestCase):
    def test_admission_deviations_recovery_and_evidence_have_one_current_rule(self):
        root = pathlib.Path(__file__).resolve().parents[2]
        readme = (root / 'README.md').read_text()
        guide = (root / 'docs/cli-seats.md').read_text()
        changes = (root / 'CHANGELOG.md').read_text()
        record = (root / 'docs/benchmarks/cli-seats-p4/README.md').read_text()
        fixture = (root / 'crates/squad-cli/tests/fixtures/cli/qwen/0.29.10/README.md').read_text()
        self.assertNotIn('allowed. refused.', readme)
        self.assertIn('CLI not found', readme)
        self.assertIn('No key enables this build', readme)
        self.assertIn('D-ENV / §4.6 deviation', guide)
        self.assertIn('Retry-event quota (§5.2 deviation)', guide)
        self.assertIn('never `Quota`, including with 429 stderr', guide)
        self.assertNotIn('Hold Qwen Code 0.29.10 until a plan login exists', changes)
        self.assertIn('does\nnot enable this build', fixture)
        self.assertEqual(sum(text.count('Current native evidence is') for text in [readme, guide, record]), 1)


if __name__ == '__main__':
    unittest.main()
