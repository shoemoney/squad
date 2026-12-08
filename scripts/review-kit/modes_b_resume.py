#!/usr/bin/env python3
"""Verify a clean idle quit and restart against an existing disposable review session."""
import argparse
import hashlib
from pathlib import Path
from modes_b import Journey

def main():
    parser=argparse.ArgumentParser()
    for flag in ['binary','provider','output','data']:parser.add_argument('--'+flag,required=True)
    parser.add_argument('--size',default='80x24');parser.add_argument('--source-commit');parser.add_argument('--expected-headline')
    args=parser.parse_args();args.mode='resume';args.fault='none';args.followup=False
    journey=Journey(args);journey.resume_data=Path(args.data).resolve()
    try:
        journey.emit('resume-driver',sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),expected_headline=args.expected_headline)
        width,height=args.size.split('x')
        journey.tm('new-session','-d','-s','review','-x',width,'-y',height,'-c',str(journey.out),'sleep infinity')
        journey.tm('set-option','-g','status','off');journey.tm('set-option','-g','remain-on-exit','on')
        def restored(state,text):
            return state.get('id')=='decision.ready' and 'Opening your room' not in text and (not args.expected_headline or args.expected_headline.casefold() in [line.strip().casefold() for line in text.splitlines() if line.strip()][:4])
        journey.launch(True);journey.wait(restored,15);journey.capture('before-clean-quit')
        journey.key('C-c')
        journey.wait(lambda s,t:journey.tm('display-message','-p','-t','review','#{pane_dead}').strip()=='1',10)
        status=journey.tm('display-message','-p','-t','review','#{pane_dead_status}').strip()
        assert status=='0',f'Quit exit status: {status}'
        journey.emit('clean-quit',exit_status=status)
        journey.launch(True);journey.wait(restored,15);journey.capture('after-clean-resume')
        assert not any(request.get('stream') for request in journey.p.requests), 'Resume started provider work'
        journey.emit('complete')
    except Exception as error:
        journey.capture('failure');journey.emit('failure',error=str(error));raise
    finally:journey.close()
if __name__=='__main__':main()
