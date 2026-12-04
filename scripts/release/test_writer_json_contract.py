import asyncio
import importlib.util
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

E2E=Path(__file__).resolve().parents[1]/'e2e'
sys.path.insert(0,str(E2E))
spec=importlib.util.spec_from_file_location('writer_contract_module',E2E/'mcp_data.py')
m=importlib.util.module_from_spec(spec);sys.modules[spec.name]=m;spec.loader.exec_module(m)

class WriterOutput(unittest.TestCase):
    def run_contract(self,prose=False,stderr=False,downgrade=False,json_advisory=False):
        class Provider:
            async def __aenter__(self):return self
            async def __aexit__(self,*args):pass
        async def cli(home,provider,*args):
            marker=home/'room/writer-version.json'
            marker.parent.mkdir(exist_ok=True)
            if not marker.exists():
                marker.write_text(json.dumps({'version':'1.0.0'}));marker.chmod(0o600)
            if args[0]=='-r':
                if downgrade:marker.write_text(json.dumps({'version':'1.0.0'}))
                out='{"event":"reply"}\n{"event":"complete"}\n'
                return 0,out+('writer advisory\n' if prose else '')+('{"warning":"written by Squad 9.0.0"}\n' if json_advisory else ''),'writer advisory' if stderr else ''
            if args==('sessions','--json'):return 0,'{"sessions":[{"id":"saved"}]}',''
            if args==('sessions',):return 0,'written by Squad 9.0.0',''
            return 0,'{}',''
        with patch.object(m,'Provider',Provider),patch.object(m,'cli',cli):asyncio.run(m.writer_marker_case())

    def test_valid_stream_records_are_clean_json_and_keep_highest_marker(self):self.run_contract()
    def test_prose_in_stream_is_rejected(self):
        with self.assertRaises((AssertionError,json.JSONDecodeError)):self.run_contract(prose=True)
    def test_stderr_advisory_is_rejected_for_machine_output(self):
        with self.assertRaises(AssertionError):self.run_contract(stderr=True)
    def test_structured_advisory_is_rejected_for_machine_output(self):
        with self.assertRaisesRegex(AssertionError,'human output only'):self.run_contract(json_advisory=True)
    def test_highest_marker_cannot_be_overwritten(self):
        with self.assertRaises(AssertionError):self.run_contract(downgrade=True)

if __name__=='__main__':unittest.main()
