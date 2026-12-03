# Partial disk baseline (excluded from complete-run counts)

Stopped the owned scheduler and interrupted its owned nextest process to move
ordinary matrix temp files to tmpfs. This run reached 313 of 3,722 enabled tests:
312 passed; `singleton_forge` received the operator's SIGINT. That interruption
is not a test flake. The eight-run discovery matrix was restarted from run 01.

The later `diagnostic-16` run overlaps this baseline and the restarted serial
run. Its metadata records the overlap. All discovery binaries were built from
product/test revision `50f98d5eee32f1ca1011845906d881a807b91038`; subsequent
commits before discovery finishes change only the hunt harness/report. The MCP
helper fix is prepared in the working tree but is not rebuilt during discovery.
