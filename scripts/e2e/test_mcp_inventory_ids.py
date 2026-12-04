"""All inventory rows count, including unquoted historical summary IDs."""
import unittest
from unittest.mock import patch
import inventory_mcp_data as inventory


class InventoryIds(unittest.TestCase):
    def test_duplicate_ids_fail_before_surface_filtering(self):
        for first, later in [
            ('data-migration-01', '`data-migration-01`'),
            ('data-session-rename', 'data-session-rename'),
            ('`mcp-output-code`', '`mcp-output-code`'),
            ('mcp-future.id', '`mcp-future.id`'),
        ]:
            text = f'| {first} | historical |\n| {later} | current |\n'
            with self.subTest(first=first, later=later), patch.object(inventory.DOCUMENT.__class__, 'read_text', return_value=text), patch.object(inventory, 'inventory', return_value={}):
                with self.assertRaisesRegex(AssertionError, 'duplicate'):
                    inventory.check()

    def test_regeneration_preserves_first_ids_and_is_idempotent(self):
        text = inventory.DOCUMENT.read_text()
        rendered = inventory.render(text)
        self.assertEqual(rendered, text)
        self.assertEqual(inventory.render(rendered), rendered)
        rows = inventory.inventory_rows(rendered)
        identifiers = [identifier for identifier, _, _ in rows]
        for original, contract in inventory.LATER_DUPLICATE_IDS.items():
            self.assertEqual(identifiers.count(original), 1)
            self.assertEqual(identifiers.count(contract), 1)
            self.assertLess(identifiers.index(original), identifiers.index(contract))

    def test_missing_renamed_contract_cannot_silently_drop_coverage(self):
        text = inventory.DOCUMENT.read_text()
        for identifier in inventory.LATER_DUPLICATE_IDS.values():
            without = '\n'.join(line for line in text.splitlines() if not line.startswith(f'| `{identifier}` |'))
            with self.subTest(identifier=identifier), patch.object(inventory.DOCUMENT.__class__, 'read_text', return_value=without), patch.object(inventory, 'inventory', return_value={}):
                with self.assertRaisesRegex(AssertionError, 'no inventory row'):
                    inventory.check()

    def test_collector_rejects_duplicates_before_coverage_filtering(self):
        import mcp_data
        table = '| data-session-rename | history |\n| `data-session-rename` | source | proof |\n'
        with patch.object(mcp_data.Path, 'read_text', return_value=table), patch.object(mcp_data, 'RESULTS', {}):
            with self.assertRaisesRegex(AssertionError, 'duplicate'):
                mcp_data.inventory_results()
            self.assertEqual(mcp_data.RESULTS, {})

    def test_contract_rows_keep_original_evidence_and_failures(self):
        import contextlib
        import io
        import mcp_data
        for original, contract in inventory.LATER_DUPLICATE_IDS.items():
            self.assertEqual(mcp_data.ALIASES[contract], [original])
            for status in ('PASS', 'FAIL'):
                results = {original: {'status': status}}
                table = f'| `{contract}` | source | contract | original evidence |\n'
                with self.subTest(identifier=contract, status=status), patch.object(mcp_data.Path, 'read_text', return_value=table), patch.object(mcp_data, 'RESULTS', results), patch.object(mcp_data, 'OUTPUT_PROOFS', {}), contextlib.redirect_stdout(io.StringIO()):
                    mcp_data.inventory_results()
                self.assertEqual(results[contract]['status'], status)
                self.assertEqual(results[contract]['evidence'], [original])


if __name__ == '__main__':
    unittest.main()
