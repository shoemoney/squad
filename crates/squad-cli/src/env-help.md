| Environment variable | Default | Meaning and validation |
|---|---|---|
| `OPENROUTER_BASE_URL` | `https://openrouter.ai/api/v1/` | Provider API base URL, trailing slash added if missing; loopback fixtures in tests |
| `OPENROUTER_API_KEY` | None | Required nonempty credential for generation and online model checks |
| `SQUAD_CENSUS_PASSES` | `2` | Integer 1–5; seeds the number of census passes |
| `SQUAD_ALIAS_CACHE_TTL_SECONDS` | `86400` | Nonnegative alias-cache lifetime in seconds |
| `SQUAD_THEME` | `auto` | `auto` or a name from `squad theme list`; `--theme` overrides this |
| `SQUAD_MOUSE` | `on` | `off` disables mouse capture for native terminal selection |
| `SQUAD_ROUNDS` | `10` | Integer from 1 through 20; seeds `ROUNDS` only when no room value is stored |
| `SQUAD_MODEL_<NICK>` | Seven defaults below when none are set | One member per variable; valid unique nick and nonempty OpenRouter slug |
| `SQUAD_MODEL_CLAUDE` | `anthropic/claude-opus-5.5` | Default `claude` selection |
| `SQUAD_MODEL_FABLE` | `anthropic/claude-fable-5.2` | Default `fable` selection |
| `SQUAD_MODEL_OPENAI` | `openai/gpt-6.2-sol` | Default `openai` selection |
| `SQUAD_MODEL_GEMINI` | `google/gemini-4-neon` | Default `gemini` selection |
| `SQUAD_MODEL_GROK` | `x-ai/grok-4.7` | Default `grok` selection |
| `SQUAD_MODEL_MUSE` | `meta/muse-wonder` | Default `muse` selection |
| `SQUAD_MODEL_PERPLEXITY` | `perplexity/sonar-pro-search` | Default `perplexity` selection; estimates assume one web search per reply |
| `SQUAD_JUDGE_MODEL` | `baidu/ernie-5.5-flash-preview:free` | Separate summoned judge model; never creates a member; default selection is independent of custom member selections |
| `SQUAD_USER_NAME` | `the user` | Nonempty text supplied to prompts; the human remains `me` in the interface |
| `SQUAD_PERSONA_<NICK>` | Empty string | Persona for a configured member; appended after the shared room system prompt |
| `SQUAD_DAILY_MAX_USD` | `150` | Nonnegative finite number (0 allows free work only). Per-session ledger that resets each local day |
| `SQUAD_CONFIRM_USD` | `2` | Ordinary confirmation threshold in USD, rounded down to microdollars |
| `SQUAD_DEBATE_CONFIRM_USD` | `2` | Contest confirmation threshold in USD |
| `SQUAD_ROOM_WORDS` | `500` | Positive integer prompt limit |
| `SQUAD_TURN_WORDS` | `400` | Positive integer prompt limit |
| `SQUAD_FINAL_TURN_WORDS` | `500` | Positive integer prompt limit |
| `SQUAD_REASONING_EFFORT` | `medium` | `low`, `medium`, or `high` for members |
| `SQUAD_JUDGE_REASONING_EFFORT` | `high` | `low`, `medium`, or `high` for final judge calls; `judge.round` uses fixed low effort |
| `SQUAD_JUDGE_FALLBACKS` | Every configured member, in roster order | Ordered fallback member nicks for debate and standalone judge model conflicts; validate member references only when explicitly set |
| `SQUAD_PROMPTS_DIR` | Unset | Use embedded prompts when unset; otherwise validate the selected directory through Prompt pack |
| `SQUAD_DATA_DIR` | OS data directory | Linux: `~/.local/share/squad`; macOS: `~/Library/Application Support/squad` |
| `SQUAD_LOG_LEVEL` | `info` | `trace`, `debug`, `info`, `warn`, `error`, or `off` |
| `NO_COLOR` | Unset | A nonempty value disables color |
| `SQUAD_BANNERS` | `on` | `on`, `compact`, or `off`; TUI banner rendering follows TUI |
| `SQUAD_TIPS` | `on` | `on` or `off`; rotate parser-checked composer examples and keyboard tips every 8 seconds while the draft is empty. |
| `SQUAD_FX` | `full` | `full`, `lite`, or `off`; effects behavior follows TUI effects and motion; automatic lite selection applies only when unset |
| `SQUAD_GRILL_ROUNDS` | `2` | Integer from 1 through 10; seeds `GRILL_ROUNDS` only when no room value is stored |
| `SQUAD_PLAN_WORDS` | `1200` | Positive integer prompt limit for rebuilt grill plans |
| `SQUAD_REASONING_EFFORT_<NICK>` | Unset | Optional `low`, `medium`, or `high` override for a configured member |
| `SQUAD_FX_DEBUG` | Unset | `1` shows the effects-grade tag |

Optional new-mode room seeds (frozen when admitted):
- `SQUAD_NEGOTIATE_ROUNDS`: 3 by default; integer 1–6.
- `SQUAD_READBACK_ROUNDS`: 2 by default; integer 1–4.
- `SQUAD_DEBUG_ROUNDS`: 3 by default; integer 1–6.

- `SQUAD_TUNE_GENERATIONS`: 3 by default; integer 1–6.

- `SQUAD_PRD_HUMAN_REVIEW`: 0 by default; 0 (automatic save) or 1 (pause for notes).
