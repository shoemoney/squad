"""Offline checks for the eight-image Linux candidate campaign."""
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

import check_linux_candidate_images as campaign


class LinuxCandidateImages(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name)
        self.archive = self.root / f"squad-cli-{campaign.TARGET}.tar.xz"
        self.archive.write_bytes(b"packaged bytes")
        self.checksum = hashlib.sha256(self.archive.read_bytes()).hexdigest()
        self.sidecar = self.archive.with_name(self.archive.name + ".sha256")
        self.sidecar.write_text(f"{self.checksum}  {self.archive.name}\n")
        self.inventory = self.root / "inventory.json"
        self.inventory.write_text('{"source_commit": "' + "f" * 40 + '"}')
        self.pins = self.root / "images.json"
        self.pins.write_text(json.dumps({
            name: repository + "@sha256:" + f"{index:064x}"
            for index, (name, (repository, _)) in enumerate(campaign.IMAGES.items(), 1)
        }))
        self.report = self.root / "report"
        self.args = ["campaign", "--artifacts-dir", str(self.root), "--inventory-pin", str(self.inventory),
                     "--images", str(self.pins), "--source-commit", "f" * 40, "--report", str(self.report)]

    def test_all_eight_named_rows_with_byte_and_source_identity(self):
        def image(label, ref, _bootstrap, staging, snapshot, inventory, source, _report):
            self.assertEqual(snapshot.sha256, self.checksum)
            self.assertEqual((staging / "artifacts" / self.archive.name).read_bytes(), self.archive.read_bytes())
            self.assertEqual((staging / "artifacts" / self.sidecar.name).read_bytes(), self.sidecar.read_bytes())
            self.assertEqual((staging / "input" / inventory).read_bytes(), self.inventory.read_bytes())
            self.assertTrue((staging / "input/scripts/release/verify_release.py").is_file())
            self.assertEqual(source, "f" * 40)
            return {"status": "PASS", "image": ref, "label": label}

        with patch.object(sys, "argv", self.args), patch.object(campaign, "run_image", side_effect=image):
            self.assertEqual(campaign.main(), 0)
        summary = json.loads((self.report / "summary.json").read_text())
        self.assertEqual(set(summary["rows"]), set(campaign.IMAGES))
        self.assertEqual(summary["archive_sha256_after"], self.checksum)
        self.assertEqual(summary["source_commit"], "f" * 40)

    def test_aborted_campaign_records_all_missing_cases_and_fails(self):
        with patch.object(sys, "argv", self.args), patch.object(campaign, "run_image", side_effect=OSError("no docker")):
            self.assertEqual(campaign.main(), 1)
        summary = json.loads((self.report / "summary.json").read_text())
        self.assertEqual(len(summary["rows"]), 8)
        self.assertEqual({row["status"] for row in summary["rows"].values()}, {"NOT_RUN"})
        self.assertEqual(summary["status"], "FAIL")

    def test_image_pins_require_every_image_and_digest(self):
        pins = json.loads(self.pins.read_text())
        for invalid in (dict(pins, alpine="alpine:latest"), {k: v for k, v in pins.items() if k != "alpine"}):
            with self.subTest(invalid=invalid):
                self.pins.write_text(json.dumps(invalid))
                with self.assertRaises(ValueError):
                    campaign.image_pins(self.pins)


if __name__ == "__main__":
    unittest.main()
