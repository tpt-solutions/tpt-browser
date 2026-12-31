# tpt-browser TODO

Source of truth: [spec.txt](spec.txt) (Draft 0.2.1). Section numbers below (§, P#) refer to it.

Licence: MIT OR Apache-2.0. Copyright 2026 TPT Solutions.
Target platforms: all targets from Phase 0 (Windows, Linux, macOS, wasm32).
Repo layout: new `tpt-*` repos are sibling folders; this repo holds the workspace and the shell.
Sibling-repo work is tracked here only. Nothing outside this folder is edited until it is explicitly started.

Legend: `[ ]` open, `[x]` done, `[~]` in progress, `[!]` blocked (say why next to it).

---

## Decisions log

- [x] Licence: MIT OR Apache-2.0, dual (spec P1, P2, §8.7 updated)
- [x] Dependency allowlist: MIT, MIT OR Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0. Apache-2.0-only forbidden.
- [x] AAC and H.264: excluded entirely (2026-12-31). Proprietary licences; the project avoids them, not gates them. CI `browser-gates` forbids `out-kinetix-h264` and the AAC crate names.
- [x] `tpt-canvas` stand-ins (2026-12-31): `raster` deleted, `testkit` replaced by `tpt-testkit`, `math` on `tpt-math`, `text::StrokeFont` kept as the canvas's own test font.
- [x] `tpt-uir` is a shared contract (2026-01-01): do not change its types to fit other crates. Local sibling consumers found: `tpt-cobalt`, `tpt-operations` (`tpt-operations/tpt-operations`), `tpt-telos`. Full GitHub consumer search not done: code search needs an authenticated token, and the unauthenticated API allows 60 requests an hour. Any future `tpt-uir` change needs that search first and a compatibility plan for each consumer. `tpt-replicate` adapts to `tpt-uir` on its side.
- [x] `tpt-canvas` dev-only duplicate `syn` (2026-12-31, accepted and recorded). `cargo tree -d` lists `syn` 2.0.119 and 3.0.9. The normal and build graphs have one `syn`, so the duplicate is dev-only. Dropping `tpt-benchmark` from `tpt-canvas-bench` would not clear it: `tpt-testkit` also reaches `syn` 3 through `serde_derive`, and `syn` 2 comes from `windows-implement` under `tpt-prism-gpu`. A clean `cargo tree -d` needs changes in sibling repos (`tpt-testkit`, `tpt-benchmark`, `tpt-prism`), not started. Phase -1's exit says `cargo tree -d` clean; this exception needs the owner's confirmation before Phase -1 closes.
- [x] Scope of this checklist: full roadmap, Phase 0 broken down in detail
- [x] New repos live as sibling folders (§5.3)
- [x] Sibling-repo edits: tracked only
- [x] Platforms: all targets from Phase 0
- [x] Spec file stays `spec.txt`
- [x] Git repo initialised (three commits on master)
- [x] Sibling dependencies are pinned via git revisions, not path dependencies (user decision 2026-12-29). A pinned revision must exist on GitHub, so sibling commits must be pushed before CI can use them.
- [x] Rust toolchain: pinned to 1.100.1 in `rust-toolchain.toml`. MSRV set to 1.97 (highest declared MSRV among tpt-testkit, tpt-raster, tpt-simd, tpt-colour; revisit as members are added; spec §17 Q19).

---

## Phase -1: De-stub and media gates (spec §9)

Exit: one lockfile, no stubs, one colour type, one text engine, `cargo tree -d` clean, media capability matrix verified.
Started 2026-12-29 on explicit instruction. As of 2027-01-01 the browser and its sibling edits are committed and pushed to each repo's `origin/master`; the owner pushes by hand. Notes per item say where a commit is still local.

Sibling folders found: `tpt-text`, `tpt-kinetix`, `tpt-math`, `tpt-simd`, `tpt-crypto`, `tpt-gpu`, `tpt-archon`, `tpt-nova`, `tpt-media`, `tpt-wasm`, `tpt-audio`, `tpt-appfront`, `tpt-store`, `tpt-css`, `tpt-html`, `tpt-dom`, `tpt-layout-web`, `tpt-paint`, `tpt-webidl`, `tpt-webapi`, `tpt-websec`, `tpt-navigation`, `tpt-uir`, `tpt-browser`.

Not cloned locally, but exist on GitHub at `github.com/tpt-solutions/<name>` (master branch, checked via public API):
`tpt-layout`, `tpt-canvas`, `tpt-raster`, `tpt-colour`, `tpt-cadence`, `tpt-testkit`, `tpt-query`, `tpt-model`, `tpt-webrtc`, `tpt-replicate`, `tpt-version`, `tpt-operations`.

Not found on GitHub (public API returned 404; private repos also return 404 unauthenticated, so they may still exist):
`tpt-colour-manage`, `tpt-colour-icc`, `tpt-net`, `tpt-js`, `tpt-url`, `tpt-encoding`, `tpt-sandbox`, `tpt-kinetix-kg`.

Note: `tpt-browser` exists on GitHub (public API returns 200; `origin/master` is `b8e23b0`, older than local `master`). As of 2027-01-01 its local `master` is pushed and matches `origin/master`.

- [x] Locate the missing repos on GitHub (12 found, 8 not found publicly; see lists above)
- [x] Confirm whether the 8 not-found repos are private, unnamed differently, or not yet created. Resolved 2026-12-31: the project owner has publish access only and cannot read private repos, so these cannot be checked from here. Treat them as not created or not accessible. Phase -1 does not depend on them. Phase 2 and 3 must create or replace them before use: `tpt-net`, `tpt-js`, `tpt-url`, `tpt-encoding`, `tpt-sandbox`, `tpt-kinetix-kg`, `tpt-colour-manage`, `tpt-colour-icc`.
- [x] Clone the 12 GitHub-hosted repos into sibling folders (done: tpt-layout, tpt-canvas, tpt-raster, tpt-colour, tpt-cadence, tpt-testkit, tpt-query, tpt-model, tpt-webrtc, tpt-replicate, tpt-version, tpt-operations)
- [x] Fetch `tpt-kinetix` (already cloned locally; up to date with origin/master at d9d5ddb, v0.3.0 release line)
- [x] `tpt-canvas`: replace stale stand-in modules with real crates (2026-12-31). `math` runs on `tpt-math-linalg-fixed` (`b6eda3a`). `color` is an alias of `tpt-colour` (`f5911a8`). `testkit` is `tpt-testkit` (`56c599e`), as a dev-dependency only. `raster` is deleted, because `tpt-raster` depends on the canvas. Stroke area tests use `tpt-raster` in `tests/stroke_area.rs`. `text` keeps `StrokeFont` as the canvas's own test font (decision). Canvas is pushed.
- [x] `tpt-raster`: replace `stubs/` (tpt-color, tpt-canvas, tpt-testkit) with real crates. Done: `Surface` implements `tpt_canvas::CanvasBackend`; stubs deleted; 0 test failures, clippy `-D warnings` clean, `thumbv7em-none-eabihf` and `wasm32` builds pass. Unsupported operations are counted, not drawn (stroke, glyphs, images, clip, blend, layers, blur, multi-stop gradients). `tpt-raster` owns rasterisation (decision 2026-12-28).
- [~] `tpt-query` on `tpt-model` (decided 2026-12-31, option A: keep the entity model; use `tpt-model` for schema and persistence). Done in `tpt-query`: optional `model` feature pinned to `tpt-model` `59699b3`, scalar field-kind mapping, `Aabb` as a named struct of six `F64` (`min_x`..`max_z`, commit `927d465`), round-trip tests (`cargo test --features model`), mapping doc (`docs/model-mapping.md`). Still open: `List`, `Map` and `Any` need decisions; the persistence adapter waits for §7.13. Spec §9 wording updated.
- [ ] `tpt-replicate`: replace `stubs/` (tpt-operations, tpt-primitives, tpt-uir) with real crates (decided: keep `ActorId` as a `u64` and do not use `tpt-primitives` for it; relabelled in `f4155f7`. `tpt-operations`' `State`/`Operation` and `tpt-uir`'s types have different shapes from the stubs (apply-based, no state hash, snapshot encoding or compaction), so replacing them is a redesign, not a rename. Not started. Option B, decided and committed `a203eb1`: the keyed-hash signer, `shared_secret` and `sim` compile only with `insecure-keyed-hash`. Tests and examples enable it through a dev-dependency. A default downstream build cannot call `shared_secret`, checked with a scratch crate. The `tpt-operations`/`tpt-uir` redesign is deferred. `tpt-uir` is a shared contract: no change to it for replicate (decision 2026-01-01).)
- [~] `tpt-layout`: replace git-pinned `tpt-text` adapter in `tools/` with a single workspace-pinned adapter. Done in part (pushed as `b528862`): `tools/text` now pins `tpt-text` at `a241782cdb19f3ac2e85bb9074c9a0879b4d53ba` (the `origin/master` HEAD, was `dc8f578`). Its tests pass with `--locked`. Still open: `tools/` holds four separate workspaces with their own lockfiles, so one workspace pin needs the tpt-browser `[patch]` table, which needs the push
- [x] Rename `tpt-color` references to `tpt-colour` (keep a deprecated alias only if needed, with a removal date). Done in `tpt-raster`, `tpt-canvas`, `tpt-text`; `tpt-testkit`, `tpt-colour`, `tpt-operations` had none in `*.rs`/`*.toml`. Markdown not checked.
- [ ] Fix stale README claims across repos
- [ ] `tpt-text`: reconcile claimed Unicode version with actual data version, record known failures
- [x] Pin the updated `tpt-kinetix` commit/release (`84157b6`, equal to `origin/master`; tag `v0.3.0`). Fast-forwarded locally from `d9d5ddb`. Recorded in `docs/kinetix-verification.md`. No Cargo pin yet: none of its crates is a dependency of this repo.
- [x] Run the §7.15.16 media verification checklist (17 items, not 18 as previously written). Result: 5 pass, 8 partial, 2 fail, 2 not checked. Details in `docs/kinetix-verification.md`.
- [x] Confirm `tpt-kinetix-kg` is not in any production graph (default features; checked the graphs of the browser-relevant decoder crates)
- [~] Confirm browser media features pull no C dependencies and no server runtimes (checked for `core`, `demux`, `mux`, `av1`, `vp9`, `bitstream`, `lossless`, `lean`: no `-sys`, `cc`, `tokio`. `rav1e` is an encoder pulled into `av1` with default features off; its build-script behaviour is not checked)
- [x] Resolve AAC and H.264 publication policy (§7.15.3): excluded entirely (decision 2026-12-31, proprietary licences; avoided completely). Neither is published, linked or reachable. The `browser-gates` CI job forbids `out-kinetix-h264` and the AAC crate names.
- [~] Resolve duplicate dependency issues (e.g. `rand_core`) (`rand_core` is absent from every browser-relevant normal graph. `tpt-kinetix-av1` has 31 duplicate lines through `rav1e` 0.8.1)

---

## Phase 0: Contracts and workspace (spec §15, §7, §8, §14)

Deliver: spec ratified; completed repo inventory; workspace + patch table + single toolchain; identity, numeric, projection and media contracts as shared types; `tpt-raster` cross-platform identity verified; conformance harness wired; media capability matrix verified.

Exit: an empty renderer that composes every crate and passes all CI gates.

### 0.1 Licence and governance files (this repo)

- [x] `LICENSE-MIT` with "Copyright (c) 2026 TPT Solutions"
- [x] `LICENSE-APACHE` (full Apache-2.0 text)
- [x] `README.md` with dual-licence notice and project summary
- [x] `CLEAN_ROOM.md` recording P3 and any exceptions (spec §2.1)
- [x] `SPEC_TRACE.md` skeleton (spec §7.14 item 4)
- [x] `deny.toml` with the allowlist from P2 and §8.7; `Apache-2.0`-only denied
- [x] `Cargo.toml` package metadata: `license = "MIT OR Apache-2.0"`
- [x] Add `.gitignore` (Rust target dir, editor files)
- [x] Decide the copyright header policy for source files: one-line SPDX header on every source file (`SPDX-License-Identifier: MIT OR Apache-2.0`)

### 0.2 Workspace, toolchain and lockfile (spec §8)

- [x] Root `Cargo.toml` workspace (single member `tpt-browser`); sibling path dependencies added as phases need them (§8.1)
- [x] `rust-toolchain.toml` with a pinned channel (1.100.1)
- [ ] Single `[patch]` table pinning every tpt git/path dependency to one commit (§8.3)
- [x] `Cargo.lock` generated and committed (`--locked` used in CI)
- [x] `cargo tree -d` shows no duplicate crates (no dependencies yet)
- [x] No vendored or inlined stand-in crates (§8.8)
- [ ] Browser media feature set excludes `tpt-kinetix-kg`, libzstd splat, server and tokio streaming features (§8.10)

### 0.3 Repo inventory (spec §5.2, §15 Phase 0)

- [x] Inventory table: each assumed/unknown crate gets a status (exists / stub / missing / pinned version). Pinned versions not checked: no `[patch]` yet.
- [x] Inventory covers: `tpt-math`, `tpt-simd`, `tpt-crypto`, `tpt-webrtc`, `tpt-gpu`, `tpt-archon`, `tpt-nova`, `tpt-media`, `tpt-wasm`, `tpt-audio`, `tpt-appfront`
- [x] Inventory covers unknown-status gaps: `tpt-net`, `tpt-js`, `tpt-url`, `tpt-encoding`, `tpt-sandbox`, `tpt-store`
- [x] Record the inventory in this repo (`docs/inventory.md`)

### 0.4 Shared contract types (spec §7)

- [x] §7.1 identity: `NodeId`, `BoxId`, `StyleId` as generational ids; stale id resolves to `None` (`src/contracts/ids.rs`)
- [x] §7.1 `FragmentMap` struct (owned by `tpt-layout-web`; type and tests in `src/contracts/fragment.rs`)
- [x] §7.2 `StyleTree` trait (`src/contracts/tree.rs`; `inline_style` uses an associated type until `tpt-css` defines `DeclarationBlock`)
- [x] §7.3 `ComputedStyle` → `LayoutStyle` / `PaintStyle` projection types (`src/contracts/style.rs`; projection functions live in `tpt-css`, `tpt-layout-web`, `tpt-paint`)
- [x] §7.4 `TextMeasurer` trait contract (`src/contracts/text.rs`; implemented by `tpt-text`)
- [x] §7.5 numeric types: `CssNum` (f32), `Px` (i32, 1/64 px), `Fx` (16.16), `Rational` timebase (`src/contracts/numeric.rs`, `src/contracts/rational.rs`)
- [x] §7.5 mandatory conversions in one module: `Fx→Px`, `f32→Px`, `Px→Fx`, `f32→u8` (`round_to_u8`); halves away from zero. `Px→f32` included. `round_to_u8` is a stand-in until `tpt-raster` exists.
- [x] §7.5 round-trip tests asserting each documented loss bound (in `numeric.rs` and `rational.rs`)
- [ ] §7.6 colour: one canonical colour type from `tpt-colour`, with `tpt-canvas::Color` as alias/adapter (`tpt-colour` now has `Colour<S, N>` with the space in the type, in `crates/tpt-colour-core/src/colour.rs`, uncommitted. The canvas adapter needs `tpt-colour` pinned by git revision, which needs the push)
- [ ] §7.7 paint/stacking contract types (`DisplayList` reference, `unsupported()` counter) (blocked: needs `tpt-canvas`, spec Q13)
- [x] §7.8 viewport and scroll contract types (`src/contracts/viewport.rs`)
- [ ] §7.9 `Environment` struct (blocked: its fields are sibling-crate types, e.g. `FontMetricsProvider`, `MediaQueryEnv`)
- [x] §7.9 container-query loop: constant max 4 passes, document order, non-convergence diagnostic (`src/contracts/container.rs`)
- [x] §7.10 `ResourceLoader` capability trait (no I/O in engine crates) (`src/contracts/loader.rs`)
- [x] §7.12 IPC: versioned message schema, bounded deserialisation, unforgeable handles (types only) (`src/contracts/ipc.rs`; no transport, no fuzz target yet)
- [ ] §7.13 persistence: `tpt-model`-based record types, version + migrations (types only) (blocked: needs `tpt-model`)
- [x] §7.15.4 `MediaPacket`, `VideoFrame`, `AudioBuffer` types with rational timestamps (`src/contracts/media.rs`; `Bytes` is `Vec<u8>` for now)
- [x] §7.15.12 `VideoColorMetadata` type (public) (`src/contracts/video_color.rs`; provisional enums, re-point to `tpt-colour` when pinned)
- [x] §7.15.2 media capability matrix type with all required flags, including `hardware_accelerated = false` (`src/contracts/media_caps.rs`; no default matrix, since flags need `tpt-kinetix` verification)

### 0.5 Identity, numeric and colour tests

- [x] Generational id tests: stale id → `None`, no slot reuse
- [x] Numeric round-trip tests, one per seam (§7.5 rule 3)
- [x] Rounding tests: halves away from zero (§7.5 rule 1)
- [x] Projection tests: `LayoutStyle` remains `Copy` (compile-time assert)

### 0.6 Raster determinism (spec §10.3, Phase 0 blocker)

- [ ] Native vs ARM vs wasm32 byte-identity tests on the full raster pipeline
- [ ] SIMD bit-identical to scalar test
- [ ] Determinism digest check wired into CI (same job as perf, §13)

### 0.7 Conformance harness (spec §7.14)

- [ ] `tpt-testkit` wired as dev-dependency only (§7.14 item 6)
- [ ] `tpt-wpt` adapter crate inside `tpt-testkit` (`suite` feature, per-file generation macro)
- [ ] External suites (WPT, test262) checked out in CI, never vendored (P8)
- [ ] Golden fixtures are MIT OR Apache-2.0 and owned by the repo

### 0.8 Media contract wiring (spec §7.15, §14)

- [ ] Media capability matrix verified and matches compiled features
- [ ] Real-time allocation test harness for audio decode (§7.15.14)
- [ ] CENC ClearKey conformance oracle wired (may be placeholder until Phase 3)
- [ ] WebVTT cue timing test harness
- [~] A/V sync drift test harness (§7.15.5): drift meter in `src/contracts/clock.rs`, tested; end-to-end harness needs decoders

### 0.9 Process skeleton (spec §6, Phase 0 exit)

- [ ] Empty renderer composes every participating crate (blocked: no sibling crate is a dependency yet)
- [x] Browser process skeleton: capability broker, shell placeholder (`src/process/browser.rs`, `src/main.rs`)
- [x] Renderer process skeleton: no ambient authority (types only in Phase 0) (`src/process/renderer.rs`)
- [x] Site isolation design recorded in a repo design doc (enforced Phase 4) (`docs/site-isolation.md`)

### 0.10 CI gates (spec §14) — every repo

- [x] `cargo fmt --check` (`.github/workflows/ci.yml`, job `fmt`)
- [x] `cargo clippy --all-targets -- -D warnings` (job `test`, on Linux, Windows, macOS)
- [x] `cargo test` (job `test`, on Linux, Windows, macOS)
- [x] `cargo test --no-default-features` (job `test`)
- [x] `cargo build` no_std target (`thumbv7em-none-eabihf`, job `nostd`; `std` is a default feature, `libm` supplies rounding)
- [x] `cargo build` wasm32 target (job `wasm32`; target added to `rust-toolchain.toml`)
- [x] `cargo deny check licenses bans sources advisories` (job `deps`; all-features is set in `deny.toml`)
- [x] `cargo tree -d` (fails on duplicates; job `deps`)
- [x] Unsafe audit (unsafe only in quarantined platform crates, P6) (CI job `browser-gates`; `unsafe_code = forbid`)
- [x] Prod-footprint check (job `browser-gates` confirms `tpt-testkit` is absent from the production graph; checks only that exclusion)
- [ ] Determinism digest check
- [~] Fuzz smoke (in-process 200,000-input decoder test in `ipc.rs`; cargo-fuzz harness `fuzz/fuzz_targets/decode_envelope.rs` committed (`9e7fb76`) with CI job `fuzz-smoke` (`b4ad507`). Not run locally: libFuzzer does not link on Windows MSVC. The first real run is the CI job after push)
- [x] Spec-trace check (`SPEC_TRACE.md`) (CI checks every contract and process module has a row; row content is not checked)
- [ ] Bench regression (baseline required, missing baseline = fail)

### 0.11 Browser-specific CI gates (spec §14)

- [x] No stub crates in production graph (current graph is this crate only)
- [x] No `tpt-kinetix-kg` in production graph (CI job `browser-gates`)
- [x] No C or `-sys` dependencies in pure-Rust core (P5) (CI job `browser-gates`)
- [ ] No default-on libzstd/splat/server features in browser media build
- [ ] No patent-encumbered unpublished codecs in shipped feature set
- [ ] Media capability matrix matches compiled features
- [ ] Media fuzz smoke
- [ ] Real-time allocation test for audio decode
- [ ] CENC ClearKey conformance oracle
- [ ] WebVTT cue timing tests
- [ ] MSE append/eviction tests (Phase 3, placeholder in Phase 0)
- [ ] WebCodecs config/flush/close tests (Phase 3, placeholder in Phase 0)
- [ ] A/V sync drift test

### 0.12 Phase 0 exit

- [ ] This document (spec) reviewed and marked ratified
- [ ] All Phase 0 CI gates pass on Windows, Linux, macOS and wasm32
- [ ] Empty renderer builds and runs

---

## Phase 1: Static AppFront render (spec §15)

Deliver: `tpt-css` M0/M1 (sibling repo, tracked); `tpt-layout-web` viewport, stacking, units, inheritance; `tpt-paint` DisplayList; `tpt-text` adapter promoted; window surface.

Exit: a styled AppFront document renders to pixels, deterministically, on all targets.

- [ ] `tpt-css` M0 and M1 (sibling; tracked here only)
- [ ] `tpt-layout-web`: viewport / initial containing block (§7.8)
- [ ] `tpt-layout-web`: stacking context tree (§7.7 rule 1)
- [ ] `tpt-layout-web`: font-relative and viewport units
- [ ] `tpt-layout-web`: `line-height`, `white-space`, `text-indent` inheritance (§5.4)
- [ ] `tpt-layout-web`: bounded multi-pass intrinsic sizing (§10.2)
- [ ] `tpt-paint`: `ComputedStyle → PaintStyle` projection, DisplayList lowering (§7.7)
- [ ] `tpt-paint`: gap counters for unsupported CSS features (§7.7 rule 5)
- [ ] `tpt-text`: adapter promoted to the single workspace adapter (§7.4)
- [ ] Window surface (platform crate; unsafe allowed here only, P6)
- [ ] AppFront tree adapter satisfies §7.2, or an adapter crate is added (spec §17 Q20)
- [ ] Styled AppFront document renders to pixels on Windows
- [ ] Same document renders identically on Linux, macOS and wasm32
- [ ] Layout and raster benches with baselines (§13)

---

## Phase 2: Static web render and basic media (spec §15)

Deliver: `tpt-html`, `tpt-dom` tree and events (no script), UA stylesheet, `tpt-url`, `tpt-encoding`, `tpt-net`, TLS, `tpt-store`, scroll model, basic `<audio>`/`<video>` progressive playback via `tpt-kinetix` and `tpt-cadence`.

Exit: real pages load and render without JS. Royalty-free media plays. WPT scoreboard published.

- [ ] `tpt-html`: tokenizer, tree construction, quirks, foreign content, serialisation (clean-room, §2.1)
- [ ] `tpt-dom`: live DOM, events, shadow DOM, observers
- [~] `tpt-url`: skeleton repo created 2026-12-31 (`../tpt-url`, pushed, `spec.txt` copied; CI gates and `deny.toml` pushed as `824b421`; CI green). Implementation is Phase 2.
- [~] `tpt-encoding`: skeleton repo created 2026-12-31 (`../tpt-encoding`, pushed, `spec.txt` copied; CI gates and `deny.toml` pushed as `ee6d275`; CI green). Implementation is Phase 2.
- [~] `tpt-net`: skeleton repo created 2026-12-31 (`../tpt-net`, pushed, `spec.txt` copied; CI gates and `deny.toml` pushed as `54f803f`; CI green). TLS and `tpt-websec` checks are Phase 2 work.
- [ ] `tpt-store` (exists; confirm status)
- [ ] Scroll model in `tpt-layout-web` (§7.8 rules 3–5)
- [ ] UA stylesheet
- [ ] Basic `<audio>` and `<video>` progressive playback
- [ ] `tpt-cadence` audio decode in media process (sandbox deferred to Phase 4)
- [ ] `tpt-cadence` (missing; confirm or create)
- [ ] WebVTT in-band demux (§7.15.9)
- [ ] Only royalty-free codecs reachable (§7.15.3 table)
- [ ] Real pages load and render without JS
- [ ] WPT scoreboard published

---

## Phase 3: Interactive and advanced media (spec §15)

Deliver: `tpt-websec`, `tpt-webidl`, `tpt-webapi`, `tpt-js`, `tpt-wasm`, workers, `tpt-navigation`, MSE, WebCodecs, EME ClearKey, TextTracks, MediaRecorder if encoders are cleared.

Exit: interactive pages work. Origin model enforced. test262 scoreboard published. Media API conformance scoreboard published.

- [ ] `tpt-websec`: origin/site model, CORS, CSP, COOP/COEP, HSTS, partitioning, permissions policy (only place that computes origins, §6 rule 5)
- [ ] `tpt-webidl`: IDL parser and binding generator (§7.11 rule 4)
- [ ] `tpt-webapi`: API registry over existing crates
- [~] `tpt-js`: VM. Skeleton repo created 2026-12-31 (`../tpt-js`, pushed, `spec.txt` copied; CI gates and `deny.toml` pushed as `e2d3d3a`; CI green on re-run). Existing or new is still open (spec §17 Q17). The VM is the largest single item in Phase 3.
- [ ] `tpt-wasm` integration via `tpt-webidl` bindings
- [ ] Script fuel and broker termination (§7.11 rule 6)
- [ ] Workers
- [ ] `tpt-navigation`: navigation, session history, BFCache, download routing
- [ ] MSE over `tpt-kinetix` demux (§7.15.6)
- [ ] WebCodecs: `VideoDecoder`, `VideoEncoder`, `AudioDecoder`, `AudioEncoder`, `ImageDecoder` (§7.15.7)
- [ ] EME ClearKey, brokered, keys never in renderer (§7.15.8)
- [ ] TextTracks and `TextTrackCue` (§7.15.9)
- [ ] MediaRecorder, only if encoders are cleared (§7.15.10)
- [ ] Media API conformance scoreboard published
- [ ] test262 scoreboard published

---

## Phase 4: Sandboxed (spec §15, §6)

Deliver: process split, capability IPC, site isolation, permission broker, sandboxed media process.

Exit: renderer compromise does not yield ambient authority. Media parser compromise does not yield ambient authority. IPC fuzzed.

- [ ] Process split: browser, network, GPU, media, renderer (§6)
- [ ] Capability IPC with versioned schemas and fuzz targets (§7.12)
- [ ] Site isolation enforced (one renderer per site instance)
- [ ] Permission broker: explicit prompt and persistence rule per permission (§11 rule 5)
- [ ] Sandboxed media process (`tpt-archon` platform mechanisms; confirm IPC support, spec §17 Q16)
- [ ] Renderer and media parser compromise tests
- [ ] IPC fuzzing in CI

---

## Phase 5: Product (spec §15)

Deliver: shell, devtools, accessibility, downloads, print, profiles, canvas, SVG, WebAudio, WebRTC media integration, optional sync.

Exit: usable by humans.

- [ ] Shell: tabs, omnibox, navigation UI, prompts
- [ ] Profiles and profile management
- [ ] Persistence: settings, permissions, site settings, bookmarks, history, downloads (§7.13)
- [ ] Private browsing store (separate, non-persisting, §7.13 rule 3)
- [ ] Devtools
- [ ] Accessibility
- [ ] Downloads
- [ ] Print
- [ ] Canvas and SVG
- [ ] WebAudio
- [ ] WebRTC media integration (`tpt-webrtc`, missing; confirm)
- [ ] Optional sync (`tpt-replicate`, optional; not on the critical path)
- [ ] Optional history (`tpt-version`, optional; not on the critical path)
- [ ] Usable by humans: first end-to-end test with a real user session

---

## Open questions from spec §17 to resolve

Each becomes a verification task when its phase starts.

- [ ] Q1 What changed in the latest `tpt-kinetix` update?
- [ ] Q2 Does `tpt-kinetix` expose a browser-facing media facade?
- [ ] Q3 Is `tpt-kinetix-kg` fully excluded from production graphs?
- [ ] Q4 Did any KG-generated code reach shipped decoders?
- [ ] Q5 Is `libzstd` still default-on anywhere in the browser media path?
- [x] Q6 Is the AAC licensing decision settled? Yes: AAC is excluded entirely (decision 2026-12-31).
- [x] Q7 Does H.264 remain unpublished or platform-routed? Neither: H.264 is excluded entirely (decision 2026-12-31).
- [ ] Q8 Is CENC ClearKey verified against the target browser APIs?
- [ ] Q9 Does `tpt-kinetix` provide an HLS/DASH client, or only packaging?
- [ ] Q10 Does `tpt-audio` exist and satisfy the audio graph/I/O contract?
- [x] Q11 Do `tpt-net`, `tpt-js`, `tpt-url`, `tpt-encoding`, `tpt-sandbox`, `tpt-store` exist? Answered in `docs/inventory.md`: no local folder for the first five (also not on GitHub); `tpt-store` is a folder with source but no manifest.
- [ ] Q12 Is there a shared id/arena primitive in `tpt-math` or `tpt-archon` that §7.1 should use?
- [ ] Q13 Does `tpt-canvas::DisplayList` support everything §7.7 needs, or does it need a versioned extension?
- [ ] Q14 Does `tpt-text` support vertical writing modes to the degree `tpt-layout` does?
- [ ] Q15 Where does the compositor live: `tpt-nova`, `tpt-gpu`, or `tpt-browser`?
- [ ] Q16 Does `tpt-archon` provide capability IPC across OS processes, or only in-process?
- [ ] Q17 Is `tpt-js` existing or new? (still open; a skeleton repo now exists)
- [ ] Q18 Numeric type for CSS computed values: keep `f32`, or adopt a decimal from `tpt-math` for exact `calc()`?
- [ ] Q19 MSRV: maximum across the stack once de-stubbed and media is included?
- [ ] Q20 Does the AppFront tree already satisfy §7.2, or does it need an adapter crate?
