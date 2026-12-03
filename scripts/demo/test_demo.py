"""Contract tests: no provider traffic; refusal, ledger accounting and isolation."""
from datetime import datetime
from contextlib import closing
import importlib.util
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest
from contextlib import redirect_stdout
import io
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('preflight', Path(__file__).with_name('preflight.py'))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


class DemoTests(unittest.TestCase):
    def test_offline_default_never_probes_and_never_prints_key(self):
        with tempfile.TemporaryDirectory() as tmp:
            output = io.StringIO()
            argv = ['preflight', '--prepared', tmp, '--binary', '/bin/true']
            with patch('sys.argv', argv), patch.dict(m.os.environ, {'OPENROUTER_API_KEY': 'synthetic-private'}), patch.object(m, 'request', side_effect=AssertionError('network forbidden')), redirect_stdout(output):
                self.assertTrue(m.main())  # No valid preparation or recording TTY.
            self.assertIn('SKIP [free/paid model probes]', output.getvalue())
            self.assertNotIn('synthetic-private', output.getvalue())

    def test_live_preparation_requires_a_separate_free_judge(self):
        env = {'DEMO_FREE_MODEL': 'a/a:free', 'DEMO_FREE_MODEL_2': 'b/b:free',
               'DEMO_FREE_MODEL_3': 'c/c:free'}
        with self.assertRaises(ValueError):
            m.selected_free_roster(env)
        for judge in ('a/a:free', 'd/paid'):
            with self.assertRaises(ValueError):
                m.selected_free_roster({**env, 'DEMO_FREE_JUDGE': judge})
        self.assertEqual(m.selected_free_roster({**env, 'DEMO_FREE_JUDGE': 'd/d:free'}),
                         (['a/a:free', 'b/b:free', 'c/c:free'], 'd/d:free'))

    def test_resume_cleans_its_owned_provider_on_success_and_app_error(self):
        prepare_spec = importlib.util.spec_from_file_location('demo_prepare', Path(__file__).with_name('prepare.py'))
        prepare = importlib.util.module_from_spec(prepare_spec)
        prepare_spec.loader.exec_module(prepare)
        for failed in (False, True):
            with self.subTest(app_error=failed), tempfile.TemporaryDirectory() as tmp:
                settings = Path(tmp) / 'resume.json'
                settings.write_text(json.dumps({'binary': '/unused/squad', 'data': tmp, 'cwd': tmp,
                                                'env': {'PATH': '/usr/bin'}}))
                provider = unittest.mock.Mock()
                provider.poll.return_value = None
                def start(*args, **kwargs):
                    kwargs['stdout'].write('export OPENROUTER_BASE_URL=http://127.0.0.1:32123/api/v1/\n')
                    kwargs['stdout'].flush()
                    return provider
                with patch.object(prepare.subprocess, 'Popen', side_effect=start), patch.object(prepare.subprocess, 'call', side_effect=OSError('synthetic') if failed else None, return_value=0):
                    if failed:
                        with self.assertRaises(OSError):
                            prepare.resume(settings)
                    else:
                        self.assertEqual(prepare.resume(settings), 0)
                provider.terminate.assert_called_once()
                provider.wait.assert_called_once()

    def test_missing_models_and_key_make_no_requests(self):
        rows = []
        with patch.object(m, 'request', side_effect=AssertionError('network forbidden')):
            m.live_checks('', '', '', lambda *row: rows.append(row))
        self.assertFalse(rows[0][0])

    def test_expensive_or_unknown_prices_prevent_completions(self):
        for price in ({'prompt': '0', 'completion': '0'},
                      {'prompt': '1', 'completion': '1'},
                      {'prompt': '0', 'completion': '0', 'web_search': '1'},
                      {'prompt': 'nan', 'completion': '0'}):
            rows = []
            catalog = {'free/a:free': {'pricing': {'prompt': '0', 'completion': '0'}},
                       'paid/b': {'pricing': price}}
            with patch.object(m, 'live_catalog', return_value=catalog), patch.object(m, 'request', side_effect=AssertionError('completion forbidden')):
                m.live_checks('synthetic', 'free/a:free', 'paid/b', lambda *row: rows.append(row))
            self.assertFalse(rows[0][0])

    def test_two_tiny_calls_only_and_no_key_in_output(self):
        rows = []
        catalog = {'free/a:free': {'pricing': {'prompt': '0', 'completion': '0'}},
                   'paid/b': {'pricing': {'prompt': '.0000001', 'completion': '.0000002'}}}
        reply = {'choices': [{'message': {'content': 'OK'}}], 'usage': {'cost': .00001}}
        with patch.object(m, 'live_catalog', return_value=catalog), patch.object(m, 'request', return_value=reply) as call:
            m.live_checks('synthetic-private', 'free/a:free', 'paid/b', lambda *row: rows.append(row))
        self.assertEqual(call.call_count, 2)
        self.assertTrue(all(row[0] for row in rows))
        self.assertTrue(all(c.args[2]['max_tokens'] == 16 for c in call.call_args_list))
        self.assertNotIn('synthetic-private', str(rows))

    def test_daily_subtracts_reservations_and_preserves_unknowns(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)
            with closing(sqlite3.connect(path / 'squad.db')) as db:
                db.execute('CREATE TABLE events(seq INT, kind TEXT, payload TEXT)')
                db.execute('CREATE TABLE spend_daily(day TEXT, spent_micros INT, reserved_micros INT, unknown_calls INT)')
                db.execute('INSERT INTO spend_daily VALUES (?, 1000000, 250000, 2)', [datetime.now().strftime('%Y-%m-%d')])
                db.commit()
            self.assertEqual(m.remaining(path, 5), (3.75, 1, .25, 2))
            with closing(sqlite3.connect(path / 'squad.db')) as db:
                code = 'DAILY_LIMIT_OVERRIDE:' + datetime.now().strftime('%Y-%m-%d') + ':2000000'
                db.execute('INSERT INTO events VALUES (1, ?, ?)', ['system.notice', json.dumps({'code': code})])
                db.commit()
            self.assertEqual(m.remaining(path, 5), (.75, 1, .25, 2))
            (path / 'sessions').mkdir()
            with self.assertRaises(ValueError):
                m.remaining(path, 5)

    def test_damaged_or_absent_preparation_is_not_ready(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)
            with self.assertRaises(FileNotFoundError):
                m.prepared(path)
            (path / 'demo.json').write_text(json.dumps({'data': tmp, 'binary': '/bin/true', 'kind': 'live free models', 'resume': str(path / 'absent'), 'prd': []}))
            self.assertFalse(m.prepared(path))


if __name__ == '__main__':
    unittest.main()
