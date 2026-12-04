# 🧭 Command-line reference

<!-- cli-capture-identity -->Help snapshot captured from the release-mode `squad-cli` executable at source revision `61613deb0`, reporting `0.9.0-beta.1`. This is a historical capture, not current-trunk help.<!-- /cli-capture-identity --> Expand any command for its exact arguments,
options, defaults, aliases and examples. Boolean flags default to off unless help says
otherwise. Interactive setup and screen commands require a terminal.

## 🗺️ Contents

| Start and inspect | Work and export | Configure and integrate |
| --- | --- | --- |
| [Root options](#squad) | [Send](#squad-send) | [Setup](#squad-setup) |
| [Modes](#squad-modes) | [Plan](#squad-run) | [Themes](#squad-theme) |
| [Sessions](#squad-sessions) | [Exports](#squad-export) | [MCP](#squad-mcp) |
| [Doctor](#squad-doctor) | [Models](#squad-models) | [Catalog](#squad-catalog) |
| [Session management](#session-management) | [Completions](#squad-completions) | [Manual](#squad-man) |

```mermaid
mindmap
  root((squad))
    Inspect
    Work
    Configure
    Integrate
```

| Exit | Meaning |
| --- | --- |
| `0` | Success |
| `1` | Operation failed, including doctor check failure |
| `2` | Invalid usage |
| `3` | Configuration or credentials |
| `4` | Storage or session |
| `5` | Unavailable provider |
| `6` | Budget refusal |
| `7` | Provider account daily free allowance paused the run; resume after the reported reset |
| `130` | Interrupted |

🧪 [Run the examples without provider calls](cli-offline-examples.md).
`doctor` supports headless terminals and reports fullscreen suitability separately.

<a id="squad"></a>

## 🧰 `squad`

| Command | Purpose |
| --- | --- |
| [`squad`](#squad) | Chat with a team of models, or manage saved sessions |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Chat with a team of models, or manage saved sessions

Usage: squad [OPTIONS] [COMMAND]

Commands:
  completions  Print a shell completion script without loading configuration
  man          Print the squad manual page in roff format
  modes        List available modes without configuration or provider calls
  run          Create a plan without opening the interactive screen
  theme        List themes or create a custom TOML theme
  setup        Set up an OpenRouter key and choose a team of models
  mcp          Serve tools to MCP clients using standard input/output or authenticated HTTP
  send         Send one message to a saved session without opening the screen
  export       Export saved conversation or contest results without starting model calls
  catalog      List free models from the local cache or public catalog
  models       List the configured models in team order
  sessions     List, rename or delete saved sessions (files are kept unless requested)
  doctor       Check local setup and show a labelled result and fix for each problem
  help         Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
      --mcp-http <ADDR>        Serve MCP over authenticated HTTP (shortcut for mcp --http ADDR)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad                     Start a new interactive session
  squad -r                  Resume the newest session
  squad -r <session-id>     Resume a selected session
  squad sessions            List sessions and their ids
  squad send '@all hello'   Send to the newest session
  squad doctor              Check setup without opening a room

Exit codes: 0 success; 1 operation failed; 2 usage; 3 configuration/credentials; 4 storage/session; 5 unavailable/provider; 6 budget refusal; 130 interrupted
```

</details>

<a id="squad-completions"></a>

## 🧰 `squad completions`

| Command | Purpose |
| --- | --- |
| [`squad completions`](#squad-completions) | Print a shell completion script without loading configuration |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Print a shell completion script without loading configuration

Usage: squad completions [OPTIONS] <SHELL>

Arguments:
  <SHELL>  Shell to generate completions for [possible values: bash, zsh, fish]

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad completions bash > squad.bash
  squad completions zsh > _squad
  squad completions fish > squad.fish
```

</details>

<a id="squad-man"></a>

## 🧰 `squad man`

| Command | Purpose |
| --- | --- |
| [`squad man`](#squad-man) | Print the squad manual page in roff format |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Print the squad manual page in roff format

Usage: squad man [OPTIONS]

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad man > squad.1
```

</details>

<a id="squad-modes"></a>

## 🧰 `squad modes`

| Command | Purpose |
| --- | --- |
| [`squad modes`](#squad-modes) | List available modes without configuration or provider calls |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
List available modes without configuration or provider calls

Usage: squad modes [OPTIONS]

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad modes
  squad modes --json
```

</details>

<a id="squad-run"></a>

## 🧰 `squad run`

| Command | Purpose |
| --- | --- |
| [`squad run`](#squad-run) | Create a plan without opening the interactive screen |
| [`squad run plan`](#squad-run-plan) | Draft, critique and revise a plan, then save a product requirements document |
| [`squad run help`](#squad-run-help) | Create a plan without opening the interactive screen |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Create a plan without opening the interactive screen

Usage: squad run [OPTIONS] <COMMAND>

Commands:
  plan  Draft, critique and revise a plan, then save a product requirements document
  help  Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad run plan 'Build a task service' -o service-prd.md
```

</details>

<a id="squad-run-plan"></a>

## 🧰 `squad run plan`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Draft, critique and revise a plan, then save a product requirements document

Usage: squad run plan [OPTIONS] [GOAL]

Arguments:
  [GOAL]  Goal to plan, or - for stdin

Options:
      --file <FILE>            Read the goal from a UTF-8 file; - reads stdin (default: goal argument)
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <OUTPUT>        Output file ending in -prd.md (default: saved result path)
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad run plan 'Build a task service' -o service-prd.md
  squad run plan --file goal.txt --json
```

</details>

<a id="squad-run-help"></a>

## 🧰 `squad run help`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Create a plan without opening the interactive screen

Usage: squad run [OPTIONS] <COMMAND>

Commands:
  plan  Draft, critique and revise a plan, then save a product requirements document
  help  Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad run plan 'Build a task service' -o service-prd.md
```

</details>

<a id="squad-theme"></a>

## 🧰 `squad theme`

| Command | Purpose |
| --- | --- |
| [`squad theme`](#squad-theme) | List themes or create a custom TOML theme |
| [`squad theme list`](#squad-theme-list) | Print built-in and custom theme names without opening a room |
| [`squad theme new`](#squad-theme-new) | Create a TOML starter without replacing an existing file |
| [`squad theme help`](#squad-theme-help) | List themes or create a custom TOML theme |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
List themes or create a custom TOML theme

Usage: squad theme [OPTIONS] <COMMAND>

Commands:
  list  Print built-in and custom theme names without opening a room
  new   Create a TOML starter without replacing an existing file
  help  Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad theme list
  squad theme new my-theme --from dracula
```

</details>

<a id="squad-theme-list"></a>

## 🧰 `squad theme list`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Print built-in and custom theme names without opening a room

Usage: squad theme list [OPTIONS]

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad theme list
```

</details>

<a id="squad-theme-new"></a>

## 🧰 `squad theme new`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Create a TOML starter without replacing an existing file

Usage: squad theme new [OPTIONS] <NAME>

Arguments:
  <NAME>  New theme name: lowercase letters, digits, hyphens or underscores

Options:
      --from <FROM>            Built-in palette to inherit and copy into the starter [default: dracula]
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad theme new my-theme --from dracula
  squad --theme my-theme
```

</details>

<a id="squad-theme-help"></a>

## 🧰 `squad theme help`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
List themes or create a custom TOML theme

Usage: squad theme [OPTIONS] <COMMAND>

Commands:
  list  Print built-in and custom theme names without opening a room
  new   Create a TOML starter without replacing an existing file
  help  Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad theme list
  squad theme new my-theme --from dracula
```

</details>

<a id="squad-setup"></a>

## 🧰 `squad setup`

| Command | Purpose |
| --- | --- |
| [`squad setup`](#squad-setup) | Set up an OpenRouter key and choose a team of models |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Set up an OpenRouter key and choose a team of models

Usage: squad setup [OPTIONS]

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad setup
  squad setup --env-file ~/.config/squad/.env
```

</details>

<a id="squad-mcp"></a>

## 🧰 `squad mcp`

| Command | Purpose |
| --- | --- |
| [`squad mcp`](#squad-mcp) | Serve tools to MCP clients using standard input/output or authenticated HTTP |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Serve tools to MCP clients using standard input/output or authenticated HTTP

Usage: squad mcp [OPTIONS]

Options:
      --allow-self-confirm
          Allow MCP clients to approve paid runs without human confirmation in the TUI
      --json
          Emit versioned JSON for programs; never prompt
      --http <ADDR>
          Listen on this loopback HTTP address (default: standard input/output) [alias: --mcp-http]
      --plain
          Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --allow-remote
          Explicitly permit a non-loopback listener. Keep bearer authentication and use TLS off-host
      --quiet
          Suppress human command output and progress (JSON results remain available)
      --allow-path <DIR>
          Allow mode tools to read files under this directory (repeatable; default: working directory only)
      --theme <THEME>
          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert
          Use compact decision menus (default: saved preference)
      --token-file <TOKEN_FILE>
          Private HTTP token file (default: generated in session data directory)
      --guided
          Show guided decision menus (default: saved preference)
      --public-url <PUBLIC_URL>
          Client-facing HTTPS /mcp URL behind a TLS proxy (required for OAuth)
      --no-ping
          Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --oauth-issuer <OAUTH_ISSUER>
          External OAuth issuer that signs access tokens for this server
      --oauth-audience <OAUTH_AUDIENCE>
          Dedicated OAuth access-token audience for Squad
      --ping
          Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
      --oauth-subject <OAUTH_SUBJECT>
          Exact owner subject authorized to use this single-owner room
  -r, --resume [<session-id>]
          Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>
          Load this environment file (default: project .env, then user config)
      --data-dir <path>
          Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>
          Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies
          Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update
          Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help
          Print help
  -V, --version
          Print version

Examples:
  squad mcp
  squad -r <session-id> mcp
  squad mcp --http 127.0.0.1:8790 --token-file /private/token
  squad mcp --http 127.0.0.1:8790 --public-url https://squad.example/mcp --oauth-issuer https://issuer.example --oauth-audience squad --oauth-subject owner
```

</details>

<a id="squad-send"></a>

## 🧰 `squad send`

| Command | Purpose |
| --- | --- |
| [`squad send`](#squad-send) | Send one message to a saved session without opening the screen |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Send one message to a saved session without opening the screen

Usage: squad send [OPTIONS] [message]

Arguments:
  [message]  Message with recipients, for example @all hello

Options:
      --json
          Emit versioned JSON for programs; never prompt
      --tournament-entry-tokens <TOURNAMENT_ENTRY_TOKENS>
          Limit tokens per tournament entry (default: configured limit; range: 256..8192)
      --file <path>
          Read the message from a UTF-8 file; - reads stdin (default: message argument)
      --plain
          Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet
          Suppress human command output and progress (JSON results remain available)
      --quote <seq>
          Quote up to 12 saved messages by sequence number
      --theme <THEME>
          Colour theme (default: configured theme or automatic; see squad theme list)
      --yes
          Approve the proposed run without prompting
      --expert
          Use compact decision menus (default: saved preference)
      --verbose
          Include additional progress; internal event payloads require --json
      --guided
          Show guided decision menus (default: saved preference)
      --no-wait
          Save the message and exit before replies finish (default: wait for replies)
      --no-ping
          Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping
          Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]
          Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>
          Load this environment file (default: project .env, then user config)
      --data-dir <path>
          Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>
          Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies
          Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update
          Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help
          Print help
  -V, --version
          Print version

Examples:
  squad send '@all hello'
  squad -r <session-id> send '@all hello' --json
```

</details>

<a id="squad-export"></a>

## 🧰 `squad export`

| Command | Purpose |
| --- | --- |
| [`squad export`](#squad-export) | Export saved conversation or contest results without starting model calls |
| [`squad export room`](#squad-export-room) | Save the session transcript as Markdown |
| [`squad export debate`](#squad-export-debate) | Save a debate result by run ID as Markdown |
| [`squad export grill`](#squad-export-grill) | Save a grill result by run ID as Markdown |
| [`squad export tournament`](#squad-export-tournament) | Save a tournament result by run ID as Markdown |
| [`squad export census`](#squad-export-census) | Save a census result by run ID as Markdown |
| [`squad export crosscheck`](#squad-export-crosscheck) | Save a crosscheck result by run ID as Markdown |
| [`squad export survey`](#squad-export-survey) | Save a survey result by run ID as Markdown |
| [`squad export probe`](#squad-export-probe) | Save a probe result by run ID as Markdown |
| [`squad export forge`](#squad-export-forge) | Save a forge result by run ID as Markdown |
| [`squad export tune`](#squad-export-tune) | Save a tune result by run ID as Markdown |
| [`squad export bass_ackwards_prd`](#squad-export-bass_ackwards_prd) | Save a bass ackwards prd result by run ID as Markdown |
| [`squad export forecast`](#squad-export-forecast) | Save a forecast result by run ID as Markdown |
| [`squad export decide`](#squad-export-decide) | Save a decide result by run ID as Markdown |
| [`squad export negotiate`](#squad-export-negotiate) | Save a negotiate result by run ID as Markdown |
| [`squad export blow_it_up`](#squad-export-blow_it_up) | Save a blow it up result by run ID as Markdown |
| [`squad export negative_nancy`](#squad-export-negative_nancy) | Save a negative nancy result by run ID as Markdown |
| [`squad export readback`](#squad-export-readback) | Save a readback result by run ID as Markdown |
| [`squad export debug`](#squad-export-debug) | Save a debug result by run ID as Markdown |
| [`squad export trace`](#squad-export-trace) | Save a trace result by run ID as Markdown |
| [`squad export rank`](#squad-export-rank) | Save a rank result by run ID as Markdown |
| [`squad export help`](#squad-export-help) | Export saved conversation or contest results without starting model calls |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Export saved conversation or contest results without starting model calls

Usage: squad export [OPTIONS] <COMMAND>

Commands:
  room               Save the session transcript as Markdown
  debate             Save a debate result by run ID as Markdown
  grill              Save a grill result by run ID as Markdown
  tournament         Save a tournament result by run ID as Markdown
  census             Save a census result by run ID as Markdown
  crosscheck         Save a crosscheck result by run ID as Markdown
  survey             Save a survey result by run ID as Markdown
  probe              Save a probe result by run ID as Markdown
  forge              Save a forge result by run ID as Markdown
  tune               Save a tune result by run ID as Markdown
  bass_ackwards_prd  Save a bass ackwards prd result by run ID as Markdown
  forecast           Save a forecast result by run ID as Markdown
  decide             Save a decide result by run ID as Markdown
  negotiate          Save a negotiate result by run ID as Markdown
  blow_it_up         Save a blow it up result by run ID as Markdown
  negative_nancy     Save a negative nancy result by run ID as Markdown
  readback           Save a readback result by run ID as Markdown
  debug              Save a debug result by run ID as Markdown
  trace              Save a trace result by run ID as Markdown
  rank               Save a rank result by run ID as Markdown
  help               Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export room
  squad -r <session-id> export room -o transcript.md
```

</details>

<a id="squad-export-room"></a>

## 🧰 `squad export room`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save the session transcript as Markdown

Usage: squad export room [OPTIONS]

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export room
```

</details>

<a id="squad-export-debate"></a>

## 🧰 `squad export debate`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a debate result by run ID as Markdown

Usage: squad export debate [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export debate <contest-id>
```

</details>

<a id="squad-export-grill"></a>

## 🧰 `squad export grill`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a grill result by run ID as Markdown

Usage: squad export grill [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export grill <contest-id>
```

</details>

<a id="squad-export-tournament"></a>

## 🧰 `squad export tournament`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a tournament result by run ID as Markdown

Usage: squad export tournament [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export tournament <contest-id>
```

</details>

<a id="squad-export-census"></a>

## 🧰 `squad export census`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a census result by run ID as Markdown

Usage: squad export census [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export census <contest-id>
```

</details>

<a id="squad-export-crosscheck"></a>

## 🧰 `squad export crosscheck`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a crosscheck result by run ID as Markdown

Usage: squad export crosscheck [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export crosscheck <contest-id>
```

</details>

<a id="squad-export-survey"></a>

## 🧰 `squad export survey`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a survey result by run ID as Markdown

Usage: squad export survey [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export survey <contest-id>
```

</details>

<a id="squad-export-probe"></a>

## 🧰 `squad export probe`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a probe result by run ID as Markdown

Usage: squad export probe [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export probe <contest-id>
```

</details>

<a id="squad-export-forge"></a>

## 🧰 `squad export forge`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a forge result by run ID as Markdown

Usage: squad export forge [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export forge <contest-id>
```

</details>

<a id="squad-export-tune"></a>

## 🧰 `squad export tune`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a tune result by run ID as Markdown

Usage: squad export tune [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export tune <contest-id>
```

</details>

<a id="squad-export-bass_ackwards_prd"></a>

## 🧰 `squad export bass_ackwards_prd`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a bass ackwards prd result by run ID as Markdown

Usage: squad export bass_ackwards_prd [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export bass_ackwards_prd <contest-id>
```

</details>

<a id="squad-export-forecast"></a>

## 🧰 `squad export forecast`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a forecast result by run ID as Markdown

Usage: squad export forecast [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export forecast <contest-id>
```

</details>

<a id="squad-export-decide"></a>

## 🧰 `squad export decide`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a decide result by run ID as Markdown

Usage: squad export decide [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export decide <contest-id>
```

</details>

<a id="squad-export-negotiate"></a>

## 🧰 `squad export negotiate`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a negotiate result by run ID as Markdown

Usage: squad export negotiate [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export negotiate <contest-id>
```

</details>

<a id="squad-export-blow_it_up"></a>

## 🧰 `squad export blow_it_up`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a blow it up result by run ID as Markdown

Usage: squad export blow_it_up [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export blow_it_up <contest-id>
```

</details>

<a id="squad-export-negative_nancy"></a>

## 🧰 `squad export negative_nancy`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a negative nancy result by run ID as Markdown

Usage: squad export negative_nancy [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export negative_nancy <contest-id>
```

</details>

<a id="squad-export-readback"></a>

## 🧰 `squad export readback`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a readback result by run ID as Markdown

Usage: squad export readback [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export readback <contest-id>
```

</details>

<a id="squad-export-debug"></a>

## 🧰 `squad export debug`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a debug result by run ID as Markdown

Usage: squad export debug [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export debug <contest-id>
```

</details>

<a id="squad-export-trace"></a>

## 🧰 `squad export trace`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a trace result by run ID as Markdown

Usage: squad export trace [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export trace <contest-id>
```

</details>

<a id="squad-export-rank"></a>

## 🧰 `squad export rank`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Save a rank result by run ID as Markdown

Usage: squad export rank [OPTIONS] <contest-id>

Arguments:
  <contest-id>  Contest ID to export

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export rank <contest-id>
```

</details>

<a id="squad-export-help"></a>

## 🧰 `squad export help`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Export saved conversation or contest results without starting model calls

Usage: squad export [OPTIONS] <COMMAND>

Commands:
  room               Save the session transcript as Markdown
  debate             Save a debate result by run ID as Markdown
  grill              Save a grill result by run ID as Markdown
  tournament         Save a tournament result by run ID as Markdown
  census             Save a census result by run ID as Markdown
  crosscheck         Save a crosscheck result by run ID as Markdown
  survey             Save a survey result by run ID as Markdown
  probe              Save a probe result by run ID as Markdown
  forge              Save a forge result by run ID as Markdown
  tune               Save a tune result by run ID as Markdown
  bass_ackwards_prd  Save a bass ackwards prd result by run ID as Markdown
  forecast           Save a forecast result by run ID as Markdown
  decide             Save a decide result by run ID as Markdown
  negotiate          Save a negotiate result by run ID as Markdown
  blow_it_up         Save a blow it up result by run ID as Markdown
  negative_nancy     Save a negative nancy result by run ID as Markdown
  readback           Save a readback result by run ID as Markdown
  debug              Save a debug result by run ID as Markdown
  trace              Save a trace result by run ID as Markdown
  rank               Save a rank result by run ID as Markdown
  help               Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
  -o, --output <file>          Write UTF-8 markdown to that path and print the resulting path
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad export room
  squad -r <session-id> export room -o transcript.md
```

</details>

<a id="squad-catalog"></a>

## 🧰 `squad catalog`

| Command | Purpose |
| --- | --- |
| [`squad catalog`](#squad-catalog) | List free models from the local cache or public catalog |
| [`squad catalog prove`](#squad-catalog-prove) | Validate ballot, attack, ruling and revise contracts; use --json for the catalog patch |
| [`squad catalog help`](#squad-catalog-help) | List free models from the local cache or public catalog |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
List free models from the local cache or public catalog

Usage: squad catalog [OPTIONS] [COMMAND]

Commands:
  prove  Validate ballot, attack, ruling and revise contracts; use --json for the catalog patch
  help   Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --refresh                Ignore both one-day caches (the off switch still wins)
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad catalog
  squad catalog --refresh
  squad --no-catalog-update catalog
Cached for one day. Set SQUAD_CATALOG=off in config or environment to disable fetches. Public catalog requests send no user data.
Proven models passed recorded ballot, attack, ruling and revision checks. Ready models passed your ballot check within seven days.
```

</details>

<a id="squad-catalog-prove"></a>

## 🧰 `squad catalog prove`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Validate ballot, attack, ruling and revise contracts; use --json for the catalog patch

Usage: squad catalog prove [OPTIONS] <--free|--cheap|model-id>

Arguments:
  [model-id]...  Exact provider model IDs to prove instead of an inventory selector

Options:
      --free                   Test current free models without paid generations
      --json                   Emit versioned JSON for programs; never prompt
      --cheap                  Include models with combined input/output text cost at most $2 per million tokens
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --max-usd <MAX_USD>      Maximum proof spend in USD (default: 0 for free models; required for paid models)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad catalog prove --free
  squad catalog prove --cheap --max-usd 0.25
  squad catalog prove vendor/model --max-usd 0.05
Cheap means input + output prices total at most $2 per million tokens. Paid proof requires --max-usd. No catalog file is changed.
```

</details>

<a id="squad-catalog-help"></a>

## 🧰 `squad catalog help`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
List free models from the local cache or public catalog

Usage: squad catalog [OPTIONS] [COMMAND]

Commands:
  prove  Validate ballot, attack, ruling and revise contracts; use --json for the catalog patch
  help   Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --refresh                Ignore both one-day caches (the off switch still wins)
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad catalog
  squad catalog --refresh
  squad --no-catalog-update catalog
Cached for one day. Set SQUAD_CATALOG=off in config or environment to disable fetches. Public catalog requests send no user data.
Proven models passed recorded ballot, attack, ruling and revision checks. Ready models passed your ballot check within seven days.
```

</details>

<a id="squad-models"></a>

## 🧰 `squad models`

| Command | Purpose |
| --- | --- |
| [`squad models`](#squad-models) | List the configured models in team order |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
List the configured models in team order

Usage: squad models [OPTIONS]

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad models
Proven models passed recorded ballot, attack, ruling and revision checks. Ready models passed your ballot check within seven days.
```

</details>

<a id="squad-sessions"></a>

## 🧰 `squad sessions`

| Command | Purpose |
| --- | --- |
| [`squad sessions`](#squad-sessions) | List, rename or delete saved sessions (files are kept unless requested) |
| [`squad sessions list`](#squad-sessions-list) | List saved sessions (also the default for `squad sessions`) |
| [`squad sessions rename`](#squad-sessions-rename) | Change a display name without rewriting conversation history |
| [`squad sessions delete`](#squad-sessions-delete) | Delete conversation data, retaining daily spend and exported files |
| [`squad sessions help`](#squad-sessions-help) | List, rename or delete saved sessions (files are kept unless requested) |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
List, rename or delete saved sessions (files are kept unless requested)

Usage: squad sessions [OPTIONS] [COMMAND]

Commands:
  list    List saved sessions (also the default for `squad sessions`)
  rename  Change a display name without rewriting conversation history
  delete  Delete conversation data, retaining daily spend and exported files
  help    Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad sessions list --json
  squad sessions rename <short-id> "Project notes"
  squad sessions delete <short-id> --yes
  squad sessions delete <short-id> --yes --with-files
Deletion keeps daily spend and external exports. Without --yes, a terminal confirmation is required. Names contain 1 to 256 characters.
```

</details>

<a id="squad-sessions-list"></a>

## 🧰 `squad sessions list`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
List saved sessions (also the default for `squad sessions`)

Usage: squad sessions list [OPTIONS]

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad sessions list
  squad sessions list --json
```

</details>

<a id="squad-sessions-rename"></a>

## 🧰 `squad sessions rename`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Change a display name without rewriting conversation history

Usage: squad sessions rename [OPTIONS] <ID> <NAME>

Arguments:
  <ID>    Saved session UUID or unique prefix of at least 8 characters
  <NAME>  New display name (1 to 256 characters; quote names containing spaces)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad sessions rename <short-id> "Project notes"
  squad sessions rename <short-id> "Project notes" --json
```

</details>

<a id="squad-sessions-delete"></a>

## 🧰 `squad sessions delete`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Delete conversation data, retaining daily spend and exported files

Usage: squad sessions delete [OPTIONS] <ID>

Arguments:
  <ID>  Saved session UUID or unique prefix of at least 8 characters

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --yes                    Confirm deletion without a terminal prompt (required for scripts)
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --with-files             Also remove files inside the session directory; external exports stay
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad sessions delete <short-id>
  squad sessions delete <short-id> --yes --json
  squad sessions delete <short-id> --yes --with-files
Enter keeps the session at the terminal prompt. JSON never prompts and requires --yes. Daily spend and external exports are retained.
```

</details>

<a id="squad-sessions-help"></a>

## 🧰 `squad sessions help`

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
List, rename or delete saved sessions (files are kept unless requested)

Usage: squad sessions [OPTIONS] [COMMAND]

Commands:
  list    List saved sessions (also the default for `squad sessions`)
  rename  Change a display name without rewriting conversation history
  delete  Delete conversation data, retaining daily spend and exported files
  help    Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad sessions list --json
  squad sessions rename <short-id> "Project notes"
  squad sessions delete <short-id> --yes
  squad sessions delete <short-id> --yes --with-files
Deletion keeps daily spend and external exports. Without --yes, a terminal confirmation is required. Names contain 1 to 256 characters.
```

</details>

<a id="squad-doctor"></a>

## 🧰 `squad doctor`

| Command | Purpose |
| --- | --- |
| [`squad doctor`](#squad-doctor) | Check local setup and show a labelled result and fix for each problem |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Check local setup and show a labelled result and fix for each problem

Usage: squad doctor [OPTIONS]

Options:
      --env                    Additionally print every supported variable, its default, effective nonsecret value, and source
      --json                   Emit versioned JSON for programs; never prompt
      --online                 Check free OpenRouter catalog and key endpoints (never generate)
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --setup-status           Append a stable SQUAD_DOCTOR_STATUS=ready|missing_api_key|failed line for installers
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad doctor
  squad doctor --env
  squad doctor --online
```

</details>

<a id="squad-help"></a>

## 🧰 `squad help`

| Command | Purpose |
| --- | --- |
| [`squad help`](#squad-help) | Chat with a team of models, or manage saved sessions |

<details>
<summary>📖 Arguments, flags and examples</summary>

```text
Chat with a team of models, or manage saved sessions

Usage: squad [OPTIONS] [COMMAND]

Commands:
  completions  Print a shell completion script without loading configuration
  man          Print the squad manual page in roff format
  modes        List available modes without configuration or provider calls
  run          Create a plan without opening the interactive screen
  theme        List themes or create a custom TOML theme
  setup        Set up an OpenRouter key and choose a team of models
  mcp          Serve tools to MCP clients using standard input/output or authenticated HTTP
  send         Send one message to a saved session without opening the screen
  export       Export saved conversation or contest results without starting model calls
  catalog      List free models from the local cache or public catalog
  models       List the configured models in team order
  sessions     List, rename or delete saved sessions (files are kept unless requested)
  doctor       Check local setup and show a labelled result and fix for each problem
  help         Print this message or the help of the given subcommand(s)

Options:
      --json                   Emit versioned JSON for programs; never prompt
      --plain                  Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)
      --quiet                  Suppress human command output and progress (JSON results remain available)
      --theme <THEME>          Colour theme (default: configured theme or automatic; see squad theme list)
      --expert                 Use compact decision menus (default: saved preference)
      --guided                 Show guided decision menus (default: saved preference)
      --no-ping                Skip startup reachability requests (default: configured ping policy) [alias: --skip-ping]
      --ping                   Check every model even if it passed recently (default: reuse recent checks) [alias: --force-ping]
  -r, --resume [<session-id>]  Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix
      --env-file <path>        Load this environment file (default: project .env, then user config)
      --data-dir <path>        Use this data directory (default: SQUAD_DATA_DIR or platform data directory)
      --bus-log <file>         Write message delivery diagnostics as JSON lines (default: no file)
      --bus-log-bodies         Include human-visible message bodies in bus diagnostics; requires --bus-log
      --no-catalog-update      Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)
      --mcp-http <ADDR>        Serve MCP over authenticated HTTP (shortcut for mcp --http ADDR)
  -h, --help                   Print help
  -V, --version                Print version

Examples:
  squad                     Start a new interactive session
  squad -r                  Resume the newest session
  squad -r <session-id>     Resume a selected session
  squad sessions            List sessions and their ids
  squad send '@all hello'   Send to the newest session
  squad doctor              Check setup without opening a room

Exit codes: 0 success; 1 operation failed; 2 usage; 3 configuration/credentials; 4 storage/session; 5 unavailable/provider; 6 budget refusal; 130 interrupted
```

</details>

<a id="session-management-10"></a>
<a id="session-management"></a>

## 🗂️ Session management

List, rename and delete saved sessions from the shell or the session picker.
See [session management](session-management.md) for file retention and recovery.

| Command | Arguments and flags | Behavior |
| --- | --- | --- |
| `squad sessions` | `--json` | List saved sessions; equivalent to `sessions list` |
| `squad sessions list` | `--json` | List sessions, newest first |
| `squad sessions rename <ID> <NAME>` | Quote names containing spaces | Trim and save a display name without rewriting conversation history |
| `squad sessions delete <ID>` | `--yes`, `--with-files`, `--json` | Delete the conversation; retain daily spend and external exports |

IDs are saved UUIDs or unique prefixes of at least eight characters. An empty,
unknown or ambiguous ID is refused. Names require 1 to 256 characters after trimming
and no control characters. JSON success has `schemaVersion: 1`,
`type: "session.updated"` and a `message`.

```sh
squad sessions list --json
# Replace SESSION_ID with an ID from the list.
squad sessions rename SESSION_ID "Project notes" --json
squad sessions delete SESSION_ID --yes --json
# To remove files inside the session directory as well:
squad sessions delete SESSION_ID --yes --with-files
```

Deletion without `--yes` prompts only with terminal stdin and stderr and without
`--json`. Type `delete` to confirm; Enter keeps the session. JSON and scripts
require `--yes`. Close a session before deleting it. Default deletion keeps session
files, and `--with-files` removes that session directory. Exports outside it remain.
The retired ledger preserves spend history. See [data lifecycle](data-compatibility.md).

In the picker (`/sessions` or **Sessions** in the palette), `r` edits the display
name, Enter saves and Esc cancels. `d` or Delete opens a choice with **Keep** selected
first, followed by conversation deletion with files kept or session files removed.
Switch away before deleting the current session. Finish or stop active work and
cancel pending plans before switching.

## 🔧 Maintaining this reference

Generated by `scripts/generate-cli-reference.py` using
`scripts/cli-reference-template.md.in`. Edit that template for navigation and prose;
help blocks are captured from every command in the executable. Regenerate with
`python3 scripts/generate-cli-reference.py --binary target/debug/squad` and verify
with the same command plus `--check`. The full-page freshness check also verifies
completion scripts and the manual page.

For a prose-only update around the labelled historical capture, use
`python3 scripts/generate-cli-reference.py --refresh-template`; this does not refresh help blocks or distribution assets.
