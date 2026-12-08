"""Offline mutation checks for frozen TUI evidence; no executables or providers."""
import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import tui_collect
import tui_inventory
import tui_manifest
from tui_slices import matches_journey


class SliceEvidenceTests(unittest.TestCase):
    def test_split_journey_evidence_passes_full_mode_rows(self):
        groups = {'q': 'slice-d:quota-quit-idle, slice-d:quota-quit-held-active',
                  'ctrl-c': 'slice-d:quota-interrupt-idle, slice-d:quota-interrupt-held-active',
                  'enter': 'slice-d:quota-navigation-temporary, slice-d:quota-navigation-held',
                  'esc': 'slice-d:quota-navigation-temporary, slice-d:quota-navigation-held',
                  'p': 'slice-d:quota-navigation-held'}
        registry = [dict(id=key, test=group) for key, group in groups.items()]
        variants = ['quota-quit-idle', 'quota-quit-held-active',
                    'quota-interrupt-idle', 'quota-interrupt-held-active',
                    'quota-navigation-temporary', 'quota-navigation-held']
        journeys = []
        for variant in variants:
            name = 'slice-d:'+variant
            ids = [feature['id'] for feature in registry if matches_journey(feature['test'], name)]
            for size in ('80x24', '120x36'):
                journeys.append(dict(journey=name+'-'+size, feature_ids=ids, status='PASS'))
        for feature in tui_manifest.feature_results(registry, journeys):
            self.assertEqual(feature['status'], 'PASS')
            self.assertEqual(len(feature['journeys']), 2 if feature['id'] == 'p' else 4)
        self.assertFalse(matches_journey('slice-d:quota-navigation', 'slice-d:quota-navigation-temporary'))
        self.assertTrue(matches_journey('slice-a:admission', 'slice-a:admission-(80, 24)'))


class FrozenEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.registry = [dict(id='tui-one', feature='One', source='screen.rs:1', test='first'),
                         dict(id='tui-two', feature='Two', source='screen.rs:2', test='second')]
        files = {
            'scripts/e2e/tui.py': 'driver',
            'scripts/e2e/tui_manifest.py': 'shared canonical manifest',
            'scripts/e2e/tui_inventory.py': 'inventory implementation',
            'scripts/e2e/mappings/slice_d.json': '{}',
            'scripts/review-kit/v2/harness.py': 'assert observed == expected',
            'docs/e2e/features-tui.md': 'feature table',
            'docs/e2e/tui-source-lock.json': '{}',
            'crates/squad-tui/src/screen.rs': 'screen implementation',
        }
        for name, content in files.items():
            self.write(name, content)
        for target, value in (('tui_manifest.ROOT', self.root),
                              ('tui_inventory.ROOT', self.root),
                              ('tui_inventory.inventory', lambda: copy.deepcopy(self.registry))):
            mock = patch(target, value)
            mock.start()
            self.addCleanup(mock.stop)
        self.manifest = dict(tui_manifest.suite_manifest(), binary_sha256='binary',
                             provider_sha256='fixture', pty_harness_sha256='pty',
                             installed=False, review_state_compiled=True,
                             candidate_source='candidate', fast=False)

    def write(self, name, text):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        return path

    def run_result(self, statuses=('PASS', 'PASS')):
        journeys = [dict(journey=name, feature_ids=[row['id']], status=status, seconds=1)
                    for name, row, status in zip(('first', 'second'), self.registry, statuses)]
        return dict(manifest=copy.deepcopy(self.manifest), seconds=len(journeys),
                    features=tui_manifest.feature_results(self.registry, journeys), journeys=journeys)

    def collect(self, *runs):
        paths = [self.write('result-'+str(index)+'.json', json.dumps(run))
                 for index, run in enumerate(runs)]
        return tui_collect.collect(paths)

    def test_failed_attempt_remains_after_focused_correction(self):
        full = self.run_result(('FAIL', 'PASS'))
        correction = self.run_result()
        correction['journeys'] = correction['journeys'][:1]
        correction['features'] = tui_manifest.feature_results(self.registry, correction['journeys'])
        collected = self.collect(full, correction)
        self.assertEqual([row['status'] for row in collected['features']], ['PASS', 'PASS'])
        self.assertEqual([row['status'] for row in collected['attempt_history']], ['FAIL', 'PASS', 'PASS'])
        self.assertEqual(collected['full_run_seconds'], 2)
        self.assertEqual(collected['seconds'], 4)
        self.assertEqual(len(collected['verifications']), 2)

    def test_checkout_edits_additions_and_deletions_reject_stale_pass(self):
        run = self.run_result()
        for name in ('scripts/e2e/tui.py', 'scripts/e2e/tui_manifest.py',
                     'scripts/e2e/tui_inventory.py', 'scripts/review-kit/v2/harness.py',
                     'scripts/e2e/mappings/slice_d.json', 'docs/e2e/features-tui.md',
                     'docs/e2e/tui-source-lock.json', 'crates/squad-tui/src/screen.rs'):
            path = self.root / name
            original = path.read_text()
            with self.subTest(path=name, mutation='edit'):
                path.write_text(original+'\nchanged')
                with self.assertRaisesRegex(ValueError, 'stale suite manifest'):
                    self.collect(run)
                path.write_text(original)
            # Required docs files fail closed when missing; dynamic input files
            # change the canonical file set, even with no remaining import.
            with self.subTest(path=name, mutation='delete'):
                path.unlink()
                with self.assertRaises((ValueError, FileNotFoundError)):
                    self.collect(run)
                path.write_text(original)
        for name in ('scripts/e2e/mappings/slice_a.json',
                     'scripts/review-kit/v2/new_assertions.py',
                     'crates/squad-tui/src/new_handler.rs'):
            with self.subTest(path=name, mutation='add'):
                path = self.write(name, 'new input')
                with self.assertRaisesRegex(ValueError, 'stale suite manifest'):
                    self.collect(run)
                path.unlink()

    def test_each_missing_manifest_component_fails_closed(self):
        for key in tui_manifest.suite_manifest():
            with self.subTest(key=key):
                run = self.run_result()
                del run['manifest'][key]
                with self.assertRaisesRegex(ValueError, 'suite manifest'):
                    self.collect(run)

    def test_mixed_correction_manifest_is_rejected(self):
        for key in tui_manifest.suite_manifest():
            with self.subTest(key=key):
                full, correction = self.run_result(), self.run_result()
                correction['manifest'][key] = None
                with self.assertRaisesRegex(ValueError, 'suite manifest'):
                    self.collect(full, correction)

    def test_file_set_cannot_be_truncated_or_extended_in_evidence(self):
        for mutation in ('delete', 'add'):
            with self.subTest(mutation=mutation):
                run = self.run_result()
                files = run['manifest']['suite_files_sha256']
                if mutation == 'delete':
                    del files['scripts/review-kit/v2/harness.py']
                else:
                    files['scripts/e2e/ghost.py'] = 'hash'
                with self.assertRaisesRegex(ValueError, 'suite_files_sha256'):
                    self.collect(run)

    def test_changed_registry_id_or_mapping_is_rejected(self):
        for field, value in (('id', 'tui-new'), ('test', 'another-journey')):
            with self.subTest(field=field):
                run = self.run_result()
                run['manifest']['feature_registry'][0][field] = value
                with self.assertRaisesRegex(ValueError, 'feature_registry'):
                    self.collect(run)

    def test_current_registry_change_is_rejected(self):
        run = self.run_result()
        self.registry[0]['test'] = 'changed-current-mapping'
        with self.assertRaisesRegex(ValueError, 'feature_registry'):
            self.collect(run)

    def test_unknown_feature_and_correction_remapping_are_rejected(self):
        full = self.run_result()
        for ids in (['tui-unknown'], ['tui-two'], []):
            with self.subTest(ids=ids):
                correction = self.run_result()
                correction['journeys'][0]['feature_ids'] = ids
                correction['features'] = tui_manifest.feature_results(self.registry, correction['journeys'])
                with self.assertRaises(ValueError):
                    self.collect(full, correction)

    def test_feature_rows_cannot_be_dropped_added_or_rewritten(self):
        for mutation in ('delete', 'add', 'mapping', 'status'):
            with self.subTest(mutation=mutation):
                run = self.run_result()
                if mutation == 'delete':
                    run['features'].pop()
                elif mutation == 'add':
                    run['features'].append(dict(run['features'][0], id='tui-unknown'))
                elif mutation == 'mapping':
                    run['features'][0]['test'] = 'changed'
                else:
                    run['journeys'][0]['status'] = 'FAIL'
                with self.assertRaisesRegex(ValueError, 'feature rows'):
                    self.collect(run)

    def test_full_first_run_and_fast_guards_remain(self):
        full = self.run_result()
        focused = self.run_result()
        focused['journeys'] = focused['journeys'][:1]
        focused['features'] = tui_manifest.feature_results(self.registry, focused['journeys'])
        with self.assertRaisesRegex(ValueError, 'first result must be a complete run'):
            self.collect(focused, full)
        full['manifest']['fast'] = True
        with self.assertRaisesRegex(ValueError, 'Fast runs'):
            self.collect(full)

    def test_status_projection_preserves_installed_and_failed_evidence(self):
        # Runner and collector share this projection. Mixed PASS/XFAIL remains
        # FAIL as in the runner; unsupported installed hooks retain their label.
        for statuses, expected in ((('PASS', 'NEEDS_DEV_BUILD'), 'NEEDS_DEV_BUILD'),
                                   (('PASS', 'XFAIL'), 'FAIL'),
                                   (('XFAIL', 'XFAIL'), 'XFAIL'),
                                   (('PASS', 'XPASS'), 'FAIL'),
                                   (('PASS', 'FAIL'), 'FAIL')):
            with self.subTest(statuses=statuses):
                journeys = [dict(journey=str(index), feature_ids=['tui-one'], status=status)
                            for index, status in enumerate(statuses)]
                self.assertEqual(tui_manifest.feature_results(self.registry, journeys)[0]['status'],
                                 expected)

    def test_gap_cannot_turn_into_pass_from_incidental_evidence(self):
        self.registry[0]['test'] = 'GAP'
        self.manifest.update(tui_manifest.suite_manifest())
        result = self.collect(self.run_result())
        self.assertEqual(result['features'][0]['status'], 'GAP')

    def test_unknown_journey_correction_is_rejected(self):
        full, correction = self.run_result(), self.run_result()
        correction['journeys'][0]['journey'] = 'new-journey'
        correction['features'] = tui_manifest.feature_results(self.registry, correction['journeys'])
        with self.assertRaisesRegex(ValueError, 'journey feature mapping'):
            self.collect(full, correction)


if __name__ == '__main__':
    unittest.main()
