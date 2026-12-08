"""Reuse the mode-A packer with a defensive text replay for orphan wide stubs.

The system pyte version can leave an empty wide-character continuation after
terminal erasure. Original tmux captures and casts remain the authoritative input.
"""
import argparse
from pathlib import Path
import pyte
from wcwidth import wcwidth
from pack_modes_a import pack

OriginalScreen = pyte.Screen


class ReplayScreen(OriginalScreen):
    @property
    def display(self):
        try:
            return super().display
        except IndexError:
            result = []
            for y in range(self.lines):
                row = []
                wide = False
                for x in range(self.columns):
                    if wide:
                        wide = False
                        continue
                    char = self.buffer[y][x].data
                    if not char:
                        row.append(' ')
                        continue
                    wide = wcwidth(char[0]) == 2
                    row.append(char)
                result.append(''.join(row))
            return result


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('source', type=Path)
    parser.add_argument('destination', type=Path)
    args = parser.parse_args()
    pyte.Screen = ReplayScreen
    rows = pack(args.source, args.destination)
    print(f'{sum(row["completed"] for row in rows)}/{len(rows)} journeys completed')
