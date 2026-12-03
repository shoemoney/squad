"""Mode review fixtures must keep schema identities and replace only prose."""
import json
import unittest
from provider import fixture_reply, review_prose


def content(data):
    return ''.join(json.loads(line[6:])['choices'][0]['delta'].get('content', '')
                   for line in data.decode().splitlines()
                   if line.startswith('data: ') and line != 'data: [DONE]')


class ProseTests(unittest.TestCase):
    def test_structured_contract_remains_valid_and_keeps_references(self):
        value = {'nodeId': 'M1.P1.L1', 'sourceRefs': ['A:a'],
                 'ourBatna': 'PRIVATE_BATNA_42', 'ourLimit': 'PRIVATE_LIMIT_17',
                 'message': 'TABLE_2_ONLY round 3', 'enabled': True, 'missing': None}
        result = json.loads(content(review_prose(fixture_reply(json.dumps(value)))))
        self.assertEqual(result['nodeId'], value['nodeId'])
        self.assertEqual(result['sourceRefs'], value['sourceRefs'])
        self.assertIs(result['enabled'], True)
        self.assertIsNone(result['missing'])
        self.assertEqual(result['ourLimit'], '120')
        self.assertIn('supplier', result['ourBatna'])
        self.assertIn('delivery', result['message'])
        self.assertNotIn('PRIVATE_', json.dumps(result))
        self.assertNotIn('TABLE_', json.dumps(result))

    def test_plain_entries_and_turns_are_readable_deliverables(self):
        for token in ['SOURCE_fixture/member1', 'CURRENT_TURN_fixture/member0']:
            text = content(review_prose(fixture_reply(token)))
            self.assertGreater(len(text.split()), 15)
            self.assertNotIn('fixture/', text)
            self.assertNotIn(token, text)

    def test_unrelated_prose_is_unchanged(self):
        text = 'Literal evidence: SOURCE_example must remain quoted.'
        self.assertEqual(content(review_prose(fixture_reply(text))), text)


if __name__ == '__main__':
    unittest.main()
