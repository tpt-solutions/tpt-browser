// SPDX-License-Identifier: MIT OR Apache-2.0
//! Process skeleton (spec.txt §6, TODO.md §0.9).
//!
//! Phase 0 has no process split yet (that is Phase 4). These modules fix the
//! authority model in types so later phases build on it:
//!
//! - `browser`: the capability broker. It is the only issuer of grants.
//! - `renderer`: starts with no grants (no ambient authority).

pub mod browser;
pub mod renderer;
