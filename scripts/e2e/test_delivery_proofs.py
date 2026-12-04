"""Missing delivery fields must never earn per-transport release observations."""
import copy
import unittest
from unittest.mock import patch
import mcp_data as m

class DeliveryProofs(unittest.TestCase):
    def test_missing_fields_never_pass(self):
        identifier = "019a0000-0000-7000-8000-000000000001"
        examples = [
            {"code":"RESPONSE_TRUNCATED","truncated":True,"result_id":identifier,"total_bytes":200000,
             "expires_in_seconds":300,"encoding":"utf-8-json","next_call":{"name":"squad_result_read","arguments":{"result_id":identifier,"offset":0}}},
            {"result_id":identifier,"offset":0,"data":"hello","next_offset":5,"total_bytes":5,"done":True,"encoding":"utf-8-json","next_call":None},
            {"code":"FREE_QUOTA_EXHAUSTED","reset_at":"2030-01-01T00:00:00Z","paid_continuation":False,
             "options":[{"action":"wait_until","at":"2030-01-01T00:00:00Z"},{"action":"cancel","tool":"squad_contest_cancel"}]},
        ]
        examples.append({"report_path":"/fixture/report.md", "result_recovery":{
            "durable_mcp":False,"task_retention_seconds":300,"report_path":"/fixture/report.md",
            "instructions":"Save this complete answer; cannot be fetched through MCP after task expiry or server restart. MCP-only clients need their own saved copy. Repeating a review starts new potentially paid work and needs fresh authorization."}})
        for transport in ("stdio", "http"):
            for payload in examples:
                observed = []
                with patch.object(m, "output_proof", side_effect=lambda field: observed.append(field)):
                    m.validate_delivery(payload)
                self.assertTrue(observed)
                for field in payload:
                    broken = copy.deepcopy(payload)
                    del broken[field]
                    observed = []
                    with patch.object(m, "output_proof", side_effect=lambda field: observed.append(field)):
                        try:
                            m.validate_delivery(broken)
                        except (AssertionError, KeyError, TypeError):
                            continue
                    self.assertNotIn(field, observed, (transport, field))

    def test_each_field_requires_both_transports(self):
        for identifier in ("mcp-output-encoding", "mcp-input-readresultargs-offset"):
            results = {"mcp-stdio-result-read":{"status":"PASS"}, "mcp-http-result-read":{"status":"PASS"},
                       "mcp-existing-binary-suite":{"status":"PASS"}}
            table = f"| `{identifier}` | source:1 | contract | old aggregate suite |\n"
            with patch.object(m.Path,"read_text",return_value=table), patch.object(m,"RESULTS",results), patch.object(m,"OUTPUT_PROOFS",{identifier:{"mcp-stdio-result-read"}}):
                m.inventory_results()
            self.assertEqual(results[identifier]["status"],"FAIL")
            results.pop(identifier)
            with patch.object(m.Path,"read_text",return_value=table), patch.object(m,"RESULTS",results), patch.object(m,"OUTPUT_PROOFS",{}), patch.dict(m.ALIASES,{identifier:["mcp-existing-binary-suite"]}):
                m.inventory_results()
            self.assertEqual(results[identifier]["status"],"FAIL")

    def test_inventory_claim_names_the_selected_gate(self):
        from pathlib import Path
        text = (Path(__file__).resolve().parents[2] / "docs/e2e/validation-mcp-data.md").read_text()
        self.assertIn("Selected delivery fields and reader arguments require passing observations on both stdio and HTTP", text)
        self.assertNotIn("shared fields require passing observations on both stdio and HTTP", text)

    def test_no_aggregate_suite_alias(self):
        import inspect
        self.assertNotIn("NEW_DELIVERY_ROWS", inspect.getsource(m.inventory_results))

if __name__ == "__main__":
    unittest.main()
