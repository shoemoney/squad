//! Command line: `squad` opens the one flow; `setup`, `doctor` and `theme` support it.
use crate::web::opts::{WebBind, WebOptions};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

const ABOUT: &str = "Squad opens on a start menu (Plan My Idea, Plan a New Feature, Code Review, Design Review, Start Debate, Custom debate, Open a saved plan or debate, Quit). Plan a New Feature and Code Review read a whole repository first; Design Review looks at screenshots of a page. Plan My Idea asks \"What do you want to plan?\", sends your idea to every model on your squad at the same time, \
and has each write a complete PRD. Then the Squad Leader combines them into one Ultimate PRD. \
Every PRD is saved under ./squad-prds/<idea>/. Start Debate makes two models argue a question while a third judges; the log and a summary are saved under ./squad-debates/<question>/.";

const AFTER: &str = "\
How it works:
  1. Run `squad`. Pick 💡 Plan My Idea (recommended; Enter or 1), type your idea, Enter sends it.
     🧩 Plan a New Feature (2) and 🔍 Code Review (3) read a repository first (see below). 🎨 Design Review (4) looks at screenshots of a page (see below). 🥊 Start Debate (5) and 🔧 Custom debate (6) are described below. 📂 Open a saved plan or debate (7) lists ./squad-prds/ plans and 🥊 ./squad-debates/ debates, newest first; type to filter, Enter opens, Esc goes back. 🚪 Quit is 8 or Esc.
  2. Squad shows the worst-case price and asks before spending anything.
  3. One PRD per model appears as a tab, filling in live. Tab/Shift-Tab (or the arrows) move, Enter opens one, Esc goes back.
  4. When every model has finished or failed (and at least two exist), pick the Combine tab.
  5. Once the Ultimate PRD exists, the 💥 Blow it up tab (price shown first) has every member attack it, then the
     Squad Leader rules on each defect and writes Ultimate v2 (the original is never overwritten).

Code Review and Plan a New Feature (menu items 3 and 2):
  Both start on the git root of the folder you ran squad in; change it with a type-ahead folder box. Squad builds a
  code pack: every text file (git ls-files, or a .gitignore-aware walk outside git) in the order README, manifests,
  source, tests, each under a `=== path (N lines) ===` header with numbered lines. Lockfiles, binaries, images, media,
  vendored and build folders, minified files and files over 200 KB are left out, each with its reason (s lists them).
  The pack is saved as code-pack.md with its SHA-256 and goes first in every call, marked for prompt caching. If a
  model's context window cannot hold it, you choose: swap in models that fit (recommended), leave out the tests,
  limit to some paths, or cancel. The price screen shows the worst case at full input price and a \"with caching, likely\" figure.
  🔍 Code Review: every writer writes a staff-engineer review as a PRD (wasted and missed tests, speed, architecture,
  bugs, security; each finding has path:line, an exact quote, severity, fix and payoff). The Squad Leader merges them
  against the code, and Blow it up checks the result against the pack, including NOT IN CODE findings. The final file
  is ./squad-prds/<repo>-code-review/<repo>-code-review.prd.md.
  🧩 Plan a New Feature: type the feature; each writer plans it against the real code, labelling everything NEW. An
  earlier code review of the same repo can be included as context (Ctrl+R, off by default). The final file is
  ./squad-prds/<feature>-newfeature/<feature>-newfeature.prd.md. The hand-off prompt names the repo and the final PRD.

🎨 Design Review (menu item 4):
  Type a page address (http or https, or localhost such as localhost:3000); on line 2 (Shift+Enter) you may add your
  repository folder so findings also cite path:line. Squad drives an installed Chrome or Chromium headless (set
  SQUAD_CHROME to its path; macOS and Linux locations are found on their own) and saves screenshots in
  design-evidence/: desktop 1440x900, narrow 390x844 and a tall desktop shot. Every writer must be a model that takes images
  (text-only models are swapped for the fallback on the fit screen) and scores Picaso's eight design criteria with
  findings tied to a screenshot region; anything a still cannot show (motion, hover, WebGPU state) is NOT IN EVIDENCE.
  The Squad Leader merges the reviews and Blow it up checks them. Image prices come from the model catalogue and are in
  the worst case. The final file is ./squad-prds/<site>-design-review/<site>-design-review.prd.md. No browser found:
  install Chrome or Chromium, set SQUAD_CHROME, or cancel.

Model Debate (menu items 5 and 6):
  🥊 Start Debate (5) goes straight to the question box with the defaults: GPT Sol vs Gemini Neon, judged by Opus,
  3 rounds, all on low reasoning. Ctrl+O there changes the models or rounds and keeps your question. Override the
  defaults with SQUAD_DEBATE_MODEL_A, SQUAD_DEBATE_MODEL_B, SQUAD_DEBATE_JUDGE and SQUAD_DEBATE_ROUNDS in .env.
  🔧 Custom debate (6) starts with the pickers. Pick model 1 (argues side A), model 2 (side B) and the judge from type-ahead lists (recommended picks first and
  marked), choose 1-10 rounds (3 recommended), type the question, and approve the worst-case price. Both models
  stream side by side (Tab switches sides on a narrow screen, p shows every prompt, Esc asks before stopping), then
  the judge, who sees only Debater A and Debater B, names a winner and the reveal shows who was who. The end
  screen offers Start Fresh, Save Log, Summarize and Save Log (recommended) and Exit; files go to
  ./squad-debates/<question>/<question>-debate-log.md and <question>-debate-summary.md. Shift+Y turns YOLO on or off inside a debate (Ctrl+Y on the pickers and the question box); with YOLO on the price screens are skipped and the daily cap still applies. A saved debate opens from 📂 Open a saved plan or debate with its log and summary.

Blow it up on a run you already have, with no new PRDs to pay for:
  squad --open ./squad-prds/<idea> --idea \"What you typed\"
  loads that folder's member PRDs and Ultimate PRD (no model is called); then pick 💥 Blow it up.

MCP server for coding agents (Claude Code, Codex, Cursor):
  squad mcp                                  stdio
  squad mcp --http 127.0.0.1:8790 --token-file <0600 file>
  Tools: squad_plan_idea, squad_plan_feature, squad_code_review, squad_debate, squad_design_review,
  squad_quote, squad_run_status, squad_run_result, squad_run_cancel, squad_runs_list, squad_roster.
  A paid call with no max_usd is only a quote;
  a run starts only if its complete worst case is at or below max_usd; above SQUAD_CONFIRM_USD (default $2) the
  server needs --allow-self-confirm. Run `squad mcp --help`, and see docs/mcp.md.

Configuration is the .env file in the current folder, or ~/.config/squad/.env (`squad setup` writes it).
See .env.example for every variable.";

#[derive(Parser, Debug)]
#[command(name = "squad", version, about = ABOUT, after_help = AFTER)]
pub struct Cli {
    /// Colour theme: dark, light, mono, a bundled name, or one you made with `squad theme new`.
    #[arg(long, global = true, value_name = "NAME")]
    pub theme: Option<String>,
    /// Read configuration from this file instead of ./.env or ~/.config/squad/.env.
    #[arg(long, global = true, value_name = "PATH")]
    pub env_file: Option<PathBuf>,
    /// Open a finished step 1 result folder (./squad-prds/<idea>) and skip the start menu, without calling any model, so
    /// that 💥 Blow it up can run on it. It loads the member PRDs and the Ultimate PRD (and a
    /// v2 or findings file from an earlier round, if there is one).
    #[arg(long, value_name = "FOLDER")]
    pub open: Option<PathBuf>,
    /// With --open: the idea exactly as you typed it. Without it Squad uses the folder's idea.txt,
    /// else the folder name (which loses capitals and punctuation).
    #[arg(long, value_name = "TEXT", requires = "open")]
    pub idea: Option<String>,
    /// Start in YOLO mode: plans you start this session skip the price screens (retries still
    /// ask); the daily cap still applies. Beats SET_YOLO; never written to .env.
    #[arg(short = 'y', long)]
    pub yolo: bool,
    /// Start the web front end instead of the terminal UI. `-w` or `-w local` listens on this
    /// computer only and prints a link with a one-use token; `-w all` listens on every network
    /// interface and refuses to start without --tls-cert, --tls-key, --public-origin and a token
    /// of 32 or more characters (--web-token-file). Same as `squad web [local|all]`.
    #[arg(
        short = 'w',
        long,
        value_name = "SCOPE",
        num_args = 0..=1,
        default_missing_value = "local",
        require_equals = false
    )]
    pub web: Option<WebBind>,
    #[command(flatten)]
    pub web_args: WebArgs,
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// Options for the web front end (`-w` or `squad web`). Each also has an environment variable.
#[derive(clap::Args, Debug, Default)]
pub struct WebArgs {
    /// Web: the port (default 8787 for -w local, 8443 for -w all; 0 picks a free one). Env: SQUAD_WEB_PORT.
    #[arg(long, alias = "web-port", global = true, value_name = "PORT")]
    pub port: Option<u16>,
    /// Web: do not open the browser by itself.
    #[arg(long, global = true)]
    pub no_open: bool,
    /// Web: a folder the browser may read as a repository, besides the current one (repeatable).
    #[arg(long, global = true, value_name = "DIR")]
    pub web_allow_path: Vec<PathBuf>,
    /// Web, -w all: the PEM TLS certificate. Env: SQUAD_WEB_CERT.
    #[arg(long, alias = "web-cert", global = true, value_name = "FILE")]
    pub tls_cert: Option<PathBuf>,
    /// Web, -w all: the PEM TLS private key. Env: SQUAD_WEB_KEY.
    #[arg(long, alias = "web-key", global = true, value_name = "FILE")]
    pub tls_key: Option<PathBuf>,
    /// Web, -w all: the https address people will open, for example https://squad.example.com.
    /// Env: SQUAD_WEB_ORIGIN.
    #[arg(long, alias = "web-origin", global = true, value_name = "URL")]
    pub public_origin: Option<String>,
    /// Web, -w all: a private (chmod 600) file holding the login token, 32 or more characters.
    /// Env: SQUAD_WEB_TOKEN_FILE (or SQUAD_WEB_TOKEN).
    #[arg(long, global = true, value_name = "FILE")]
    pub web_token_file: Option<PathBuf>,
}

impl WebArgs {
    /// True when any web-only option was given.
    pub fn any(&self) -> bool {
        self.port.is_some()
            || self.no_open
            || !self.web_allow_path.is_empty()
            || self.tls_cert.is_some()
            || self.tls_key.is_some()
            || self.public_origin.is_some()
            || self.web_token_file.is_some()
    }
}

impl Cli {
    /// The web scope asked for by `-w` or `squad web`, if any.
    pub fn web_scope(&self) -> Option<WebBind> {
        match &self.command {
            Some(Command::Web { scope }) => Some(scope.unwrap_or_default()),
            None => self.web,
            _ => None,
        }
    }

    /// The web options as given on the command line (the environment is read when validating).
    pub fn web_options(&self) -> WebOptions {
        let a = &self.web_args;
        WebOptions {
            bind: self.web_scope().unwrap_or_default(),
            port: a.port,
            allow_paths: a.web_allow_path.clone(),
            cert: a.tls_cert.clone(),
            key: a.tls_key.clone(),
            origin: a.public_origin.clone(),
            token_file: a.web_token_file.clone(),
            no_open: a.no_open,
            yolo: self.yolo,
        }
    }
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Opt-in native admission smoke; used by scripts/dev/cli-seat-smoke.sh.
    #[command(hide = true)]
    CliSeatSmoke {
        #[arg(long)]
        binary: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        confirm_only: bool,
        /// Muse only: run the proof for a release that has no shipped record.
        /// Produces evidence; admits nothing.
        #[arg(long)]
        qualify: bool,
    },
    /// Start the web front end (same as `squad -w [local|all]`).
    Web {
        /// `local` (default) or `all`.
        #[arg(value_enum)]
        scope: Option<WebBind>,
    },
    /// Enter your OpenRouter key and write the configuration file.
    Setup,
    /// Check the configuration; with --online also check that each model is listed with a price.
    Doctor {
        /// Fetch OpenRouter's model list and check every configured model.
        #[arg(long)]
        online: bool,
        /// Inspect optional CLI seat configuration without model calls.
        #[arg(long)]
        seats: bool,
        /// Prove a pinned CLI version (spends plan quota only after consent).
        #[arg(long, requires = "seats", value_name = "KIND")]
        prove: Option<String>,
    },
    /// Run the MCP server so coding agents (Claude Code, Codex, Cursor) can use every mode.
    #[command(after_help = MCP_AFTER)]
    Mcp(McpArgs),
    /// List or create colour themes.
    Theme {
        #[command(subcommand)]
        command: ThemeCommand,
    },
}

const MCP_AFTER: &str = "\
Examples:
  squad --env-file ~/.config/squad/.env mcp
  squad mcp --allow-path ~/code
  squad mcp --http 127.0.0.1:8790 --token-file ~/.config/squad/mcp.token

Tools: squad_plan_idea, squad_plan_feature, squad_code_review, squad_debate, squad_design_review (each returns a runId at once),
squad_quote (read-only price and fit check), squad_run_status, squad_run_result, squad_run_cancel,
squad_runs_list, squad_roster.

Money: with no max_usd a paid call is a quote only. A run starts only if its complete worst case is at or
below max_usd. Above SQUAD_CONFIRM_USD (default $2) it also needs --allow-self-confirm. SQUAD_DAILY_MAX_USD
always applies. MCP runs never use YOLO. See docs/mcp.md and docs/mcp-clients.md.";

#[derive(clap::Args, Debug)]
pub struct McpArgs {
    /// Allow local plan seats with per-call consent and max_usd (stdio only).
    #[arg(long, conflicts_with = "http")]
    pub allow_cli: bool,
    /// Let clients start runs whose worst case is above SQUAD_CONFIRM_USD (default $2). Without it they are refused.
    #[arg(long)]
    pub allow_self_confirm: bool,
    /// Serve Streamable HTTP on this loopback address instead of stdio.
    #[arg(long, value_name = "ADDR")]
    pub http: Option<std::net::SocketAddr>,
    /// Permit a non-loopback listener. Needs an HTTPS --public-url and a TLS proxy in front.
    #[arg(long, requires = "http")]
    pub allow_remote: bool,
    /// Folders clients may read with repo_path (repeatable). Default: the folder you start it in.
    #[arg(long, value_name = "DIR")]
    pub allow_path: Vec<PathBuf>,
    /// Bearer token file for HTTP (a private 0600 file). Default: mcp-http.token in the data folder, created on first use.
    #[arg(long, value_name = "FILE", requires = "http")]
    pub token_file: Option<PathBuf>,
    /// The client-facing HTTPS /mcp URL when a TLS proxy fronts the server.
    #[arg(long, value_name = "URL", requires = "http")]
    pub public_url: Option<reqwest::Url>,
}

#[derive(Subcommand, Debug)]
pub enum ThemeCommand {
    /// List the available themes.
    List,
    /// Create an editable theme file.
    New {
        name: String,
        /// Start from this theme.
        #[arg(long, default_value = "dark")]
        from: String,
    },
}

#[cfg(test)]
mod mcp_seat_flags_tests {
    use super::*;
    use clap::Parser;
    #[test]
    fn allow_cli_with_http_is_a_parse_refusal() {
        assert!(Cli::try_parse_from(["squad", "mcp", "--allow-cli"]).is_ok());
        assert!(
            Cli::try_parse_from(["squad", "mcp", "--allow-cli", "--http", "127.0.0.1:8790"])
                .is_err()
        );
    }
}
