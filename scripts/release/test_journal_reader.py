"""Relaunching a create-new journal must not reuse an earlier read offset."""
import sys,tempfile,types,unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'scripts/review-kit/v2'))
import modes_a,modes_c
class JournalReader(unittest.TestCase):
    def test_relaunch_retains_old_file_and_reads_new_file_from_zero(self):
        for module in (modes_a,modes_c):
            with self.subTest(module=module.__name__),tempfile.TemporaryDirectory() as d:
                root=Path(d);(root/'state.jsonl').write_text('old journal record\n')
                r=module.Journey.__new__(module.Journey)
                r.out=root;r.offset=900;r.state={'id':'old'};r.args=types.SimpleNamespace(binary='/bin/true')
                r.provider=types.SimpleNamespace(exports={});r.tm=lambda *args:''
                r.segments=types.SimpleNamespace(attach=lambda *args:None)
                r.journal=types.SimpleNamespace(emit=lambda *args,**kwargs:None)
                r.launch(True)
                self.assertEqual(r.offset,0)
                self.assertEqual(len(list(root.glob('state-*.jsonl'))),1)
                (root/'state.jsonl').write_text('{"state":{"id":"room.ready"}}\n')
                self.assertEqual(r.observe()['id'],'room.ready')
if __name__=='__main__':unittest.main()
