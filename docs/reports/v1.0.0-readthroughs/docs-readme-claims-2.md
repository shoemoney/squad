# Squad README claim re-check

**Checkout:** `0be5287a4` on `docs/v1.0.0-final-sync`  
**Release candidate:** `origin/integration/v1.0.0-billing-rc` (`39ee22c15b`)  
**Tournament feature branch:** `origin/feat/v1.0.0-tournament-on-rc` (`1c0b7caec5`) — tournament-specific claims verified against this branch.

## Earlier claim rows re-checked

| Row | Earlier claim (paraphrased) | Status | Current README/doc line | Code evidence |
|---|---|---|---|---|
| 1 | Stable quick-start shows 1.0 candidate screens immediately | **Fixed** | README 73–74 now caveats that the walkthrough is from the candidate and stable may differ | `install.sh:251,436` (stable release discovery); `crates/squad-cli/src/main.rs:398`; `crates/squad-tui/src/guided.rs:850` |
| 2 | Enter always starts an affordable guided Tournament | **Fixed** | README 92, 409; `docs/getting-started.md:92`; `docs/pricing-and-limits.md:47` | `crates/squad-tui/src/guided_chain_review.rs:170,191,218,226` |
| 3 | Bare `$tournament <brief>` defaults to first four members + peer voting | **Fixed** on tournament-on-rc | README 213 now states the 1.0 candidate default; README 297 repeats peers-by-default | `origin/feat/v1.0.0-tournament-on-rc:crates/squad-protocol/src/constants.rs:55`; `crates/squad-protocol/src/parser/mod.rs:110`; `crates/squad-core/src/router/tournaments.rs:263–301` |
| 4 | Every model scores every round; last one standing always champion | **Fixed** | README 193–204 now qualifies with quorum/judge-fallback failure | `crates/squad-core/src/router/tournament_jury.rs:104,215,502` |
| 5 | Tournament evidence committed to session-side `log.md` | **Fixed** on tournament-on-rc | README 213 claims `log.md` records evidence, citing tournament-on-rc `b5170ba07` | `origin/feat/v1.0.0-tournament-on-rc:crates/squad-core/src/session_log.rs:24,29`; `crates/squad-core/src/export/tournament.rs:14` |
| 6 | Paid preset named **Mid** and always three proven models | **Fixed** | README 119, 416–417; `docs/getting-started.md:73`; `docs/pricing-and-limits.md:74` all use **Mid-price** and caveat "when enough qualify" | `crates/squad-tui/src/wizard.rs:505,618,1182` |
| 7 | Fresh unmodified Enter enforced everywhere on spending screens | **Fixed** | README 389; `docs/pricing-and-limits.md:44–68` now ties behavior to named tests | `crates/squad-tui/src/guided_chain_review.rs:174` (modifier check) |
| 8 | Above-limit stage always offers capped run or Back | **Fixed** | README 404; `docs/pricing-and-limits.md:31–40` now qualify likely-cost vs max-cost cases | `crates/squad-core/src/router/stage_approval.rs:583`; `crates/squad-tui/src/guided_chain_review.rs:218` |
| 9 | One universal `SQUAD_DEBATE_CONFIRM_USD` threshold | **Fixed** | README 463–467; `docs/pricing-and-limits.md:74–75`; `docs/mcp.md:11` distinguish ordinary vs legacy thresholds | `crates/squad-protocol/src/config.rs:799,805`; `crates/squad-core/src/router/questions.rs:69,91`; `crates/squad-core/src/router/tournaments.rs:610` |
| 10 | `SQUAD_DEBATE_CONFIRM_USD` only in earlier builds | **Fixed** | README 464 now says the RC recognizes both names | `crates/squad-protocol/src/config.rs:799,805`; `crates/squad-cli/src/mcp/mod.rs:321,337` |
| 11 | CLI `--max-usd` flag being added / roadmap claim | **Fixed** | README 473; `docs/pricing-and-limits.md:13` correctly state no CLI `--max-usd`, only MCP `max_usd` arg | `crates/squad-cli/src/args.rs:365,1024`; `crates/squad-cli/src/mcp/backend/modes.rs:559` |
| 12 | Started request without provider request ID settles at zero | **Fixed** | README 469; `docs/pricing-and-limits.md:85` now state possible retained charge | `crates/squad-core/src/admission/lifecycle.rs:500,562`; `crates/squad-core/src/router/executor.rs:289` |
| 13 | Saved document names the member who took over | **Fixed** | README 483–484, 502 now caveat that the saved reader does not name the replacement | `crates/squad-core/src/router/failover.rs:498`; `crates/squad-tui/src/session.rs:1235` |
| 14 | F1 always works; Esc always goes back | **Fixed** | README 560–568 now says "context help where available" and "Esc follows current screen's Back/Close/Stay" | `crates/squad-tui/src/help/bindings.rs:178`; `crates/squad-tui/src/app.rs:2463`; `crates/squad-tui/src/free_quota.rs:214` |
| 15 | Homebrew installs the advertised version unconditionally | **Fixed** | README 98, 579; `docs/install.md:116` now tell users to verify the tap formula and `squad --version` | (tap formula is external) |
| 16 | Historic test counts/spend/qualification presented as current | **Fixed** | README 6–11, 38, 78–84, 390, 432–454, 599–607, 624–649 now use "historical", "dated", "not a current-release passing count" caveats | Pinned receipts at `225c05835` |
| 17 | `TERM=dumb` exits 2 | **Fixed** | README 593; `docs/accessibility-and-scripting.md:15` now state bare `TERM=dumb` exits 0, unsupported fullscreen exits 2 | `crates/squad-cli/src/main.rs:156–172` |
| 18 | Status table omits headless account daily free-quota (7) | **Fixed** | README 595; `docs/accessibility-and-scripting.md:103`; `docs/modes/README.md:64` include exit 7 | `crates/squad-cli/src/send.rs:239,485` |
| 19 | HTTP always generates a bearer token | **Fixed** | README 525; `docs/mcp.md:297–301` now require valid room configuration | `crates/squad-cli/src/mcp/mod.rs:508–534`; `crates/squad-cli/src/mcp/http.rs:365,419,437` |
| 20 | MCP client examples expose bearer token in args/config | **Fixed** | README 529 sub text now explicitly tells users to keep token and client config off screen; `docs/mcp-clients.md:40–45,137–140` use env placeholders | Client interpolation is outside Squad |

## New false or unsupported claims

1. **`docs/modes/tournament.md:15`** — "The default uses the judge; append `@peers` for entrant voting."  
   **False.** The 1.0 tournament candidate (tournament-on-rc) defaults to peer voting unless `@judge` is present. Also contradicted by README 297–298.  
   Code: `origin/feat/v1.0.0-tournament-on-rc:crates/squad-core/src/router/tournaments.rs:290–296`.

2. **`docs/modes/tournament.md:15`** — "Address at least three entrants."  
   **False.** The tournament-on-rc parser and router accept at least two distinct entrants.  
   Code: `origin/feat/v1.0.0-tournament-on-rc:crates/squad-core/src/router/tournaments.rs:280`.

3. **`docs/mcp.md:435`** — "`squad_tournament_start` accepts optional `jury`: `\"judge\"` (default) or `\"peers\"`."  
   **False.** Default is peers; `"judge"` requires the explicit mention/argument. Contradicts the correct tool description at `docs/mcp.md:321`.  
   Code: `origin/feat/v1.0.0-tournament-on-rc:crates/squad-core/src/router/tournaments.rs:290–296`.

4. **`docs/mcp.md:1668`** (captured `squad_tournament_start` schema) — "Jury: judge (default) or peers..."  
   **False** for the same reason. Note: `docs/mcp.md:492–494` states these schemas are historical captures, not a fresh schema-equality claim.

5. **`docs/mcp.md:168,619,962,1138,1319,1526`** (captured direct-review schemas) — "Distinct roster nicknames (minimum 3; Grill minimum 2)."  
   **False for `squad_tournament` and `squad_grill`.** The MCP backend enforces a minimum of 2 for both tournament and grill, and 3 for the other direct tools.  
   Code: `origin/feat/v1.0.0-tournament-on-rc:crates/squad-cli/src/mcp/backend/modes.rs:444–447`.

## Links, images, attribution, secrets

- **Dead links/anchors:** None. All local README image paths, relative doc links, and referenced media files exist. Anchor targets in the README and directly linked docs resolve under GitHub's heading-anchor rules.
- **Missing images:** None.
- **AI authorship credit:** None in the README or directly linked instructional pages. `docs/cli.md:2217` notes CLI reference is generated by `scripts/generate-cli-reference.py`; this is ordinary tooling attribution, not AI credit.
- **Secret-looking strings:** None. MCP examples use `${SQUAD_MCP_TOKEN}` placeholders; no real keys, tokens, or credential literals found.

unverified

