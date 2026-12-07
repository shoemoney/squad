//! Command line: `squad` opens the one flow; `setup`, `doctor` and `theme` support it.
use clap::{Parser, Subcommand};
use std::path::PathBuf;

const ABOUT: &str = "Squad opens on a start menu (Plan My Idea, Open a saved plan, Quit). Plan My Idea asks \"What do you want to plan?\", sends your idea to every model on your squad at the same time, \
and has each write a complete PRD. Then the Squad Leader combines them into one Ultimate PRD. \
Every PRD is saved under ./squad-prds/<idea>/.";

const AFTER: &str = "\
How it works:
  1. Run `squad`. Pick 💡 Plan My Idea (recommended; Enter or 1), type your idea, Enter sends it.
     📂 Open a saved plan (2) lists ./squad-prds/ newest first; type to filter, Enter opens, Esc goes back.
  2. Squad shows the worst-case price and asks before spending anything.
  3. One PRD per model appears as a tab, filling in live. Tab/Shift-Tab (or the arrows) move, Enter opens one, Esc goes back.
  4. When every model has finished or failed (and at least two exist), pick the Combine tab.
  5. Once the Ultimate PRD exists, the 💥 Blow it up tab (price shown first) has every member attack it, then the
     Squad Leader rules on each defect and writes Ultimate v2 (the original is never overwritten).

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
