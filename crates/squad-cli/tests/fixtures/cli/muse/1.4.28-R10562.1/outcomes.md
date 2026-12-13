# Muse outcome fixtures

`logged-out.txt` was captured on dev3 on 2026-12-13 by the Squad
`cli-seat-prove muse ... --logged-out` machinery: empty private HOME/config,
no copied credentials, only `usage --json`, zero model turns and no login command.
Pinned release: Muse Code 1.4.28 (1.4.28-R10562.1).

`quota-synthetic.txt` is synthetic, not a naturally observed quota event. Its
exact sentence occurs at byte offset 4239443 in the Linux
`muse-bin-1.4.28-R10562.1` payload. It was extracted read-only, without a CLI
model turn. The payload SHA-256 is
`987080744b3928c3dd9b6ad1165632991b089c044609af7daec1efcd303d4202`;
this wording identifies a usage-limit outcome rather than a retryable process exit.
