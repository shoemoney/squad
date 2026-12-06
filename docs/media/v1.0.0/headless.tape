# Headless refusals on a paid roster. $0: no provider request is made in either command.
# Run from the repo root: vhs docs/media/v1.0.0/headless.tape
Output "docs/media/v1.0.0/.raw/headless.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 18
Set Width 1386
Set Height 826
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 35ms
Set Framerate 10
Hide
Type `export REC_SANDBOX=/tmp/sq-demo-head; source docs/media/v1.0.0/rec-shell.sh; export SQUAD_PING=off SQUAD_CONFIRM_USD=0.25 SQUAD_MODEL_NEMO=mistralai/mistral-nemo SQUAD_MODEL_OSS=openai/gpt-oss-20b SQUAD_MODEL_QWEN=qwen/qwen3.7-flash; show() { jq -c 'select(.type!="plan.stage")|[.type,.worstCaseUsd,.error.code]' out.json; }`
Enter
Sleep 1s
Show
Sleep 1s
Type `squad run plan 'Design a job queue that survives a crash' --json > out.json; echo "exit $?"`
Sleep 500ms
Enter
Sleep 4s
Type "show"
Enter
Sleep 3s
Type `squad run plan --start-over 'Design a job queue that survives a crash' --json --yes --max-usd 0.01 > out.json; echo "exit $?"`
Sleep 500ms
Enter
Sleep 4s
Type "show"
Enter
Sleep 3s
Screenshot "docs/media/v1.0.0/.raw/headless-final.png"
Sleep 3s
