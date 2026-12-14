import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location("metrics", Path(__file__).with_name("cli-seat-combine-metrics.py"))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class CombineMetricsTests(unittest.TestCase):
    def test_numbered_top_level_sections_and_words_come_from_prd(self):
        prd = "## 1. First\nbody here\n### 1.1 Detail\nmore\n## 2. Second\nlast\n"
        self.assertEqual(module.metrics(prd), {"sections": 2, "prd_words": len(prd.split())})
        self.assertEqual(module.metrics("empty"), {"sections": 0, "prd_words": 1})
