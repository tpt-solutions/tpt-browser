# Spec trace

This file maps [spec.txt](spec.txt) sections to modules, algorithms, and tests
(spec §14, CI gate "spec-trace check"). Rows are added as Phase 0 contract types land.

Status key: **done** = implemented and tested. **partial** = implemented with the
gap named in the last column. **todo** = not started.

| Spec | Requirement | Module | Tests | External | Status | Known gaps |
| --- | --- | --- | --- | --- | --- | --- |
| §2 P1 | Dual licence MIT OR Apache-2.0 | `LICENSE-MIT`, `LICENSE-APACHE` | n/a | n/a | done | Copyright header policy decided: one-line SPDX on every source file. |
| §2 P2, §8.7 | Dependency licence allowlist | `deny.toml` | `cargo deny check licenses` (CI) | n/a | todo | CI not wired yet. |
| §7.1 | Identity contract (`NodeId`, `BoxId`, `StyleId`) | `src/contracts/ids.rs` | 5 unit tests in `ids.rs` | n/a | partial | `FragmentMap` (owned by `tpt-layout-web`) not stubbed. Arena lives here, not in `tpt-dom`/`tpt-css`. |
| §7.5 | Numeric contract: `Px`, `Fx`, `CssNum`, conversions | `src/contracts/numeric.rs` | 7 unit tests in `numeric.rs` | n/a | partial | `f32→u8` lives here until `tpt-raster` exists (rule 4 is not yet met). `Px→f32` is exact only for `\|raw\| <= 2^24`. |
| §7.5 rule 6, §7.15.4 | Media timestamps as rational timebases | `src/contracts/rational.rs` | 7 unit tests in `rational.rs` | n/a | partial | `MediaPacket`, `VideoFrame`, `AudioBuffer` types not written. |
| §7.5 | Projection types (`LayoutStyle`, `PaintStyle`) | not started | not started | n/a | todo | Needs `ComputedStyle` (§7.3). |
| §7.14 | Conformance harness (`tpt-testkit`) | not started | not started | not run | todo | |
