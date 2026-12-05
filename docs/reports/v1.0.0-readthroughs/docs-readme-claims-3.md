# Squad README claim re-check

**Checkout:** `09c4d9bb9` on `docs/v1.0.0-final-sync`  
**Release candidate:** `origin/integration/v1.0.0-billing-rc` (`39ee22c15b`)  
**Tournament feature branch:** `origin/feat/v1.0.0-tournament-on-rc` (`1c0b7caec5`) — tournament-specific claims verified against this branch.

## Earlier claim rows re-checked

| Row | Earlier claim (paraphrased) | Status | Current README/doc line | Code evidence |
|---|---|---|---|---|
| 1 | Stable quick-start shows 1.0 candidate screens immediately | **Fixed** | README 73–74 | `install.sh:251,436` |
| 2 | Enter always starts an affordable guided Tournament | **Fixed** | README 92, 409; `docs/getting-started.md:92`; `docs/pricing-and-limits.md:47` | `crates/squad-tui/src/guided_chain_review.rs:170,191,218,226` |
| 3 | Bare `$tournament <brief>` defaults to first four members + peer voting | **Fixed** on tournament-on-rc | README 213, 297 | `origin/feat/v1.0.0-tournament-on-rc:crates/squad-protocol/src/constants.rs:58`; `crates/squad-protocol/src/parser/mod.rs:110`; `crates/squad-core/src/router/tournaments.rs:280,288–296` |
| 4 | Every model scores every round; last one standing always champion | **Fixed** | README 193–204 | `crates/squad-core/src/router/tournament_jury.rs:104,215,502` |
| 5 | Tournament evidence committed to session-side `log.md` | **Fixed** on tournament-on-rc | README 213 | `origin/feat/v1.0.0-tournament-on-rc:crates/squad-core/src/session_log.rs:24,29`; `crates/squad-core/src/export/tournament.rs:14` |
| 6 | Paid preset named Mid and always three proven models | **Fixed** | README 119, 416–417; `docs/getting-started.md:73`; `docs/pricing-and-limits.md:74` | `crates/squad-tui/src/wizard.rs:505,618,1182` |
| 7 | Fresh unmodified Enter enforced everywhere on spending screens | **Fixed** | README 389; `docs/pricing-and-limits.md:44–68` | `crates/squad-tui/src/guided_chain_review.rs:174` |
| 8 | Above-limit stage always offers capped run or Back | **Fixed** | README 404; `docs/pricing-and-limits.md:31–40` | `crates/squad-core/src/router/stage_approval.rs:583`; `crates/squad-tui/src/guided_chain_review.rs:218` |
| 9 | One universal `SQUAD_DEBATE_CONFIRM_USD` threshold | **Fixed** | README 463–467; `docs/pricing-and-limits.md:74–75`; `docs/mcp.md:11` | `origin/integration/v1.0.0-billing-rc:crates/squad-protocol/src/config.rs:793–815`; `crates/squad-protocol/src/constants.rs:166,169,172` |
| 10 | `SQUAD_DEBATE_CONFIRM_USD` only in earlier builds | **Fixed** | README 464 | `origin/integration/v1.0.0-billing-rc:crates/squad-protocol/src/config.rs:793–815` |
| 11 | CLI `--max-usd` flag being added / roadmap claim | **Fixed** | README 473; `docs/pricing-and-limits.md:13` | `origin/integration/v1.0.0-billing-rc:crates/squad-cli/src/args.rs:365,1024`; `crates/squad-cli/src/mcp/backend/modes.rs:559` |
| 12 | Started request without provider request ID settles at zero | **Fixed** | README 469; `docs/pricing-and-limits.md:85` | `origin/integration/v1.0.0-billing-rc:crates/squad-core/src/admission/lifecycle.rs:500,562`; `crates/squad-core/src/router/executor.rs:289` |
| 13 | Saved document names the member who took over | **Fixed** | README 483–484, 502 | `origin/integration/v1.0.0-billing-rc:crates/squad-core/src/router/failover.rs:498`; `crates/squad-tui/src/session.rs:1235` |
| 14 | F1 always works; Esc always goes back | **Fixed** | README 560–568 | `origin/integration/v1.0.0-billing-rc:crates/squad-tui/src/help/bindings.rs:178`; `crates/squad-tui/src/app.rs:2463`; `crates/squad-tui/src/free_quota.rs:214` |
| 15 | Homebrew installs the advertised version unconditionally | **Fixed** | README 98, 579; `docs/install.md:116` | (tap formula is external) |
| 16 | Historic test counts/spend/qualification presented as current | **Fixed** | README 6–11, 38, 78–84, 390, 432–454, 599–607, 624–649 | Pinned receipts at `225c05835`; model count reproduced at `ac4aadc60` |
| 17 | `TERM=dumb` exits 2 | **Fixed** | README 593; `docs/accessibility-and-scripting.md:15` | `origin/integration/v1.0.0-billing-rc:crates/squad-cli/src/main.rs:163,167` (returns `Ok(0)`) |
| 18 | Status table omits headless account daily free-quota (7) | **Fixed** | README 595; `docs/accessibility-and-scripting.md:103`; `docs/modes/README.md:64` | `origin/integration/v1.0.0-billing-rc:crates/squad-cli/src/send.rs:239–245,485–492` |
| 19 | HTTP always generates a bearer token | **Fixed** | README 525; `docs/mcp.md:297–301` | `origin/integration/v1.0.0-billing-rc:crates/squad-cli/src/mcp/mod.rs:508–534`; `crates/squad-cli/src/mcp/http.rs:365,419,437` |
| 20 | MCP client examples expose bearer token in args/config | **Fixed** | README 529 sub text; `docs/mcp-clients.md:40–45,137–140` | Client interpolation is outside Squad |

## New false or unsupported claims

None. The tournament-mode page and `squad_tournament_start` description now match the tournament-on-rc runtime (peer default, minimum two entrants). The captured schema blocks at `docs/mcp.md:168,619,962,1138,1319,1526,1668` still contain outdated defaults and minimums, but `docs/mcp.md:500–506` explicitly labels them as historical captures and states the runtime contract, so they are no longer unsupported claims.

## Links, images, attribution, secrets

- **Dead links/anchors:** None. All relative links from README resolve to existing files. Anchor targets in the README and directly linked docs resolve under GitHub heading-anchor rules.
- **Missing images:** None. All referenced `docs/media/` files exist.
- **AI authorship credit:** None in the README or directly linked instructional pages. `docs/cli.md:3` notes the reference is generated by `scripts/generate-cli-reference.py`; this is tooling attribution, not AI credit.
- **Secret-looking strings:** None. MCP examples use `${SQUAD_MCP_TOKEN}` placeholders. Test fixtures contain dummy keys such as `OPENROUTER_API_KEY=fixture-key`; no real credentials.

verified

