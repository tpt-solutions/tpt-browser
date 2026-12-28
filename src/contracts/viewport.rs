// SPDX-License-Identifier: MIT OR Apache-2.0
//! Viewport and scroll contract (spec.txt §7.8).
//!
//! Owned by `tpt-layout-web`, consumed by the compositor and input pipeline.
//! Layout produces unscrolled geometry plus scroll extents. Scroll offsets are
//! applied at composite time.

use super::numeric::{CssNum, Px};

/// The initial containing block (§7.8 rule 1). `position: fixed` resolves here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportInfo {
    pub width: Px,
    pub height: Px,
    pub device_pixel_ratio: CssNum,
}

/// Computed `position`. `Sticky` is a real scheme, not an approximation (§7.8 rule 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

/// Computed `overflow`. `Scroll` makes a real scroll container (§7.8 rule 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Hidden,
    Clip,
    Scroll,
    Auto,
}

impl Overflow {
    /// Whether this value makes a scroll container. `hidden` clips and does not scroll.
    pub fn is_scroll_container(self) -> bool {
        matches!(self, Overflow::Scroll | Overflow::Auto)
    }
}

/// Scroll extents produced by layout: the scrollable size, not the offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ScrollExtents {
    pub width: Px,
    pub height: Px,
}

/// What a scroll change invalidates (§7.8 rule 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollInvalidation {
    /// Only the composite changes.
    Composite,
    /// Layout must rerun for the affected subtree.
    Relayout,
}

/// Scroll changes invalidate composite only, unless a scroll-driven sizing
/// dependency exists (§7.8 rule 5).
pub fn scroll_invalidation(has_scroll_driven_sizing: bool) -> ScrollInvalidation {
    if has_scroll_driven_sizing {
        ScrollInvalidation::Relayout
    } else {
        ScrollInvalidation::Composite
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_scroll_and_auto_make_scroll_containers() {
        assert!(Overflow::Scroll.is_scroll_container());
        assert!(Overflow::Auto.is_scroll_container());
        assert!(!Overflow::Hidden.is_scroll_container());
        assert!(!Overflow::Clip.is_scroll_container());
        assert!(!Overflow::Visible.is_scroll_container());
    }

    #[test]
    fn scroll_alone_does_not_force_relayout() {
        assert_eq!(scroll_invalidation(false), ScrollInvalidation::Composite);
        assert_eq!(scroll_invalidation(true), ScrollInvalidation::Relayout);
    }
}
