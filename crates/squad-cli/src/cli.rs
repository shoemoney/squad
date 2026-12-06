//! Command line: `squad` opens the one flow; `setup`, `doctor` and `theme` support it.
use clap::{Parser, Subcommand};
use std::path::PathBuf;

const ABOUT: &str = "Squad asks \"What do you want to build?\", sends your idea to six models at the same time, \
and has each write a complete PRD. Then the Squad Leader combines them into one Ultimate PRD. \
Every PRD is saved under ./squad-prds/<idea>/.";

const AFTER: &str = "\
How it works:
  1. Run `squad` and type your idea. Enter sends it.
  2. Squad shows the worst-case price and asks before spending anything.
  3. Six PRDs appear as tabs, filling in live. Tab/Shift-Tab (or the arrows) move, Enter opens one, Esc goes back.
  4. When all six have finished or failed (and at least two exist), pick the Combine tab.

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
