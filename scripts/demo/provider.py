"""Loopback-only walkthrough provider. Python standard library; synthetic data only.

The contracts mirror tests/support/offline/{tournament,blow_it_up,
negative_nancy,bass_ackwards_prd}. This intentionally supports the demo chain,
not arbitrary OpenRouter traffic. Unknown structured tasks fail closed.
"""
import argparse
import json
from pathlib import Path
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = Path(__file__).resolve().parent


def authorized(prompt, marker='Authorized input: '):
    return json.JSONDecoder().raw_decode(prompt.split(marker, 1)[1].lstrip())[0]


class Replies:
    def __init__(self):
        self.revision_failure = None
        self.lock = threading.Lock()

    def answer(self, request):
        messages = request.get('messages', [])
        prompt = next((m['content'] for m in reversed(messages) if m.get('role') == 'user'), '')
        all_text = json.dumps(messages)
        model = request['model']
        if 'Tournament prompt and anonymized answers' in prompt:
            if model == 'fixture/judge':
                return 429, {'error': {'message': 'Synthetic rate limit'}}, 'stop'
            data = authorized(prompt, 'Tournament prompt and anonymized answers, supplied as evidence:')
            entries = sorted(data['entries'], key=lambda e: 'CHAOS_PREFERRED_PLAN' not in json.dumps(e))
            return 200, {'ranking': [{'label': e['label'], 'score': 10 if 'CHAOS_PREFERRED_PLAN' in json.dumps(e) else 8,
                                     'critique': 'Strong proposal; add measurable validation.'} for e in entries]}, 'stop'
        if 'Rewrite the current best plan against every unresolved finding.' in all_text:
            if model == 'fixture/member3':
                return 200, 'An incomplete patch', 'length'
            task = next(m['content'] for m in messages if m['content'].startswith('Rewrite the current best plan'))
            ids = [json.JSONDecoder().raw_decode(part.split('\n', 1)[1])[0]['id']
                   for part in task.split('\nSaved evidence ')[1:]]
            return 200, 'PATCHED_CHAIN_PLAN: authenticate requests and enforce a bounded queue.\n\n' + '\n'.join(
                f'[{ref}] fixed: requests now require authorization.' for ref in ids), 'stop'
        if 'Attack the supplied target' in prompt or 'Challenge every supplied anonymous vector' in prompt or 'Write a blind evidence-based ruling over the target' in prompt:
            data = authorized(prompt)
            if 'lens' in data:
                if model == 'fixture/member2':
                    return 200, 'Invalid critique', 'stop'
                vectors = [{'localId': ref, 'title': 'Unbounded access', 'targetQuote': data['target'][:100],
                            'exploit': 'An outsider submits arbitrary requests.', 'severity': 'high',
                            'likelihood': 'likely', 'blastRadius': 'All stored data', 'diversity': diversity}
                           for ref, diversity in [('a', False), ('b', True)]]
                return 200, {'vectors': vectors}, 'stop'
            if 'tallies' not in data:
                return 200, {'verdicts': [{'vectorId': v['vectorId'], 'verdict': 'holds', 'reason': 'Authentication is explicitly absent.',
                                          'duplicateOf': None, 'defeatingQuote': None} for v in data['vectors']], 'additions': []}, 'stop'
            return 200, {'findings': [{'findingId': 'f1', 'title': 'Unauthenticated arbitrary requests',
                                      'sourceVectorIds': [v['vectorId'] for v in data['vectors']], 'severity': 'high',
                                      'likelihood': 'likely', 'exploit': 'Any outsider submits requests.', 'blastRadius': 'All stored data',
                                      'mitigation': 'Authenticate and authorize each request.', 'rebuttalStatus': 'survived',
                                      'residual': 'Credentials may still be abused.', 'challengeRejection': None}], 'killedNotes': []}, 'stop'
        if 'Negative Nancy: give ONLY concrete reasons' in prompt or 'Rewrite the WHOLE' in prompt:
            data = authorized(prompt)
            if 'Rewrite the WHOLE' in prompt:
                with self.lock:
                    if self.revision_failure is None:
                        self.revision_failure = model
                    failed = self.revision_failure == model
                if failed:
                    return 200, 'Invalid rewrite', 'stop'
                return 200, {'plan': 'Require authenticated requests, staged rollout, capacity checks and a named operator before release.\n\n' + 'bounded ' * 3600,
                             'dispositions': [{'reasonId': r['reasonId'], 'addressed': True,
                                               'why': 'The full revision now requires an explicit release check.'} for r in data['reasons']]}, 'stop'
            if model == 'fixture/member0':
                return 200, {'reasons': [], 'offTask': 'partial critique'}, 'length'
            title = 'Capacity can still fail under bursts' if data.get('afterRevision') else 'Unauthenticated requests expose records'
            return 200, {'reasons': [{'title': f'{title} {i} {model}', 'evidence': 'The supplied plan does not bound demand or prove its release checks under load. Capacity tests must include a named operator and explicit rollback verification.',
                                       'severity': 'high', 'duplicateOf': None} for i in range(6)], 'offTask': None}, 'stop'
        schema = request.get('response_format', {}).get('json_schema', {}).get('schema')
        if 'isolated backward PRD' in prompt or request.get('response_format', {}).get('json_schema', {}).get('name') == 'bass_ackwards_prd_response':
            data = authorized(prompt)
            if schema is None:
                schema = authorized(prompt, 'Schema: ')
            properties = schema['properties']
            fixtures = json.loads((HERE / 'fixtures.json').read_text())
            if 'items' in properties:
                output = fixtures['done']
            elif 'groups' in properties:
                output = {'groups': [{'text': next(i['test'] for i in data['items'] if i['ref'].endswith(':' + local)),
                                      'sourceRefs': [i['ref'] for i in data['items'] if i['ref'].endswith(':' + local)]} for local in ['a', 'b', 'c']]}
            elif 'nodes' in properties:
                if model == 'fixture/member1':
                    return 400, {'error': {'message': 'Synthetic tree context failure'}}, 'stop'
                output = fixtures['tree']
            elif 'milestones' in properties:
                output = fixtures['document']
            elif 'comments' in properties:
                output = {'build': 'Build the status page and alerts.' if data['lens'] == 'READBACK' else None,
                          'comments': [{'localId': 'c', 'quote': 'Deploy the public status page', 'comment': 'Clarify verification', 'proposed': None}]}
            elif 'additions' in properties:
                output = {'additions': [{'localId': 'a', 'text': 'Add operations guide', 'under': data['keys']['milestones'][0]['key'],
                                         'dependsOn': [], 'serves': ['D1'], 'ownerRole': 'Operator', 'risk': 'Missing documentation', 'why': 'Make operations repeatable'}]}
            elif 'applied' in properties:
                output = {'applied': [{'note': n['ref'], 'appliedTo': [], 'conflict': 'This fixture records a conflict'} for n in data['notes']], 'edits': []}
            else:
                output = {'decisions': [{'ref': ref, 'verdict': 'reject', 'reason': 'Already covered', 'appliedTo': [], 'removes': []} for ref in data['sourceIds']], 'edits': []}
            return 200, output, 'stop'
        if schema:
            return 400, {'error': {'message': 'Unsupported demo contract'}}, 'stop'
        return 200, ('CHAOS_PREFERRED_PLAN: use bounded queues, authenticated requests and measurable recovery checks.'
                     if model == 'fixture/member3' else 'SOURCE_' + model), 'stop'


def catalog():
    return {'data': [{'id': model, 'name': 'Synthetic demo fixture', 'context_length': 128000,
                      'top_provider': {'max_completion_tokens': 65536},
                      'supported_parameters': ['reasoning', 'response_format', 'structured_outputs'],
                      'pricing': {'prompt': '0.0000001', 'completion': '0.0000002'}}
                     for model in [*[f'fixture/member{i}' for i in range(4)], 'fixture/judge']]}


def server(port=0):
    replies = Replies()

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass  # Never log request headers, credentials or prompt bodies.

        def write(self, status, body, content_type='application/json'):
            payload = body.encode() if isinstance(body, str) else json.dumps(body).encode()
            self.send_response(status)
            self.send_header('Content-Type', content_type)
            self.send_header('Content-Length', str(len(payload)))
            if status == 429:
                self.send_header('Retry-After', '0')
            self.end_headers()
            try:
                self.wfile.write(payload)
            except (BrokenPipeError, ConnectionResetError):
                pass

        def do_GET(self):
            path = self.path.split('?', 1)[0]
            if path == '/api/v1/models':
                self.write(200, catalog())
            elif path == '/api/v1/key':
                self.write(200, {'data': {'label': 'Offline fixture', 'is_free_tier': False, 'limit_remaining': 100}})
            elif path == '/api/v1/generation':
                self.write(200, {'data': {'tokens_prompt': 11, 'tokens_completion': 17, 'total_cost': .000045}})
            else:
                self.write(404, {'error': {'message': 'Unsupported demo route'}})

        def do_POST(self):
            if self.path != '/api/v1/chat/completions':
                self.write(404, {})
                return
            length = int(self.headers.get('Content-Length', '0'))
            if not 0 < length <= 4 * 1024 * 1024:
                self.write(413, {})
                return
            try:
                request = json.loads(self.rfile.read(length))
                status, answer, finish = replies.answer(request)
            except (ValueError, KeyError, IndexError, TypeError, StopIteration):
                self.write(400, {'error': {'message': 'Unsupported demo input'}})
                return
            if status != 200:
                self.write(status, answer)
                return
            content = answer if isinstance(answer, str) else json.dumps(answer)
            usage = {'prompt_tokens': 11, 'completion_tokens': 17, 'total_tokens': 28, 'cost': .000045}
            if request.get('stream'):
                events = [{'id': 'gen-demo', 'model': request['model'], 'choices': [{'index': 0, 'delta': {'content': content}, 'finish_reason': finish}]},
                          {'choices': [], 'usage': usage}]
                self.write(200, ''.join('data: ' + json.dumps(e) + '\r\n\r\n' for e in events) + 'data: [DONE]\r\n\r\n', 'text/event-stream')
            else:
                self.write(200, {'id': 'gen-demo', 'model': request['model'], 'choices': [{'message': {'content': content}, 'finish_reason': finish}], 'usage': usage})

    return ThreadingHTTPServer(('127.0.0.1', port), Handler)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--port', type=int, default=0)
    args = parser.parse_args()
    with server(args.port) as service:
        print(f'OFFLINE FIXTURE http://127.0.0.1:{service.server_port}/api/v1/', flush=True)
        service.serve_forever()
