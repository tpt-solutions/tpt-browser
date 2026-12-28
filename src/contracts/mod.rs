// SPDX-License-Identifier: MIT OR Apache-2.0
//! Shared contract types (spec.txt §7). Types and checks only: no engine behaviour.
//!
//! Phase 0 scope (TODO.md §0.4). Contracts that need a sibling crate's types
//! (colour, paint/DisplayList, persistence via `tpt-model`, `Environment`) are
//! not defined here yet; see TODO.md for the blockers.

pub mod clock;
pub mod container;
pub mod fragment;
pub mod ids;
pub mod ipc;
pub mod loader;
pub mod media;
pub mod media_caps;
pub mod numeric;
pub mod rational;
pub mod style;
pub mod text;
pub mod tree;
pub mod video_color;
pub mod viewport;
