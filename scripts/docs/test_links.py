import importlib.util
from pathlib import Path
import unittest
spec=importlib.util.spec_from_file_location("links",Path(__file__).with_name("check-links.py"))
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
class Links(unittest.TestCase):
    def test_headings_duplicates_ids(self):
        anchors,_=m.parse('# 🚀 Start\n# 🚀 Start\n<a id="explicit"></a>\nHeading\n=======')
        self.assertTrue({'-start','-start-1','explicit','heading'} <= anchors)
    def test_code_is_not_links(self):
        _,links=m.parse('```py\nCASES[name](room)\n```\n`CASES[name](room)`\nCASES\\[name\\](room)')
        self.assertEqual(links,[])
    def test_markdown_reference_html_and_balanced_paths(self):
        _,links=m.parse('[read](file.md#anchor) ![image](a(b).png) [ref][r]\n[r]: other.md\n<img src="a.png"><source srcset="b.png 1x, c.png 2x">')
        self.assertEqual(set(links),{'file.md#anchor','a(b).png','other.md','a.png','b.png','c.png'})
    def test_missing_internal_anchor_causes_failure(self):
        import tempfile, sys
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            (root/'a.md').write_text('[bad](b.md#absent)')
            (root/'b.md').write_text('# Present')
            with patch.object(m,'ROOT',root), patch.object(m.subprocess,'check_output',return_value='a.md\nb.md\n'), patch.object(sys,'argv',['check-links.py']):
                with self.assertRaises(SystemExit) as error:m.main()
                self.assertTrue(error.exception.code)
    def test_bare_url_and_code_example(self):
        _,links=m.parse('See https://example.org/page. `https://example.org/code`')
        self.assertEqual(links,['https://example.org/page'])
    def test_private_example_not_requested(self):
        self.assertEqual(m.probe('http://127.0.0.1:9999/')['result'],'unchecked')
if __name__=='__main__':unittest.main()
