//! Permanent inline banner entrances. Time and committed identities come from the caller.
use std::{collections::HashMap, sync::Arc};

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};
use crate::figlet::{self as banner, BannerMode, RenderedBanner};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub use crate::fx::FxLevel as Level;

pub use super::ColorTier as ColourTier;

/// Colours are supplied by the TUI palette, including its terminal-tier mapping.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub left: Color,
    pub right: Color,
    pub gold: Color,
    pub background: Color,
    pub tier: ColourTier,
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            left: super::palette::SIGNATURES[0],
            right: super::palette::SIGNATURES[3],
            gold: super::palette::GOLD,
            background: crate::theme::legacy::BANNER_BACKGROUND,
            tier: ColourTier::TrueColor,
        }
    }
}

/// Cache misses call core; frames only borrow the resulting rows. `font` is the
/// core font-selection policy (On/Compact/Off), not a second FIGlet renderer.
#[derive(Default)]
pub struct BannerCache {
    entries: HashMap<(String, u8, u16), Arc<RenderedBanner>>,
}
impl BannerCache {
    pub fn get(&mut self, text: &str, font: BannerMode, width: u16) -> Arc<RenderedBanner> {
        let mode = match font {
            BannerMode::On => 0,
            BannerMode::Compact => 1,
            BannerMode::Off => 2,
        };
        self.entries
            .entry((text.to_owned(), mode, width))
            .or_insert_with(|| Arc::new(heading(text, usize::from(width), font)))
            .clone()
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// One line of well-weighted text, left-aligned, with a quiet rule running to the edge:
/// `Round 2 ──────────`. Section headings in the room use this instead of block letters, which
/// took a third of the screen. `Off` keeps the label alone. A label wider than the viewport is
/// ellipsised; width zero yields no rows. The complete text stays in `RenderedBanner::label`.
pub fn heading(text: &str, width: usize, mode: BannerMode) -> RenderedBanner {
    let plain = text.split_whitespace().collect::<Vec<_>>().join(" ");
    // Block-letter boundaries were written in capitals; a heading reads as a sentence. Text that
    // already has lower case keeps the way it was written.
    let shout = !plain.chars().any(char::is_lowercase);
    let mut label = String::new();
    for (i, ch) in plain.chars().enumerate() {
        if i == 0 {
            label.extend(ch.to_uppercase());
        } else if shout {
            label.extend(ch.to_lowercase());
        } else {
            label.push(ch);
        }
    }
    let mut rendered = RenderedBanner {
        label: label.clone(),
        lines: Vec::new(),
        style: banner::BannerStyle::Label,
    };
    if width == 0 || label.is_empty() {
        return rendered;
    }
    let label_width = label.width();
    let line = if label_width > width {
        let mut fitted = String::new();
        for ch in label.chars() {
            if fitted.width() + ch.width().unwrap_or(0) + 1 > width {
                break;
            }
            fitted.push(ch);
        }
        fitted.push('…');
        fitted
    } else if mode != BannerMode::Off && width > label_width + 2 {
        rendered.style = banner::BannerStyle::Divider;
        format!("{label} {}", "─".repeat(width - label_width - 1))
    } else {
        label
    };
    rendered.lines = vec![line];
    rendered
}
/// Split a heading row into its label and its trailing rule, so the two can carry different
/// weights. A row with no rule is all label.
pub fn split_heading(line: &str) -> (&str, &str) {
    line.find(" ─")
        .map_or((line, ""), |at| line.split_at(at + 1))
}
