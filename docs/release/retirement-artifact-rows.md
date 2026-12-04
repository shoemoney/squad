# Shipping retirement rows

CLI owner: the separate inventory is `scripts/release/retirement-rows.json`; driver `scripts/release/verify_retirement.py`. No CLI-owned inventory or suite rows were reordered or edited. These eight additional release-owned rows always require shipping execution: direct and alias × replace, Keep, cancel, pipe.

Run on a supplied artifact (absolute path recommended):

```bash
python3 scripts/release/verify_retirement.py /path/to/installed/squad --output retirement.json
```

No Cargo invocation, development binary fallback or native-test substitution exists. The full verifier invokes this driver from the candidate-source CLI worktree after smoke, passes its installed binary, checks the path/hash attestation and source identity already enforced at installation, and emits a check per expected row plus a suite check. Missing/extra/duplicate rows, nonzero runner exit and changed artifact bytes fail the gate. Main CLI owner's denominator stays unchanged.

The loopback provider seeds a real session with a free-model request through shipping `send`; a supported `session-roster.json` fixture then holds the retired member, or an alias resolving to it. The launch env stays free to exercise saved-roster restoration rather than merely loading a retired model environment variable. Seed traffic is recorded separately. Each test launches `--plain --no-ping send /who`, using a 120-column PTY for choices or piped stdin. Replace accepts the recommended first choice with Enter, then explicitly selects the provider-listed FREE candidate; a paid decoy sorts earlier. Keep/cancel answer 2/3. Input is sent only after the real choice prompt. Replacement must exit zero and persist the free member; Keep must exit zero and retain the saved roster. Cancel and piped refusal must exit nonzero and preserve it. No run may transport a request naming the retired model. Piped output must name `squad setup`. The first menu must label replace/Keep/cancel and mark exactly one recommendation. Raw output, exit, saved roster before/after, request bodies and binary hash are retained. Keep here is a decision to retain a seat, not permission to issue a retired-model proof request.

## Missing product connection

At fetched catalog head eb99c3a3b, `retirement::choose` is called only by explicit `catalog prove`. Saved-session opening goes through `sessions::restore_config` and `RoomHandle::open`; the direct-retirement and post-alias guards return a `MODEL_RETIRED` notice without calling the chooser. There is no plain-terminal startup adapter that collects the replacement/Keep/cancel decision before opening the room, applies it to restored configuration, persists the accepted roster, and retries opening without an implicit retired request. Core's guard intentionally does not read terminal input. The CLI adapter must own that connection; the verifier cannot supply it. No test hook or development feature can substitute for it.

## Evidence and limits

`python3 -m unittest discover -s scripts/release -p 'test*.py'`: **32 passed**, including six new retirement harness/gate checks. They prove menu/exit/disk/request rejection rules, an actual PTY interaction, and that the shipping adapter accounts for missing rows. These are harness tests, not proof of the catalog product.

No supplied artifact from the merged candidate was available. The only discovered release executable identified itself as 0.9.0-beta.1 at 0c474c3c; it was used strictly as an unrelated diagnostic. Its first retirement row failed (no retirement prompt); the executable then disappeared during concurrent owner cleanup and the other seven rows became NOT_RUN. This establishes no feature result. The explicit candidate report keeps **all eight NOT_RUN and overall FAIL**, not a waiver or a native-test PASS. [Evidence](../reports/v1.0.0-verifier-retirement-rows/).

Catalog origin was fetched repeatedly, including before finalization; it still advertised eb99c3a3b. The owner's announced three follow-up fixes had not been pushed at that check. Full candidate-artifact execution remains unverified and requires the current artifact plus the product startup connection above. No catalog source edits, Cargo builds, service changes, real provider calls, personal keys/.env reads, tags or publication occurred.
