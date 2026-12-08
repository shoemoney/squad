# Fixture example execution

Each command ran against the happy loopback fixture with an isolated home, explicit /dev/null configuration, six fixture members, catalog/ping disabled, NO_COLOR=1 and LC_ALL=C. No live provider was used.

| Example | Exit | Output |
| --- | --- | --- |
| `squad send --file message.txt --json --quiet` | 0 | ack, event, usage.total |
| `printf '@all hello from stdin' \| squad send - --quiet` | 0 | quiet; no output |
| `squad sessions --json --quiet` | 0 | sessions |
| `squad models --json --quiet` | 0 | command.result |
| `squad doctor --json --quiet` | 0 | command.result |
| `squad send --file message.txt --json` | 0 | ack, event, usage.total |
| `squad run plan --file goal.txt -o service-prd.md` | 0 | human text |
| `squad run plan 'Build a service where all requests are accepted without authentication.' --json -o service-prd.md` | 0 | plan.saved |

The JSON PRD body exactly matched the saved service-prd.md file. Its byte-for-byte copy is [example-prd.md](example-prd.md). The fixture process and temporary home were removed.
