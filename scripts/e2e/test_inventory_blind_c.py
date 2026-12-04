import unittest
import inventory

class SafeChoiceInventory(unittest.TestCase):
    def test_recommended_keep_remains_in_inventory(self):
        rows = {row["id"]: row for row in inventory.derive()}
        self.assertIn("tui.session-picker.delete-choice.keep", rows)

if __name__ == "__main__":
    unittest.main()
