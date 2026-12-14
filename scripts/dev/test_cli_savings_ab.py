"""Offline checks for the exact paid-run, export and judging scripts."""
import importlib.util
from pathlib import Path
import unittest
import json
import tempfile
import os
import subprocess
from unittest.mock import patch


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(file))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ab = load('ab', 'cli-savings-ab.py')
exporter = load('exporter', 'cli-savings-export.py')
judge = load('judge', 'cli-savings-quality.py')
initializer = load('initializer', 'cli-savings-init-p4.py')


class MeasurementGate(unittest.TestCase):
    def test_initializer_cannot_overwrite_evidence_or_write_into_repository(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            sentinel = root / 'benchmark-state.json'
            sentinel.write_text('valuable evidence')
            with self.assertRaises(ValueError): initializer.initialize(root)
            self.assertEqual(sentinel.read_text(), 'valuable evidence')
        with self.assertRaises(ValueError): initializer.initialize(Path(__file__).parent / 'never-created-evidence')
        self.assertFalse((Path(__file__).parent / 'never-created-evidence').exists())

    def test_phase4_preflight_failure_exports_without_inventing_a_run_folder(self):
        summary={'folder':None,'success':False,'actualMicros':0,'startedAt':'2026-12-13T12:00:00Z','endedAt':'2026-12-13T12:00:01Z','reason':'capacity refused'}
        result=exporter.arm_record(2,'B','plan',{'summary':summary,'startedAt':summary['startedAt']})
        self.assertTrue(result['preflightOnly'])
        self.assertFalse(result['pipelineComplete'])
        self.assertEqual(result['turns'],[])

    def test_phase4_muse_budget_subtracts_only_recorded_claude_dispatches(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'round-data').mkdir()
            (root / 'round-data/cli-calls.json').write_text(json.dumps({'calls': 14}))
            folder = root / 'pair-1-B/squad-prds/run'
            folder.mkdir(parents=True)
            (folder / 'run.json').write_text(json.dumps({'turns': [{'model':'cli:claude','dispatched':True}, {'model':'cli:claude','dispatched':True}, {'model':'cli:claude','dispatched':False}]}))
            self.assertEqual(ab.muse_turns(root), 12)

    def test_alternation_and_strict_washout(self):
        self.assertEqual([ab.first_arm(n) for n in range(1, 5)], ['A', 'B', 'A', 'B'])
        record = {'firstArm': 'A', 'arms': {'A': {'summary': {'endedAt': '2026-12-13T12:00:00Z'}}}}
        for time, allowed in [('13:00:00', False), ('13:00:01', True)]:
            self.assertEqual(ab.ready(record, 'B', ab.timestamp('2026-12-13T' + time + 'Z'))[0], allowed)
        self.assertFalse(ab.ready({'firstArm': 'B', 'arms': {}}, 'A', ab.timestamp('2026-12-13T14:00:00Z'))[0])

    def test_wrong_first_arm_is_refused_before_any_provider_work(self):
        ab.validate_order({'pair':11,'firstArm':'A'})
        ab.validate_order({'pair':12,'firstArm':'B'})
        for record in [{'pair':11,'firstArm':'B'},{'pair':12,'firstArm':'A'}]:
            with self.assertRaises(ValueError): ab.validate_order(record)

    def test_export_retains_attempts_and_null_cache_information(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            (folder / 'run.json').write_text(json.dumps({'turns': [{'pack': True, 'dispatched': True, 'endedAt': '2026-12-13T12:00:05Z', 'cacheReadTokens': None, 'cacheWriteTokens': 0}], 'total_micros': 17}))
            summary = {'folder': str(folder), 'endedAt': '2026-12-13T12:00:00Z'}
            record = {'firstArm': 'A', 'arms': {'A': {'summary': summary}}}
            self.assertFalse(ab.ready(record, 'B', ab.timestamp('2026-12-13T13:00:05Z'))[0])
            self.assertTrue(ab.ready(record, 'B', ab.timestamp('2026-12-13T13:00:06Z'))[0])
            turns = ab.load_run(summary)['turns']
            self.assertIsNone(turns[0]['cacheReadTokens'])
            self.assertEqual(turns[0]['cacheWriteTokens'], 0)

    def test_record_requires_matching_pack_and_actual_washout(self):
        for pack, start, valid in [('same', '13:00:11', True), ('other', '13:00:11', False), ('same', '13:00:10', False)]:
            arms = {'A': {'lastPackCallEndedAt': '2026-12-13T12:00:10Z', 'actualIdeaSha256': 'idea', 'packSha256': 'same'}, 'B': {'startedAt': '2026-12-13T' + start + 'Z', 'actualIdeaSha256': 'idea', 'packSha256': pack}}
            if valid:
                self.assertEqual(exporter.validate_pair(arms, 'A'), 3601)
            else:
                with self.assertRaises(ValueError): exporter.validate_pair(arms, 'A')

    def test_export_drops_future_private_turn_fields(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            folder = root / 'folder'
            folder.mkdir()
            run = {'turns': [{'model': 'synthetic/model', 'pack': True, 'dispatched': True, 'endedAt': '2026-12-13T12:00:00Z', 'cacheReadTokens': None, 'cacheWriteTokens': 0, 'prompt': 'private', 'stderr': 'private', 'environment': {'TOKEN': 'synthetic'}}], 'stages': [{'stage': 'writer:0', 'micros': 17}]}
            (folder / 'run.json').write_text(json.dumps(run))
            measure = root / 'measure'
            measure.write_text('#!/bin/sh\nprintf \'[]\\n\'\n')
            measure.chmod(0o700)
            exporter.MEASURE = measure
            summary = {'success': False, 'actualMicros': 17, 'folder': str(folder), 'startedAt': '2026-12-13T11:00:00Z', 'endedAt': '2026-12-13T12:00:01Z'}
            got = exporter.arm_record(1, 'A', 'plan', {'summary': summary, 'startedAt': summary['startedAt']})
            self.assertEqual(got['actualMicros'], 17)
            self.assertEqual(got['turns'][0]['cacheWriteTokens'], 0)
            self.assertIsNone(got['turns'][0]['cacheReadTokens'])
            self.assertNotIn('prompt', got['turns'][0])
            self.assertNotIn('stderr', got['turns'][0])
            self.assertNotIn('environment', got['turns'][0])

    def test_paid_includes_failed_runs_and_judge_receipts(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            run = root / 'pair-11-A/squad-prds/run/run.json'
            run.parent.mkdir(parents=True)
            run.write_text(json.dumps({'total_micros': 12, 'turns': [{'costMicros': 20}]}))
            receipt = root / 'quality-pair-1/writers-google-1-receipt.json'
            receipt.parent.mkdir()
            receipt.write_text(json.dumps({'costMicros': 5}))
            self.assertEqual(ab.paid(root), 25)


    def test_default_haiku_writer_and_attack_are_not_format_repairs(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary);folder=root/'run';folder.mkdir()
            measure=root/'measure';measure.write_text('#!/bin/sh\nprintf \'[]\\n\'\n');measure.chmod(0o700);exporter.MEASURE=measure
            summary={'folder':str(folder),'success':True,'actualMicros':2,'maxUsd':8,'startedAt':'2026-12-13T10:00:00Z','endedAt':'2026-12-13T10:01:00Z','roster':[{'nick':'haiku','model':'~anthropic/claude-haiku-latest'}]}
            run={'stages':[{'stage':'writer:0','micros':1},{'stage':'attack:0','micros':1}], 'turns':[{'model':'~anthropic/claude-haiku-latest','dispatched':True,'outcome':'complete','endedAt':summary['endedAt']} for _ in range(2)]}
            (folder/'run.json').write_text(json.dumps(run))
            got=exporter.arm_record(11,'A','plan',{'summary':summary,'startedAt':summary['startedAt']})
            self.assertEqual(got['repairs']['openrouterRepairOrFallbackModelCalls'],0)
            run['turns'].append(dict(run['turns'][0]));(folder/'run.json').write_text(json.dumps(run))
            got=exporter.arm_record(11,'A','plan',{'summary':summary,'startedAt':summary['startedAt']})
            self.assertEqual(got['repairs']['openrouterRepairOrFallbackModelCalls'],1)

    def test_fresh_repair_keeps_failed_attempt_costs_and_first_start(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary)
            measure=root/'measure';measure.write_text('#!/bin/sh\nprintf \'[]\\n\'\n');measure.chmod(0o700)
            exporter.MEASURE=measure
            summaries=[]
            for index,micros in enumerate([17,23]):
                folder=root/str(index);folder.mkdir();(folder/'idea.txt').write_text('same task')
                (folder/'run.json').write_text(json.dumps({'stages':[{'stage':'writer:0','micros':micros}], 'turns':[{'model':'synthetic/model','dispatched':True,'endedAt':f'2026-12-13T1{index}:01:00Z','outcome':'complete' if index else 'answer format not recognized'}]}))
                summaries.append({'folder':str(folder),'success':bool(index),'actualMicros':micros,'maxUsd':8,'startedAt':f'2026-12-13T1{index}:00:00Z','endedAt':f'2026-12-13T1{index}:01:00Z','routing':'mixed' if index else 'routed'})
            got=exporter.arm_record(11,'B','plan',{'summary':summaries[1],'startedAt':summaries[1]['startedAt'],'priorAttempts':[summaries[0]]})
            self.assertEqual(got['actualMicros'],40)
            self.assertEqual(got['stageMicros'],{'writers':40})
            self.assertEqual(got['startedAt'],summaries[0]['startedAt'])
            self.assertEqual(len(got['turns']),2)
            self.assertEqual(got['distinctAttempts'],2)
            self.assertFalse(got['attempts'][0]['pipelineComplete'])
            self.assertTrue(got['label'].startswith('mixed'))


class QualityGate(unittest.TestCase):
    def test_separate_calls_use_the_pairs_own_task_and_only_one_artifact_type(self):
        prompt = judge.prompt_for('unique review task', 'original source', 'writers', {'A': 'writer A', 'B': 'writer B'}, {'X': 'B', 'Y': 'A'})
        self.assertIn('unique review task', prompt)
        self.assertIn('X ARTIFACT\nwriter B', prompt)
        self.assertNotIn('habit', prompt)
        self.assertNotIn('final Ultimate', prompt)
        self.assertIn('Evaluate each alternative independently', prompt)

    def test_randomized_labels_are_reversed_and_reproducible(self):
        seen = set()
        for pair in range(1, 14):
            maps = judge.mappings(pair, judge.MODELS[0], 'writers')
            self.assertEqual(maps, judge.mappings(pair, judge.MODELS[0], 'writers'))
            self.assertEqual(maps[0]['X'], maps[1]['Y'])
            seen.add(maps[0]['X'])
        self.assertEqual(seen, {'A', 'B'})
        self.assertNotEqual(judge.MODELS[0].split('/')[0], judge.MODELS[1].split('/')[0])

    def test_agreement_uses_blind_mapping_and_score_derived_winner(self):
        receipts = []
        for model in judge.MODELS:
            for order, mapping in enumerate([{'X': 'A', 'Y': 'B'}, {'X': 'B', 'Y': 'A'}]):
                receipts.append({'stage': 'writers', 'model': model, 'mapping': mapping, 'verdict': {'X': 9 if order == 0 else 7, 'Y': 7 if order == 0 else 9, 'winner': 'Y'}})
        row = judge.summarize(receipts)[0]
        self.assertEqual(row['meanScores'], {'A': 9, 'B': 7})
        self.assertTrue(row['bothJudgesOrderAgreed'])
        self.assertTrue(row['judgeAgreement'])
        self.assertEqual(row['agreedWinner'], 'A')
        receipts[-1]['verdict'] = {'X': 9, 'Y': 7}
        self.assertFalse(judge.summarize(receipts)[0]['bothJudgesOrderAgreed'])

    def test_decimal_mean_tie_cannot_invent_judge_agreement(self):
        receipts = []
        for model, scores in zip(judge.MODELS, [[(8.8, 8.6), (8.5, 8.7)], [(8, 7), (8, 7)]]):
            for a, b in scores:
                receipts.append({'stage':'writers', 'model':model, 'mapping':{'X':'A', 'Y':'B'}, 'verdict':{'X':a, 'Y':b}})
        row = judge.summarize(receipts)[0]
        self.assertEqual(row['perJudgeMeanScores'][judge.MODELS[0]], {'A':8.65, 'B':8.65})
        self.assertFalse(row['judgeAgreement'])

    def test_writer_paths_exclude_intermediate_and_duplicate_combines(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            for name in ['run-gemini.prd.md', 'run-gpt.prd.md', 'run.prd.md', 'run-ultimate.prd.md', 'run-ultimate-v2.prd.md']:
                (folder / name).write_text(name)
            summary = {'folder': str(folder)}
            self.assertEqual([p.name for p in judge.artifact_paths(summary, 'writers')], ['run-gemini.prd.md', 'run-gpt.prd.md'])
            self.assertEqual(judge.artifact_paths(summary, 'ultimate')[0].name, 'run-ultimate-v2.prd.md')
            text = judge.artifact_text(judge.artifact_paths(summary, 'writers'), 'writers')
            self.assertIn('WRITER ALTERNATIVE 1', text)
            self.assertIn('END WRITER ALTERNATIVE 2', text)

    def test_json_with_extra_prose_is_recovered_without_paid_retry(self):
        self.assertEqual(judge.parse_verdict('{"X":8,"Y":7,"winner":"X"}\nExplanation.' )['X'], 8)


class PlanCliJudgeGate(unittest.TestCase):
    def test_cli_commands_are_read_only_and_gemini_uses_local_prompt_file(self):
        gemini = judge.cli_command('gemini', 'prompt.txt')
        self.assertIn('--skip-trust', gemini)
        self.assertEqual(gemini[gemini.index('--approval-mode') + 1], 'plan')
        self.assertEqual(gemini[gemini.index('-p') + 1], '@prompt.txt')
        codex = judge.cli_command('codex', 'prompt.txt')
        self.assertEqual(codex[codex.index('--sandbox') + 1], 'read-only')
        self.assertIn('model_reasoning_effort="low"', codex)
        self.assertIn('forced_login_method="chatgpt"', codex)
        self.assertIn('gpt-6.1-sol', codex)
        self.assertEqual(codex[-1], '-')

    def test_native_cli_json_extraction_is_separate_from_transport_events(self):
        text, usage = judge.cli_text('gemini', json.dumps({'response':'{"X":8,"Y":7}', 'stats':{'tokens':123}}))
        self.assertEqual(judge.parse_verdict(text), {'X':8,'Y':7})
        self.assertEqual(usage, {'tokens':123})
        stdout = '\n'.join(json.dumps(e) for e in [
            {'type':'thread.started','thread_id':'synthetic'},
            {'type':'item.completed','item':{'type':'agent_message','text':'{"X":7,"Y":9}'}},
            {'type':'turn.completed','usage':{'input_tokens':432}},
        ])
        text, usage = judge.cli_text('codex', stdout)
        self.assertEqual(judge.parse_verdict(text), {'X':7,'Y':9})
        self.assertEqual(usage, {'input_tokens':432})

    def test_judge_child_receives_no_api_billing_keys(self):
        with tempfile.TemporaryDirectory() as temporary:
            work = Path(temporary) / 'judge'
            result = subprocess.CompletedProcess([], 0, json.dumps({'response':'{"X":8,"Y":7}'}), '')
            with patch.dict(os.environ, {'OPENAI_API_KEY':'synthetic-openai-billing', 'GOOGLE_API_KEY':'synthetic-google-billing', 'OPENROUTER_API_KEY':'synthetic-router-billing'}), patch.object(judge, 'native_run', return_value=result) as run:
                verdict, _, _ = judge.run_cli('gemini', 'one stage only', work)
                self.assertEqual(verdict, {'X':8,'Y':7})
                call = run.call_args
                self.assertEqual(call.kwargs['cwd'], work)
                self.assertEqual((work/'prompt.txt').read_text(), 'one stage only')
                for key in ['OPENAI_API_KEY','GOOGLE_API_KEY','OPENROUTER_API_KEY']:
                    self.assertNotIn(key, call.kwargs['env'])

    def test_superseded_receipts_stay_in_the_paid_total(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            receipt = root/'quality-openrouter-superseded/quality-pair-1/old-receipt.json'
            receipt.parent.mkdir(parents=True)
            receipt.write_text(json.dumps({'costMicros':123}))
            self.assertEqual(ab.paid(root),123)


if __name__ == '__main__':
    unittest.main()
