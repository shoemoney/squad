# Headless benchmark planning

Paid benchmark runners pass `--yes --max-usd <authorized-cap>` to
`squad run plan` and keep the configured benchmark budget when replaying.
Free stages skip confirmation.

Before each stage, Squad checks the engine’s exact ceiling against the remaining
allowance after deducting all previously approved stage ceilings. If the next
ceiling exceeds the allowance, Squad stops before admission. Completed stages
stay saved. The refusal names the stage, shows the exact ceiling, and gives a
shell-quoted replay command. The replay cap covers the chain up to and including
the refused stage. Each subsequent stage is checked against the remaining cap.

A human terminal run, including with `--yes` or `--quiet`, displays the exact worst case for each paid stage
and asks `[y/N]`; Enter declines. JSON and noninteractive execution never prompt.
They run a paid stage only when both `--yes` and `--max-usd` are given on that
invocation. Without `--yes` Squad exits 8 (missing consent); if the cap is below
the stage's worst-case ceiling it exits 6. Either way no request is sent.
