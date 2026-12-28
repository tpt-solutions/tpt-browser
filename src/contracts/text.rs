// SPDX-License-Identifier: MIT OR Apache-2.0
//! Text measurement contract (spec.txt §7.4).
//!
//! `TextMeasurer` is defined here and implemented by `tpt-text`. The measurer
//! is the only authority for advances, line height and breaking. Layout never
//! estimates text. Text metrics use `Fx` (16.16), per spec §7.5.

use alloc::vec::Vec;
use core::ops::Range;

use super::numeric::Fx;

/// Opaque handle to a font known to the measurer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FontKey(pub u32);

/// Font metrics the CSS units need (`ex`, `ch`, `lh`, `line-height: normal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontMetrics {
    pub ex: Fx,
    pub ch: Fx,
    pub line_height_normal: Fx,
}

/// Trailing-space handling at a line end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TrailingSpace {
    /// Trailing collapsible spaces hang or are removed at a line end.
    #[default]
    Remove,
    /// Trailing spaces are kept and take up advance.
    Keep,
}

/// White-space policy, declared explicitly for each measurement (§7.4 rule 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextPolicy {
    /// Collapse runs of collapsible spaces into one.
    pub collapse_spaces: bool,
    pub trailing_space: TrailingSpace,
    /// Tab stop interval, in space advances.
    pub tab_size: u8,
}

impl Default for TextPolicy {
    fn default() -> Self {
        Self {
            collapse_spaces: true,
            trailing_space: TrailingSpace::default(),
            tab_size: 8,
        }
    }
}

/// One line produced by the measurer. Carries the source byte range (§7.4 rule 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineBox {
    /// Byte range of the source text this line covers.
    pub source: Range<usize>,
    pub advance: Fx,
    pub height: Fx,
}

/// Errors in a line list returned by a measurer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineError {
    /// A range falls outside the text or is reversed.
    OutOfBounds,
    /// A range does not start on a UTF-8 character boundary.
    NotCharBoundary,
    /// Ranges overlap or go backwards.
    OutOfOrder,
}

/// Checks that `lines` cover `text` as ordered, non-overlapping, character-aligned
/// ranges. Used by implementers' tests and by layout in debug builds.
pub fn validate_lines(text: &str, lines: &[LineBox]) -> Result<(), LineError> {
    let mut previous_end = 0usize;
    for line in lines {
        let r = &line.source;
        if r.start > r.end || r.end > text.len() {
            return Err(LineError::OutOfBounds);
        }
        if !text.is_char_boundary(r.start) || !text.is_char_boundary(r.end) {
            return Err(LineError::NotCharBoundary);
        }
        if r.start < previous_end {
            return Err(LineError::OutOfOrder);
        }
        previous_end = r.end;
    }
    Ok(())
}

/// The measurer contract. `tpt-text` implements it.
pub trait TextMeasurer {
    /// Metrics for `font`, supplied to layout through the environment (§7.4 rule 3).
    fn font_metrics(&self, font: FontKey) -> FontMetrics;

    /// Breaks `text` into lines no wider than `available`, under `policy`.
    fn break_lines(
        &self,
        text: &str,
        font: FontKey,
        policy: &TextPolicy,
        available: Fx,
    ) -> Vec<LineBox>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(start: usize, end: usize) -> LineBox {
        LineBox {
            source: start..end,
            advance: Fx::ZERO,
            height: Fx::ZERO,
        }
    }

    #[test]
    fn ordered_char_aligned_lines_validate() {
        let text = "héllo world";
        // "é" is two bytes, so index 2 is a boundary and index 1 is not.
        let lines = [line(0, 3), line(3, text.len())];
        assert_eq!(validate_lines(text, &lines), Ok(()));
    }

    #[test]
    fn range_inside_a_character_is_rejected() {
        let text = "héllo";
        assert_eq!(
            validate_lines(text, &[line(0, 2)]),
            Err(LineError::NotCharBoundary)
        );
    }

    #[test]
    fn overlapping_and_out_of_range_lines_are_rejected() {
        let text = "abcdef";
        assert_eq!(
            validate_lines(text, &[line(0, 4), line(3, 6)]),
            Err(LineError::OutOfOrder)
        );
        assert_eq!(
            validate_lines(text, &[line(0, 7)]),
            Err(LineError::OutOfBounds)
        );
    }

    #[test]
    fn default_policy_declares_every_field() {
        let p = TextPolicy::default();
        assert!(p.collapse_spaces);
        assert_eq!(p.trailing_space, TrailingSpace::Remove);
        assert_eq!(p.tab_size, 8);
    }
}
