import json
import os
import tempfile
import unittest
import verify_retirement as rows

class Contracts(unittest.TestCase):
    def saved(self, model):
        return json.dumps(dict(members=[dict(nick="member0", model=model)], judge=rows.FREE, paid=False))

    def test_requires_real_prompt(self):
        before = self.saved(rows.RETIRED)
        menu = "1. Replace (recommended)\n2. Keep\n3. Cancel"
        self.assertTrue(rows.assertions('cancel', 5, menu, False, before, before, []))
        self.assertFalse(rows.assertions('cancel', 5, menu, True, before, before, []))

    def test_retired_request_and_paid_move_fail(self):
        menu = "1. Replace (recommended)\n2. Keep\n3. Cancel"
        before = self.saved(rows.RETIRED)
        self.assertTrue(rows.assertions('replace', 0, menu, True, before, self.saved('fixture/paid'), []))
        self.assertTrue(rows.assertions('keep', 0, menu, True, before, before, [dict(model=rows.RETIRED)]))
        self.assertFalse(rows.assertions('replace', 0, menu, True, before, self.saved(rows.FREE), []))

    def test_pipe_refusal_command_and_disk(self):
        before = self.saved(rows.RETIRED)
        self.assertFalse(rows.assertions('pipe', 5, 'Run squad setup', False, before, before, []))
        for code, text, after in [(0,'squad setup',before),(5,'error',before),(5,'squad setup',self.saved(rows.FREE))]:
            self.assertTrue(rows.assertions('pipe', code, text, False, before, after, []))

    def test_eight_shipping_rows(self):
        policy = json.loads(rows.POLICY.read_text())
        self.assertEqual(len(policy), 8)
        self.assertEqual({r['execution'] for r in policy.values()}, {'shipping'})
        self.assertEqual({(r['route'],r['choice']) for r in policy.values()}, {(r,c) for r in ['direct','alias'] for c in ['replace','keep','cancel','pipe']})

    def test_actual_pty_prompt_and_exit(self):
        with tempfile.TemporaryDirectory() as directory:
            code, text, prompted = rows.drive(['/bin/bash','-c', 'printf "Choice [1]: "; read -r answer; printf "got=%s" "$answer"; exit 7'], dict(os.environ), directory, 'cancel')
            self.assertEqual(code, 7)
            self.assertTrue(prompted)
            self.assertIn('got=3', text)

    def test_release_gate_executes_shipping_adapter_and_fails_missing_row(self):
        from pathlib import Path
        import verify_release as gate
        with tempfile.TemporaryDirectory() as directory:
            c = gate.Verification.__new__(gate.Verification)
            c.work = c.report = c.cwd = Path(directory)
            tree = c.work/'source-cli/scripts/release'; tree.mkdir(parents=True)
            policy = json.loads(rows.POLICY.read_text())
            (tree/'retirement-rows.json').write_text(json.dumps(policy))
            c.bin = c.work/'installed'; c.bin.write_bytes(b'artifact')
            c.env = {}
            c.data = dict(binary_sha256=gate.digest(c.bin), shipping_source_commit='1'*40, checks={})
            for omit in (False,True):
                def execute(command, *args, **kwargs):
                    self.assertEqual(command[2], c.bin)
                    features = {k:dict(status='PASS') for k in policy}
                    if omit: features.pop(next(iter(policy)))
                    (c.report/'retirement.json').write_text(json.dumps(dict(binary=str(c.bin),binarySha256=gate.digest(c.bin),features=features)))
                    return 0
                c.run = execute
                c.retirement()
                self.assertEqual(c.data['checks']['retirement-suite']['status'], 'FAIL' if omit else 'PASS')
