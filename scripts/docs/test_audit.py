import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

def module(name,filename):
    spec=importlib.util.spec_from_file_location(name,Path(__file__).with_name(filename))
    m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m);return m

class Audit(unittest.TestCase):
    def test_help_flag_binding(self):
        m=module('claims','audit-claims.py')
        index={'':{'text':'--data-dir <path>','children':['sessions'],'flags':['--data-dir']},'sessions':{'text':'','children':['delete'],'flags':['--data-dir']},'sessions delete':{'text':'--yes','children':[],'flags':['--data-dir','--yes']}}
        self.assertEqual(m.check(['--data-dir','/tmp/example','sessions','delete','abcd1234','--yes'],index),('sessions delete',[]))
        self.assertEqual(m.check(['sessions','delete','abcd1234','--missing'],index)[1],['--missing'])
    def test_source_lock_changes_with_code(self):
        m=module('lock','check-source-lock.py')
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder);(root/'crates').mkdir();source=root/'crates/demo.rs';source.write_text('fn a() {}')
            with patch.object(m,'ROOT',root),patch.object(m.subprocess,'check_output',return_value='crates/demo.rs\n'):
                first,count=m.digest();source.write_text('fn b() {}');second,_=m.digest()
                self.assertEqual(count,1);self.assertNotEqual(first,second)
if __name__=='__main__':unittest.main()
