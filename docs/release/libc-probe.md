# Running-libc detection and portable installer fixtures

install.sh and setup.sh now classify Linux from the first line and exit status
of the PATH-selected `ldd --version`. A successful GNU/glibc report identifies
glibc; a musl loader report keeps the existing plain unsupported/2.0 message.
An unrecognized report, failed GNU probe or unreadable release glibc version
stops with labelled recovery choices. Neither script examines /lib loader files.
No new tool dependency or product bypass flag was added; the existing fixture
ldd stub controls the same code path used by a stranger. The release minimum
remains glibc 2.35; setup retains its native-source glibc route.

## Red then green

New portable case names (each also runs with prefix setup-libc/):

| Installer name | Red result | Green result |
| --- | --- | --- |
| libc/glibc-only | PASS | PASS: installs tiny shell archive |
| libc/musl-only | PASS | PASS: plain refusal, no download |
| libc/glibc-with-stray-musl-loader | FAIL: misclassified before ldd | PASS: installs tiny shell archive |
| libc/neither-detectable | FAIL: guessed and installed | PASS: unknown-runtime refusal, no download |

The setup variants stop at a mocked package manager on supported glibc and
never reach it for musl/unknown. To reproduce the old hardcoded-path bug safely
on this Mac, the regression fixture redirects only that old source literal to
an owned temporary lib directory. With the fix, no such path probe exists: the
fixture runs the unchanged PATH-only code. The fixture also asserts ldd was
actually called, rather than bypassed by host-filesystem inspection. Synthetic
Linux archives run a shell stub, so these eight tests run on either macOS or
Linux without a Rust executable or compiler.

The setup harness now supplies its own explicit GNU ldd stub. The native CLI
m6_setup::shipped_example_is_exactly_foundations_and_setup_preserves_private_credentials
invokes scripts/test-setup.sh; that full shell entrypoint was run and passed.
The Rust test itself was not compiled/rerun (no Cargo).

Commands and results:

- Before: bash scripts/test-installer-unit.sh — **87 passed, 4 failed, 3 skipped**.
- After: bash scripts/test-setup.sh — **91 installer contracts passed, 0 failed,
  3 older Linux-only skips**, three HTTP recovery probes passed, eight stock-machine
  checks passed, 15 demo checks passed, mocked setup checks passed.
- ShellCheck: install.sh, setup.sh, test-installer-unit.sh, test-install.sh,
  test-setup.sh clean; Bash syntax and git diff --check passed.

[Red and green logs](../reports/v1.0.0-libc-probe/).

The existing supported glibc container cases now create a stray musl loader file
inside their owned disposable container before the real install; Alpine retains
its real musl refusal case without that injection. No host /lib file is changed.
Docker was unavailable here and no daemon was started: actual Linux mixed-host
and container execution remain unverified. No Cargo, real provider, personal
credential/.env, running service or CI runner directory was used or modified.
This installer commit changes no workflow file.

## Delivery

The installer-only change has no workflow diff. At the final fetch, origin still
points to 32a68a2b7, while local parent ac26356a3 contains the already requested,
unpublished workflow gate. The combined branch therefore still needs the
authorized workflow push from dev1; no OAuth push was attempted. Fetch and push
the new top commit so this installer fix travels with that retained work.
