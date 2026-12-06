# Paid approval screen, captured WITHOUT approving (decline with N). $0. Cheap paid roster, no startup pings.
# Run from the repo root: vhs docs/media/v1.0.0/approval.tape   (writes approval.png via Screenshot)
Output "docs/media/v1.0.0/.raw/approval.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 18
Set Width 1386
Set Height 826
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Hide
Type "export REC_SANDBOX=/tmp/sq-demo-paid; source docs/media/v1.0.0/rec-shell.sh; export SQUAD_CONFIRM_USD=0.25 SQUAD_MODEL_NEMO=mistralai/mistral-nemo SQUAD_MODEL_OSS=openai/gpt-oss-20b SQUAD_MODEL_QWEN=qwen/qwen3.7-flash"
Enter
Sleep 1s
Show
Type "squad --no-ping"
Enter
Sleep 5s
Escape
Sleep 1s
Type "$tournament Design a job queue that survives a crash"
Sleep 1s
Enter
Sleep 4s
Screenshot "docs/media/v1.0.0/approval.png"
Sleep 3s
Type "n"
Sleep 3s
