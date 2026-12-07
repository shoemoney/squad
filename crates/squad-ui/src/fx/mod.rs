//! Deterministic, bounded presentation effects layered over a complete static TUI.
pub mod battle;
pub mod caps;
pub mod chrome;
pub mod clock;
pub mod level;
pub mod milestone;
pub mod palette;
pub mod particles;
pub mod status;

pub use caps::{Background, ColorTier, TerminalCaps, ThemeMode};
pub use clock::{Clock, ManualClock, SystemClock};
pub use level::FxLevel;
pub use palette::{Palette, Role};
