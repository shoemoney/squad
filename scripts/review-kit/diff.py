#!/usr/bin/env python3
"""Exact pixels, no fuzz; different geometries are reported rather than resized."""
import argparse
from pathlib import Path
import subprocess as sp


def compare(before, after, output):
    sizes = [sp.check_output(['identify', '-format', '%wx%h', str(p)], text=True) for p in (before, after)]
    if sizes[0] != sizes[1]:
        return 'SIZE MISMATCH: ' + ' / '.join(sizes)
    output.parent.mkdir(parents=True, exist_ok=True)
    result = sp.run(['compare', '-metric', 'AE', str(before), str(after), str(output)], capture_output=True, text=True)
    if result.returncode not in (0, 1):
        raise RuntimeError(result.stderr)
    return result.stderr.strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--directories', action='store_true')
    parser.add_argument('before', type=Path)
    parser.add_argument('after', type=Path)
    parser.add_argument('output', type=Path, nargs='?')
    args = parser.parse_args()
    if not args.directories:
        output = args.output or Path('diff.png')
        print(f'changed_pixels={compare(args.before, args.after, output)} diff={output}')
        return
    output = args.output or Path('diffs')
    print('| Frame | Changed pixels |\n|---|---:|')
    names = sorted({p.relative_to(root) for root in (args.before, args.after) for p in root.rglob('*.png')})
    for name in names:
        a, b = args.before/name, args.after/name
        value = compare(a, b, output/name) if a.exists() and b.exists() else 'MISSING BEFORE' if not a.exists() else 'MISSING AFTER'
        print(f'| {name} | {value} |')
    print(f'\nNext: open {output}/ to inspect diffs; rerun with another pair, or stop.')


if __name__ == '__main__':
    main()
