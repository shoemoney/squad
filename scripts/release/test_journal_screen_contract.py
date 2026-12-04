"""Privacy failures must be detected for fragments, not just complete strings."""
import tempfile
import unittest
from pathlib import Path
from journal_screen_contract import SENTINELS, required_screens, scan

class ScreenPrivacyContract(unittest.TestCase):
    def test_every_six_byte_fragment_is_rejected_in_either_journal(self):
        with tempfile.TemporaryDirectory() as directory:
            files=[Path(directory)/name for name in ('states.jsonl','frames.jsonl')]
            for file in files:file.write_bytes(b'{"safe":true}\n')
            for file in files:
                for kind,text in SENTINELS.items():
                    for offset in range(len(text)-5):
                        with self.subTest(file=file.name,kind=kind,offset=offset):
                            file.write_bytes(text[offset:offset+6].encode())
                            with self.assertRaisesRegex(AssertionError,'six-character'):
                                scan(files)
                            file.write_bytes(b'{"safe":true}\n')
            scan(files)

    def test_five_character_overlap_is_not_the_six_character_contract(self):
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory)/'states.jsonl'
            for text in SENTINELS.values():
                path.write_text(text[:5]);scan([path])

    def test_missing_journal_is_not_a_pass(self):
        with self.assertRaises(FileNotFoundError):scan([Path('/absent-squad-journal-probe')])

    def test_new_setup_producer_enters_required_set(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            tui=root/'crates/squad-tui/src/review_state.rs';tui.parent.mkdir(parents=True)
            tui.write_text('("new.screen", None)\nfn closed_mode(x: &str) { "not.a.screen" }')
            cli=root/'crates/squad-cli/src';(cli/'wizard').mkdir(parents=True)
            (cli/'wizard.rs').write_text('review_state::observe_setup("setup.new", 0);')
            for name in ('setup_destination.rs','unavailable.rs'):(cli/'wizard'/name).write_text('')
            found=required_screens(root)
            self.assertIn('new.screen',found);self.assertIn('setup.new',found)
            self.assertNotIn('not.a.screen',found)

if __name__=='__main__':unittest.main()
