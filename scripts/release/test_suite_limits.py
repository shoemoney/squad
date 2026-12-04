import unittest
from suite_limits import SUITE_WALL_SECONDS, TUI_LAUNCH_SECONDS
import verify_release as verify
from pathlib import Path

class SuiteBudgets(unittest.TestCase):
    def test_controller_allows_full_launch_budget_and_cleanup(self):
        self.assertEqual(set(SUITE_WALL_SECONDS), set(verify.SUITES))
        self.assertGreaterEqual(SUITE_WALL_SECONDS['tui'], TUI_LAUNCH_SECONDS + 600)
        self.assertTrue(all(type(n) is int and n > 0 for n in SUITE_WALL_SECONDS.values()))

    def test_budget_exhaustion_cannot_become_a_development_pass(self):
        policy={'row':{'execution':'development','shipping_counterpart':'visible'}}
        shipping={'features':{'row':{'status':'NEEDS_DEV_BUILD'},'visible':{'status':'PASS'}}}
        for minutes in (24, TUI_LAUNCH_SECONDS//60):
            with self.subTest(minutes=minutes):
                observed={'features':{'row':{'status':'FAIL'}},'journeys':[{'journey':'case','feature_ids':['row'],'error':f'{minutes} minute suite launch budget exhausted'}]}
                result=verify.merge_development(shipping,observed,['row'],Path('/dev'),'sha','1'*40,policy)
                self.assertEqual(result['features']['row']['status'],'NOT_RUN')
                self.assertEqual(verify.normalize(result,policy)['status'],'FAIL')

if __name__=='__main__':unittest.main()
