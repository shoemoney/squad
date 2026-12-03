"""Shell entry points under system PATH; no provider or host configuration."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
STOCK = '/usr/bin:/bin:/usr/sbin:/sbin'


class StockDemoTests(unittest.TestCase):
    def test_stock_help(self):
        with tempfile.TemporaryDirectory(prefix='squad-demo-stock-') as tmp:
            for name in ('preflight.sh', 'prepare-session.sh'):
                result = subprocess.run(['/bin/bash', str(HERE / name), '--help'],
                    env={'HOME': tmp, 'PATH': STOCK, 'TERM': 'xterm-256color'}, cwd=tmp,
                    capture_output=True, text=True, timeout=15)
                self.assertNotIn('Traceback', result.stderr)
                if result.returncode:
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn('Missing python3', result.stderr)
                else:
                    self.assertIn('usage:', result.stdout)

    def test_offline_preparation_missing_tmux_creates_nothing(self):
        with tempfile.TemporaryDirectory(prefix='squad-demo-missing-tmux-') as tmp:
            output = Path(tmp) / 'prepared'
            tools = Path(tmp) / 'tools'
            tools.mkdir()
            for name in ('python3', 'dirname', 'bash'):
                path = shutil.which(name, path=STOCK)
                if path:
                    (tools / name).symlink_to(path)
            result = subprocess.run(['/bin/bash', str(HERE / 'prepare-session.sh'),
                '--binary', shutil.which('true', path=STOCK), '--output', str(output)],
                env={'HOME': tmp, 'PATH': str(tools), 'TERM': 'xterm-256color'}, cwd=tmp,
                capture_output=True, text=True, timeout=15)
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertTrue(any(message in result.stderr for message in
                ('Missing tmux', 'Missing python3', 'Python 3.9')), result.stderr)
            self.assertFalse(output.exists())
            self.assertNotIn('Traceback', result.stderr)

    def test_no_python_diagnosed_before_work(self):
        with tempfile.TemporaryDirectory(prefix='squad-demo-no-python-') as tmp:
            tools = Path(tmp) / 'bin'
            tools.mkdir()
            for name in ('bash', 'dirname'):
                (tools / name).symlink_to(shutil.which(name, path=STOCK))
            for name in ('preflight.sh', 'prepare-session.sh'):
                result = subprocess.run(['/bin/bash', str(HERE / name)],
                    env={'HOME': tmp, 'PATH': str(tools)}, cwd=tmp,
                    capture_output=True, text=True, timeout=15)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn('Missing python3', result.stderr)
                self.assertIn('brew install python', result.stderr)
                self.assertNotIn('command not found', result.stderr)


if __name__ == '__main__':
    unittest.main()
