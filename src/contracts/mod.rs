// SPDX-License-Identifier: MIT OR Apache-2.0
//! Shared contract types (spec.txt §7). Types only: no engine behaviour.
//!
//! Phase 0 scope: identity (§7.1), numeric (§7.5) and media timestamps
//! (§7.15.4). Other contracts are tracked in TODO.md.

pub mod ids;
pub mod numeric;
pub mod rational;
