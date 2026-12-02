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
    def test_egress_closed(self):
        with self.assertRaises(RuntimeError): validate([],set())
        with self.assertRaises(RuntimeError): validate([{"kind":"collector-ready"},{"address":"8.8.8.8","port":443}],set())
        self.assertEqual(validate([{"kind":"collector-ready"},{"address":"127.0.0.1","port":123}],{("127.0.0.1",123)}),[("127.0.0.1",123)])
    def test_inventory_visible_footer_only(self):
        self.assertEqual(visible_controls("Tab index · g globals · Esc close"),[{"key":"Tab"},{"key":"g"},{"key":"Escape"}])
    def test_matrix_does_not_claim_execution(self):
        rows=json.loads((Path(__file__).parent/"scenarios.json").read_text()); self.assertEqual(len(rows),10); self.assertFalse(any(r["implemented"] for r in rows.values()))
if __name__=="__main__": unittest.main()
