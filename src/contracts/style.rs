// SPDX-License-Identifier: MIT OR Apache-2.0
//! Style projections (spec.txt §7.3).
//!
//! `tpt-css` owns `ComputedStyle`, the rich source of truth. Two projections
//! read it: `LayoutStyle` for `tpt-layout` and `PaintStyle` for `tpt-paint`.
//! This module holds the contract types and the property-effect registry. The
//! projection functions live in their owning crates.
//!
//! `LayoutStyle` is `Copy` and fixed-size. Rule 4 requires that any property
//! which does not fit a fixed-size struct is resolved to a scalar or index
//! before projection.

use alloc::collections::BTreeMap;

use super::ids::StyleId;
use super::numeric::{CssNum, Px};

/// A length that may still need layout to resolve (spec §7.5 rule 5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    /// Absolute length in layout units.
    Absolute(Px),
    /// Percentage of the containing block, kept as a percent value.
    Percent(CssNum),
}

impl Default for Length {
    fn default() -> Self {
        Length::Absolute(Px::ZERO)
    }
}

/// A size or margin that may be `auto`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Sizing {
    #[default]
    Auto,
    Length(Length),
}

/// Layout-relevant display type. Only what layout needs to pick a box kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BoxDisplay {
    #[default]
    Block,
    Inline,
    InlineBlock,
    Flex,
    Grid,
    None,
}

/// The `position` property.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PositionScheme {
    #[default]
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

/// Geometric projection of computed style. Fixed-size and `Copy`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct LayoutStyle {
    pub display: BoxDisplay,
    pub position: PositionScheme,
    pub width: Sizing,
    pub height: Sizing,
    /// Top, right, bottom, left.
    pub margin: [Sizing; 4],
    /// Top, right, bottom, left.
    pub padding: [Length; 4],
}

/// Visual projection of computed style. Arena-backed in `tpt-css`; this is the
/// handle the paint layer reads through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaintStyle {
    pub style: StyleId,
}

/// Which projections read a property. A property may appear in both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PropertyEffects {
    pub layout: bool,
    pub paint: bool,
}

/// Counts properties that no projection reads (spec §7.3 rule 3).
///
/// A property in neither projection is a registered gap. It is counted here,
/// never dropped silently.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectionGaps {
    counts: BTreeMap<&'static str, u64>,
}

impl ProjectionGaps {
    /// An empty counter.
    pub fn new() -> Self {
        Self::default()
    }

    /// Checks a property's declared effects. Records a gap when neither
    /// projection reads it. Returns `true` when the property is projected.
    pub fn classify(&mut self, property: &'static str, effects: PropertyEffects) -> bool {
        if effects.layout || effects.paint {
            return true;
        }
        *self.counts.entry(property).or_insert(0) += 1;
        false
    }

    /// How many times `property` was recorded as a gap.
    pub fn count(&self, property: &str) -> u64 {
        self.counts.get(property).copied().unwrap_or(0)
    }

    /// Total gaps recorded across all properties.
    pub fn total(&self) -> u64 {
        self.counts.values().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compile-time check that `LayoutStyle` stays `Copy` (spec §7.3 rule 4).
    const _: fn() = || {
        fn assert_copy<T: Copy>() {}
        assert_copy::<LayoutStyle>();
    };

    #[test]
    fn layout_style_is_copy() {
        let a = LayoutStyle::default();
        let b = a;
        assert_eq!(a, b);
    }

    #[test]
    fn property_in_neither_projection_is_a_counted_gap() {
        let mut gaps = ProjectionGaps::new();
        assert!(gaps.classify(
            "width",
            PropertyEffects {
                layout: true,
                paint: false
            }
        ));
        assert!(gaps.classify(
            "color",
            PropertyEffects {
                layout: false,
                paint: true
            }
        ));
        assert!(gaps.classify(
            "z-index",
            PropertyEffects {
                layout: true,
                paint: true
            }
        ));
        assert!(!gaps.classify("foo-unknown", PropertyEffects::default()));
        assert!(!gaps.classify("foo-unknown", PropertyEffects::default()));
        assert_eq!(gaps.count("foo-unknown"), 2);
        assert_eq!(gaps.total(), 2);
        assert_eq!(gaps.count("width"), 0);
    }
}
