"""Check fault isolation without a model, key, or provider process."""
import io
import json
from types import SimpleNamespace
import unittest
from unittest.mock import patch
from modes_b import Journey
from modes_b_provider import ModeProvider
from provider import fixture_reply

class Handler:
    def __init__(self,model,stream=True):
        body=json.dumps(dict(model=model,stream=stream)).encode()
        self.rfile=io.BytesIO(body);self.wfile=io.BytesIO()
        self.headers={'Content-Length':str(len(body))};self.path='/api/v1/chat/completions';self.command='POST'
        self.status=None;self.response_headers={}
    def send_response(self,status):self.status=status
    def send_header(self,key,value):self.response_headers[key]=value
    def end_headers(self):pass

class FaultTests(unittest.TestCase):
    def provider(self):
        def init(owner,*args):
            class Original:
                @staticmethod
                def reply(handler):handler.original=True
            owner.server=SimpleNamespace(RequestHandlerClass=Original)
            owner.requests=[];owner.backend=12345
        with patch('modes_b_provider.Provider.__init__',init):
            return ModeProvider(None,None)
    def test_rate_limit_only_affects_selected_member_and_declares_retry(self):
        provider=self.provider();provider.fault='rate'
        handler=Handler('fixture/member0')
        provider.server.RequestHandlerClass.reply(handler)
        self.assertEqual(handler.status,429)
        self.assertEqual(handler.response_headers['Retry-After'],'1')
        self.assertEqual(json.loads(handler.wfile.getvalue())['error']['code'],429)
        self.assertEqual(provider.requests[0]['model'],'fixture/member0')
        health=Handler('fixture/member0',False)
        provider.server.RequestHandlerClass.reply(health)
        self.assertTrue(health.original)
    def test_bad_format_is_streamed_and_healthy_peers_keep_their_contract(self):
        provider=self.provider();provider.fault='format'
        broken=Handler('fixture/member0');provider.server.RequestHandlerClass.reply(broken)
        self.assertEqual(broken.status,200)
        self.assertIn(b'Malformed member response',broken.wfile.getvalue())
        self.assertIn(b'[DONE]',broken.wfile.getvalue())
        healthy_data=fixture_reply('{"choices":[{"pairId":"P1","winner":"A","reason":"Impact"}]}')
        response=SimpleNamespace(status=200,read=lambda:healthy_data)
        with patch('modes_b_provider.http.client.HTTPConnection') as connection:
            connection.return_value.getresponse.return_value=response
            healthy=Handler('fixture/member1');provider.server.RequestHandlerClass.reply(healthy)
        self.assertEqual(healthy.wfile.getvalue(),healthy_data)
        self.assertEqual(healthy.status,200)
        self.assertNotIn('fault',provider.requests[-1])
    def test_initial_identity_sentinels_become_readable_plans(self):
        provider=self.provider()
        response=SimpleNamespace(status=200,read=lambda:fixture_reply('SOURCE_fixture/member1'))
        with patch('modes_b_provider.http.client.HTTPConnection') as connection:
            connection.return_value.getresponse.return_value=response
            healthy=Handler('fixture/member1');provider.server.RequestHandlerClass.reply(healthy)
        self.assertNotIn(b'SOURCE_',healthy.wfile.getvalue())
        self.assertIn(b'Authenticate requests',healthy.wfile.getvalue())

class StateJourneyTests(unittest.TestCase):
    def test_census_pause_is_answered_once_even_while_the_old_screen_remains(self):
        class Paused:
            count=0
            sent=[]
            def capture(self,label):
                self.count+=1
                return '/continue keeps this plan' if self.count<4 else 'Now what?'
            def state(self):
                return {'id':'contest.running','surface':'composer'} if self.count<4 else {'id':'decision.ready','surface':'decision'}
            def text(self,text):self.sent.append(text)
            def key(self,*keys):pass
        paused=Paused()
        Journey.finish(paused)
        self.assertEqual(paused.sent,['/continue'])
        self.assertEqual(paused.count,4)

if __name__=='__main__':unittest.main()
