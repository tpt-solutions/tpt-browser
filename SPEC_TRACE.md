# Spec trace

This file maps [spec.txt](spec.txt) sections to modules, algorithms, and tests
(spec §14, CI gate "spec-trace check"). Rows are added as Phase 0 contract types land.

Status key: **done** = implemented and tested. **partial** = implemented with the
gap named in the last column. **blocked** = needs a sibling crate or a decision.
**todo** = not started.

| Spec | Requirement | Module | Tests | External | Status | Known gaps |
| --- | --- | --- | --- | --- | --- | --- |
| §2 P1 | Dual licence MIT OR Apache-2.0 | `LICENSE-MIT`, `LICENSE-APACHE` | n/a | n/a | done | Copyright header policy decided: one-line SPDX on every source file. |
| §2 P2, §8.7 | Dependency licence allowlist | `deny.toml` | `cargo deny check licenses` (CI job `deps`) | n/a | done | Unused `Zlib` allowance warns. |
| §14 | no_std build (`thumbv7em-none-eabihf`) | `Cargo.toml` (`std` feature), `src/lib.rs` | CI job `nostd` | n/a | done | The library builds without `std`. `libm` supplies rounding. |
| §2 P6, §14 | Unsafe confined to platform crates | `Cargo.toml` (`unsafe_code = "forbid"`) | CI job `browser-gates` greps `src` | n/a | done | Shell has no platform crate yet. |
| §7.1 | Identity contract (`NodeId`, `BoxId`, `StyleId`) | `src/contracts/ids.rs` | 5 unit tests in `ids.rs` | n/a | done | Arena lives here, not in `tpt-dom`/`tpt-css`. |
| §7.1 | `FragmentMap` (owned by `tpt-layout-web`) | `src/contracts/fragment.rs` | 6 unit tests | n/a | partial | Bookkeeping type only. Layout populates it in `tpt-layout-web`. |
| §7.2 | `StyleTree` trait | `src/contracts/tree.rs` | 4 unit tests, in-memory tree | n/a | partial | `inline_style` returns an associated type until `tpt-css` defines `DeclarationBlock`. |
| §7.3 | `LayoutStyle` (`Copy`), `PaintStyle` handle, property-effect gap counter | `src/contracts/style.rs` | compile-time `Copy` assert + 2 unit tests | n/a | partial | `ComputedStyle` and the projection functions live in `tpt-css`, `tpt-layout-web`, `tpt-paint`. |
| §7.4 | `TextMeasurer` trait, `LineBox` byte ranges, white-space policy | `src/contracts/text.rs` | 4 unit tests (`validate_lines`) | n/a | partial | Trait only. `tpt-text` implements it. |
| §7.5 | Numeric contract: `Px`, `Fx`, `CssNum`, conversions | `src/contracts/numeric.rs` | 7 unit tests in `numeric.rs` | n/a | partial | `f32→u8` lives here until `tpt-raster` is wired in (rule 4 not met). `Px→f32` is exact only for `\|raw\| <= 2^24`. |
| §7.5 rule 6, §7.15.4 | Media timestamps as rational timebases | `src/contracts/rational.rs` | 7 unit tests in `rational.rs` | n/a | done | |
| §7.6 rule 2 | Tagged colour value (space in the type) | `tpt-colour`: `crates/tpt-colour-core/src/colour.rs` (sibling, uncommitted) | 4 unit tests | n/a | partial | Lives in `tpt-colour`. The `tpt-canvas::Color` adapter needs a git pin, which needs the push. |
| §7.7 | `DisplayList`, `unsupported()` counter | not started | not started | n/a | blocked | Needs `tpt-canvas` (Q13). |
| §7.8 | Viewport, scroll extents, overflow, scroll invalidation rule | `src/contracts/viewport.rs` | 2 unit tests | n/a | partial | Types and the invalidation rule only. Layout is `tpt-layout-web`. |
| §7.9 | Container feedback loop (4-pass bound, deterministic, non-convergence reported) | `src/contracts/container.rs` | 3 unit tests | n/a | partial | The `Environment` struct is blocked: its fields are sibling-crate types. |
| §7.10 | `ResourceLoader` capability, `ResourceRequest` | `src/contracts/loader.rs` | 1 unit test | n/a | partial | Trait only. The network process enforces `tpt-websec` checks. |
| §7.12 | IPC envelope (bounded, versioned), unforgeable capability handles | `src/contracts/ipc.rs` | 9 unit tests, including a 200,000-input in-process smoke test | cargo-fuzz harness `fuzz/` written; not run locally (CI job `fuzz-smoke`) | partial | No transport. The in-process smoke test is separate from the cargo-fuzz harness (TODO §0.10). |
| §6 rule 2, §7.12 rule 2 | Broker issues grants; renderer starts with none | `src/process/browser.rs`, `src/process/renderer.rs` | 3 unit tests (1 broker, 2 renderer) | n/a | partial | Modelled in one process. No process split (Phase 4). |
| §6 rule 4 | Site isolation designed in Phase 0 | `docs/site-isolation.md` | n/a | n/a | done | Enforcement is Phase 4. |
| §7.13 | Persistence records as `tpt-model` `Model`s | not started | not started | n/a | blocked | Needs `tpt-model`. |
| §7.14 | Conformance harness (`tpt-testkit`) | not started | not started | not run | blocked | Needs `tpt-testkit` as a dev-dependency (TODO §0.7). |
| §7.15.2 | Media capability matrix (truthful flags, `hardware_accelerated` not settable) | `src/contracts/media_caps.rs` | 4 unit tests | n/a | partial | No default matrix on purpose: flags need `tpt-kinetix` verification (§7.15.16). |
| §7.15.4 | `MediaPacket`, `VideoFrame`, `AudioBuffer`, frame drop events | `src/contracts/media.rs` | 2 unit tests | n/a | partial | `Bytes` is `Vec<u8>`. Shared planes use `CapabilityHandle`. |
| §7.15.5 | Media clock: PTS converted only at the presentation boundary; A/V drift measured and reported | `src/contracts/clock.rs` | 5 unit tests | n/a | partial | The drift meter only. The clock domains, seek, pause and rate changes are not built, and the real-time harness needs decoders (TODO §0.8). |
| §7.15.12 | `VideoColorMetadata`, explicit `Unspecified` | `src/contracts/video_color.rs` | 2 unit tests | n/a | partial | Provisional enums. Re-point to `tpt-colour` once it is pinned. |
