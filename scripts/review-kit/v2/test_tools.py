import json, tempfile, threading, unittest, sqlite3
from contextlib import closing
from pathlib import Path
from core import Journal, States, Segments, acknowledge, help_contract, visible_controls
from transcript import persist
from egress import validate
from unittest.mock import patch
import mac_capture

class Tools(unittest.TestCase):
    def test_serialized_clock(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/"events"; j=Journal(p)
            threads=[threading.Thread(target=lambda:[j.emit("test") for _ in range(100)]) for _ in range(4)]
            [t.start() for t in threads]; [t.join() for t in threads]; j.close()
            rows=[json.loads(l) for l in p.read_text().splitlines()]
            self.assertEqual(len(rows),400); self.assertEqual([r["t_ns"] for r in rows],sorted(r["t_ns"] for r in rows))
    def test_state_not_screen(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/"state"; p.write_text(json.dumps({"state":{"id":"decision.ready"}})+"\n")
            self.assertEqual(States(p).wait("decision.ready")["state"]["id"],"decision.ready")
            with self.assertRaises(TimeoutError): States(p).wait("absent",.01)
    def test_respawn_segments(self):
        with tempfile.TemporaryDirectory() as d:
            j=Journal(Path(d)/"events"); calls=[]; s=Segments(j,d,lambda *args:calls.append(args))
            self.assertNotEqual(s.attach("pane","record.py","python3"),s.attach("pane","record.py","python3")); self.assertEqual(len(calls),2); j.close()
    def test_contract_detects_inert_key(self):
        rows=help_contract(lambda k:None,lambda:{"topic":"x"},[{"key":"Tab"}],lambda:{"id":"origin"})
        self.assertFalse(rows[0]["passed"])
    def test_exact_persistence(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/"fixture.db"; self.assertEqual(persist(p)["bytes"],65536)
            with closing(sqlite3.connect(p)) as db: body=db.execute("select body from transcript_fixture").fetchone()[0]
            self.assertEqual(len(body),65536); self.assertEqual(body.count(b"SCROLL-"),1024)
    def test_body_ack(self):
        state=[0]; self.assertGreaterEqual(acknowledge(lambda k:state.__setitem__(0,1),lambda:state[0],"Down"),0)
        with self.assertRaises(TimeoutError): acknowledge(lambda k:None,lambda:0,"Down",.001)
    def test_capture_fails_without_permission(self):
        with patch.object(mac_capture,"permission",side_effect=PermissionError("missing")),patch.object(mac_capture.subprocess,"run") as run:
            with self.assertRaises(PermissionError): mac_capture.capture(1,"out.png")
            run.assert_not_called()
    def test_native_launch_failure_closes_only_owned_title(self):
        with patch.object(mac_capture.subprocess,"check_output",side_effect=TimeoutError("launch")),patch.object(mac_capture.subprocess,"run") as cleanup:
            with self.assertRaisesRegex(TimeoutError,"launch"): mac_capture.launch("true",80,24)
            script=cleanup.call_args.args[0][2]
            self.assertIn("Squad review kit ",script)
            self.assertIn("custom title",script)
            self.assertNotIn("front window",script)
    def test_egress_closed(self):
        with self.assertRaises(RuntimeError): validate([],set())
        with self.assertRaises(RuntimeError): validate([{"kind":"collector-ready"},{"address":"8.8.8.8","port":443}],set())
        self.assertEqual(validate([{"kind":"collector-ready"},{"address":"127.0.0.1","port":123}],{("127.0.0.1",123)}),[("127.0.0.1",123)])
    def test_inventory_visible_footer_only(self):
        self.assertEqual(visible_controls("Tab index · g globals · Esc close"),[{"key":"Tab"},{"key":"g"},{"key":"Escape"}])
    def test_key_matrix_waits_for_asynchronous_exit_receipt(self):
        import journeys
        with tempfile.TemporaryDirectory() as d:
            class Run:
                out=Path(d)
                def shot(self,label): return {"id":"wizard.start"}
                def send(self,*args,**kwargs):
                    threading.Timer(.05,lambda:(self.out/"exit-code").write_text("0")).start()
                    return {"id":"wizard.start"}
            with patch.object(journeys,"prepare"):
                row=journeys.matrix_case(Run(),"root","q")
            self.assertTrue(row["exited"])
            self.assertEqual(json.loads((Path(d)/"key-result.json").read_text())["exited"],True)
    def test_missing_fixture_is_reported_as_failure(self):
        from journeys import Suite
        with tempfile.TemporaryDirectory() as d:
            with patch.dict("os.environ", {"SQUAD_REVIEW_CAPTURE":"rasterised"}):
                suite=Suite(Path(__file__),Path(d)/"run")
            suite.execute("missing-fixture",(80,24),"happy",lambda run:None)
            self.assertEqual(suite.rows[0]["result"],"kit-error")
            self.assertEqual(json.loads((suite.out/"summary.json").read_text())["kit_errors"],1)
    def test_raster_is_explicitly_labelled(self):
        from harness import raster
        from PIL import Image
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/"frame.png";raster("hello",path,80,24)
            with Image.open(path) as im:
                self.assertEqual(im.size,(720,480))
                self.assertGreater(len(set(im.crop((0,0,720,24)).getdata())),1)
    def test_every_matrix_entry_has_an_executable(self):
        rows=json.loads((Path(__file__).parent/"scenarios.json").read_text()); self.assertEqual(len(rows),10); self.assertTrue(all(r["implemented"] for r in rows.values()))
        from journeys import SCENARIOS
        self.assertTrue(set(rows).issubset(SCENARIOS))
        self.assertTrue(all(callable(SCENARIOS[name][1]) for name in rows))
    def test_post_init_fault_rejects_success_and_records_failure_status(self):
        import journeys
        for status in (0, 101):
            with tempfile.TemporaryDirectory() as d:
                class Run:
                    out=Path(d)
                    env={}
                    def launch(self): (self.out/'exit-code').write_text(str(status))
                    def shot(self,label): pass
                    def restore(self): pass
                if status==0:
                    with self.assertRaisesRegex(journeys.AppDefect, 'unexpectedly exited successfully'):
                        journeys.lifecycle(Run(), 'error-after-init')
                else:
                    journeys.lifecycle(Run(), 'error-after-init')
                    receipt=json.loads((Path(d)/'lifecycle.json').read_text())
                    self.assertEqual(receipt, {'kind':'error-after-init','exit_code':101})

    def test_fixture_startup_timeout_reaps_process_and_closes_log(self):
        from harness import Fixture
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); binary=root/'silent-fixture'
            binary.write_text('#!/usr/bin/env python3\nimport time\ntime.sleep(60)\n')
            binary.chmod(0o700)
            fixture=Fixture.__new__(Fixture)
            with patch('harness.time.monotonic', side_effect=(0,20)):
                with self.assertRaisesRegex(TimeoutError, 'Fixture startup'):
                    fixture.__init__(binary,root)
            self.assertIsNotNone(fixture.proc.poll())
            self.assertTrue(fixture.log.closed)
            fixture.close()  # Cleanup remains safe if invoked again.

    def test_fixture_spawn_failure_closes_open_log(self):
        from harness import Fixture
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); binary=root/'fixture'; binary.touch()
            fixture=Fixture.__new__(Fixture)
            with patch('harness.sp.Popen',side_effect=OSError('spawn failed')):
                with self.assertRaisesRegex(OSError,'spawn failed'):
                    fixture.__init__(binary,root)
            self.assertTrue(fixture.log.closed)
            self.assertIsNone(fixture.proc)

    def test_run_constructor_failure_closes_owned_server_fixture_and_journal(self):
        from harness import Run
        from unittest.mock import Mock
        with tempfile.TemporaryDirectory() as d:
            owned={'server':False}; calls=[]
            fixture=Mock(env={})
            def tm(run,*args):
                calls.append(args)
                if args[0]=='new-session': owned['server']=True
                elif args[0]=='set-option': raise RuntimeError('configuration failed')
                elif args[0]=='kill-server': owned['server']=False
                return ''
            run=Run.__new__(Run)
            with patch('harness.Fixture',return_value=fixture), patch.object(Run,'tm',tm):
                with self.assertRaisesRegex(RuntimeError,'configuration failed'):
                    run.__init__(Path(d)/'squad',Path(d)/'run',(80,24))
            self.assertIn(('kill-server',),calls)
            self.assertFalse(owned['server'])
            fixture.close.assert_called_once()
            self.assertTrue(run.journal.file.closed)

if __name__=="__main__": unittest.main()
