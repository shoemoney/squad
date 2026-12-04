"""Pinned billing fields earn proof only from valid observed wire values."""
import copy
import unittest
from unittest.mock import patch
import mcp_data as m

class BillingNotices(unittest.TestCase):
    def test_retained_notice_fields_are_observed(self):
        notice={"code":"BILLING_COST_CORRECTED","text":"Receipt corrected","eventId":"019a0000-0000-7000-8000-000000000001","acceptedAt":"2030-01-01T00:00:00Z"}
        observed=[]
        with patch.object(m,"output_proof",side_effect=lambda field,*args:observed.append(field)):
            m.validate_output({"billingNotices":[notice]},m.Path('.'))
        self.assertTrue({"billingNotices","eventId","acceptedAt"}<=set(observed))
        for field in notice:
            broken=copy.deepcopy(notice);del broken[field]
            with self.assertRaises((AssertionError,KeyError,TypeError)):
                m.validate_output({"billingNotices":[broken]},m.Path('.'))

    def test_invalid_array_and_unlisted_schema_fail(self):
        for value in [None,{},"billing"]:
            with self.assertRaises(AssertionError):m.validate_output({"billingNotices":value},m.Path('.'))
        with patch.object(m,"INVENTORY_TEXT","| other |"):
            with self.assertRaisesRegex(AssertionError,"unlisted structured output field"):
                m.validate_output({"billingNotices":[]},m.Path('.'))

    def test_one_transport_cannot_prove_billing_fields(self):
        identifier="mcp-output-billingnotices"
        results={"mcp-stdio-billing-notices":{"status":"PASS"},"mcp-http-billing-notices":{"status":"PASS"}}
        table=f"| `{identifier}` | source | contract | real observations |\n"
        with patch.object(m.Path,"read_text",return_value=table),patch.object(m,"RESULTS",results),patch.object(m,"OUTPUT_PROOFS",{identifier:{"mcp-stdio-billing-notices"}}):
            m.inventory_results()
        self.assertEqual(results[identifier]["status"],"FAIL")
