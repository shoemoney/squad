Requested subcases not shown: the above-limit **Enter does not approve / Back is default** screen cannot be reproduced as specified in this build. The fixture's $0.89 uncapped follow-up is offered with a $0.50 hard remaining-budget cap and **Run this step** remains selected. The price recording stops at that quote without approving it. [Actual capped quote](evidence/price-prompt/marks/capped-quote.png).

The fail-over recording shows Gemini failing, Claude taking over, completion and the saved patch reader. The result reader itself contains no explicit takeover attribution, so that requested result disclosure is not claimed. The real [MODEL_FAILOVER event](evidence/member-failover/events.json) corroborates the replacement. [Saved result](evidence/member-failover/marks/saved-result.png).

Other product observations for the builders:

- The room key reference repeats `q: Close panel` four times. [Frame](evidence/help/frame-5.png).
- Setup labels the destination `.env · in this session's folder`, although this recipe explicitly passes the fresh HOME's `.config/squad/.env` to the real CLI. This may mislead a user looking for the saved key. [Frame](evidence/setup/frame-1.png), [launcher](fixture-shell.sh).
- The release binary still reports `0.9.0-beta.1`; these are captures of the requested branch, not proof of a renamed 1.0.0 binary. [Build identity](build.json).

The command-line recipe uses a standard-format synthetic placeholder in its hidden preparation so `doctor` does not print its credential-format warning, which includes the provider prefix. No real key is used or displayed.
