#!/usr/bin/env python3
"""A Cargo success with zero matched parser tests is not inventory proof."""
import re
import sys
from pathlib import Path

def check(text):
    name='every_parser_command_and_argument_has_an_inventory_row'
    if not re.search(r'^test '+name+r' \.\.\. ok$',text,re.M) or not re.search(r'test result: ok\. 1 passed; 0 failed; 0 ignored;',text):
        raise RuntimeError('Required native parser inventory test did not execute and pass exactly once')

if __name__=='__main__':
    try:check(Path(sys.argv[1]).read_text())
    except Exception as error:raise SystemExit(str(error))
