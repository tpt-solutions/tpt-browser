// SPDX-License-Identifier: MIT OR Apache-2.0
//! Container query feedback loop (spec.txt §7.9).
//!
//! The loop is: resolve style, lay out to get container sizes, re-resolve, and
//! repeat. The pass count is a constant. Non-convergence is reported, never
//! silent. This module holds the driver only. The style and layout passes are
//! supplied by the caller.

/// Maximum number of passes (§7.9). A constant, not a heuristic.
pub const MAX_CONTAINER_PASSES: u32 = 4;

/// Outcome of the feedback loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settle {
    /// A pass found no container size change. `passes` is the pass that confirmed it.
    Converged { passes: u32 },
    /// Every allowed pass still changed a size. The last pass's result is kept,
    /// and the caller must record this diagnostic.
    NonConverged { passes: u32 },
}

/// Runs `pass` in document order until it reports no change, up to `max_passes`.
///
/// `pass(n)` runs pass number `n` (starting at 1), applies style and layout,
/// and returns `true` when container sizes changed. The driver stops at the
/// first pass that reports no change.
pub fn settle_container_passes(max_passes: u32, mut pass: impl FnMut(u32) -> bool) -> Settle {
    for n in 1..=max_passes {
        if !pass(n) {
            return Settle::Converged { passes: n };
        }
    }
    Settle::NonConverged { passes: max_passes }
}

/// Runs the loop with the spec's bound of `MAX_CONTAINER_PASSES`.
pub fn settle(pass: impl FnMut(u32) -> bool) -> Settle {
    settle_container_passes(MAX_CONTAINER_PASSES, pass)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_layout_converges_on_first_confirming_pass() {
        let mut calls = Vec::new();
        let result = settle(|n| {
            calls.push(n);
            n == 1 // sizes change once, then settle
        });
        assert_eq!(result, Settle::Converged { passes: 2 });
        assert_eq!(
            calls,
            vec![1, 2],
            "passes run in order and stop at convergence"
        );
    }

    #[test]
    fn oscillating_layout_stops_at_the_bound_and_reports() {
        let mut calls = 0;
        let result = settle(|_| {
            calls += 1;
            true
        });
        assert_eq!(
            result,
            Settle::NonConverged {
                passes: MAX_CONTAINER_PASSES
            }
        );
        assert_eq!(calls, MAX_CONTAINER_PASSES, "never runs past the bound");
    }

    #[test]
    fn bound_is_four_by_default() {
        assert_eq!(MAX_CONTAINER_PASSES, 4);
    }
}
