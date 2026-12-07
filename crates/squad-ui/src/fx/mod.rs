//! Deterministic, bounded presentation effects layered over a complete static TUI.
pub mod banner;
pub mod battle;
pub mod bubble;
pub mod caps;
pub mod chrome;
pub mod clock;
pub mod governor;
pub mod level;
pub mod meter;
pub mod milestone;
pub mod palette;
pub mod particles;
pub mod status;

pub use caps::{Background, ColorTier, TerminalCaps, ThemeMode};
pub use clock::{Clock, ManualClock, SystemClock};
pub use governor::{FrameSample, FxPolicy, Governor, Grade};
pub use level::FxLevel;
pub use palette::{Palette, Role};
