//! Command line: `squad` opens the one flow; `setup`, `doctor` and `theme` support it.
use clap::{Parser, Subcommand};
use std::path::PathBuf;

const ABOUT: &str = "Squad opens on a start menu (Plan My Idea, Plan a New Feature, Code Review, Start Debate, Custom debate, Open a saved plan or debate, Quit). Plan a New Feature and Code Review read a whole repository first. Plan My Idea asks \"What do you want to plan?\", sends your idea to every model on your squad at the same time, \
and has each write a complete PRD. Then the Squad Leader combines them into one Ultimate PRD. \
Every PRD is saved under ./squad-prds/<idea>/. Start Debate makes two models argue a question while a third judges; the log and a summary are saved under ./squad-debates/<question>/.";

const AFTER: &str = "\
How it works:
  1. Run `squad`. Pick 💡 Plan My Idea (recommended; Enter or 1), type your idea, Enter sends it.
     🧩 Plan a New Feature (2) and 🔍 Code Review (3) read a repository first (see below). 🥊 Start Debate (4) and 🔧 Custom debate (5) are described below. 📂 Open a saved plan or debate (6) lists ./squad-prds/ plans and 🥊 ./squad-debates/ debates, newest first; type to filter, Enter opens, Esc goes back. 🚪 Quit is 7 or Esc.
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

Model Debate (menu items 4 and 5):
  🥊 Start Debate (4) goes straight to the question box with the defaults: GPT Sol vs Gemini Neon, judged by Opus,
  3 rounds, all on low reasoning. Ctrl+O there changes the models or rounds and keeps your question. Override the
  defaults with SQUAD_DEBATE_MODEL_A, SQUAD_DEBATE_MODEL_B, SQUAD_DEBATE_JUDGE and SQUAD_DEBATE_ROUNDS in .env.
  🔧 Custom debate (5) starts with the pickers. Pick model 1 (argues side A), model 2 (side B) and the judge from type-ahead lists (recommended picks first and
  marked), choose 1-10 rounds (3 recommended), type the question, and approve the worst-case price. Both models
  stream side by side (Tab switches sides on a narrow screen, p shows every prompt, Esc asks before stopping), then
  the judge, who sees only Debater A and Debater B, names a winner and the reveal shows who was who. The end
  screen offers Start Fresh, Save Log, Summarize and Save Log (recommended) and Exit; files go to
  ./squad-debates/<question>/<question>-debate-log.md and <question>-debate-summary.md. Shift+Y turns YOLO on or off inside a debate (Ctrl+Y on the pickers and the question box); with YOLO on the price screens are skipped and the daily cap still applies. A saved debate opens from 📂 Open a saved plan or debate with its log and summary.

Blow it up on a run you already have, with no new PRDs to pay for:
  squad --open ./squad-prds/<idea> --idea \"What you typed\"
  loads that folder's member PRDs and Ultimate PRD (no model is called); then pick 💥 Blow it up.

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
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Enter your OpenRouter key and write the configuration file.
    Setup,
    /// Check the configuration; with --online also check that each model is listed with a price.
    Doctor {
        /// Fetch OpenRouter's model list and check every configured model.
        #[arg(long)]
        online: bool,
    },
    /// List or create colour themes.
    Theme {
        #[command(subcommand)]
        command: ThemeCommand,
    },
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
