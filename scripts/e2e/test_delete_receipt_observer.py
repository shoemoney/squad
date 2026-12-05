#!/usr/bin/env python3
"""The receipt observer must target writes without hiding unsafe write flags."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


@unittest.skipUnless(sys.platform == 'darwin', 'macOS process interposition')
class ReceiptObserver(unittest.TestCase):
    def test_reads_are_ignored_and_all_mutating_opens_are_observed(self):
        with tempfile.TemporaryDirectory(prefix='squad receipt observer ') as temporary:
            root = Path(temporary).resolve()
            library = root / 'observer.dylib'
            subprocess.run(['clang', '-dynamiclib', '-Wall', '-Werror',
                            str(Path(__file__).with_name('delete_receipt_interpose.c')),
                            '-o', str(library)], check=True, capture_output=True)
            source = root / 'opens.c'
            source.write_text(r'''#include <fcntl.h>
#include <stdlib.h>
#include <unistd.h>
int main(int argc, char **argv) {
    if (argc != 4) return 10;
    int fd = open(argv[1], O_RDONLY);
    if (fd < 0) return 11;
    close(fd);
    /* A read must not have claimed the creation barrier. */
    if (access(argv[2], F_OK) == 0) return 12;
    int flags = atoi(argv[3]);
    if (flags & O_EXCL) unlink(argv[1]);
    fd = open(argv[1], flags, 0600);
    if (fd < 0) return 13;
    close(fd);
    return 0;
}
''')
            binary = root / 'opens'
            subprocess.run(['clang', '-Wall', '-Werror', str(source), '-o', str(binary)],
                           check=True, capture_output=True)
            for flags in (os.O_WRONLY | os.O_CREAT, os.O_WRONLY | os.O_TRUNC,
                          os.O_WRONLY | os.O_CREAT | os.O_EXCL):
                with self.subTest(flags=flags):
                    gate = root / str(flags)
                    gate.mkdir()
                    (gate / 'release').write_text('continue')
                    receipt = root / '.deleted'
                    receipt.write_text('existing receipt')
                    result = subprocess.run([str(binary), str(receipt), str(gate / 'entered'), str(flags)],
                        env=dict(PATH=os.defpath, DYLD_INSERT_LIBRARIES=str(library),
                                 SQUAD_E2E_DELETE_RECEIPT_BARRIER=str(gate)),
                        capture_output=True, timeout=10)
                    self.assertEqual(result.returncode, 0, result.stderr)
                    observed = int((gate / 'entered').read_text())
                    self.assertEqual(observed & (os.O_ACCMODE | os.O_CREAT | os.O_TRUNC | os.O_EXCL), flags)


if __name__ == '__main__':
    unittest.main()
