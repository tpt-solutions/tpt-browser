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
- [x] Scope of this checklist: full roadmap, Phase 0 broken down in detail
- [x] New repos live as sibling folders (§5.3)
- [x] Sibling-repo edits: tracked only
- [x] Platforms: all targets from Phase 0
- [x] Spec file stays `spec.txt`
- [x] Git repo initialised (no commits yet)
- [x] Rust toolchain: pinned to 1.100.1 in `rust-toolchain.toml`. MSRV set to 1.97 (highest declared MSRV among tpt-testkit, tpt-raster, tpt-simd, tpt-colour; revisit as members are added; spec §17 Q19).

---

## Phase -1: De-stub and media gates (spec §9)

Exit: one lockfile, no stubs, one colour type, one text engine, `cargo tree -d` clean, media capability matrix verified.
Tracked only. Sibling-repo edits are not started.

Sibling folders found: `tpt-text`, `tpt-kinetix`, `tpt-math`, `tpt-simd`, `tpt-crypto`, `tpt-gpu`, `tpt-archon`, `tpt-nova`, `tpt-media`, `tpt-wasm`, `tpt-audio`, `tpt-appfront`, `tpt-store`, `tpt-css`, `tpt-html`, `tpt-dom`, `tpt-layout-web`, `tpt-paint`, `tpt-webidl`, `tpt-webapi`, `tpt-websec`, `tpt-navigation`, `tpt-uir`, `tpt-browser`.

Not cloned locally, but exist on GitHub at `github.com/tpt-solutions/<name>` (master branch, checked via public API):
`tpt-layout`, `tpt-canvas`, `tpt-raster`, `tpt-colour`, `tpt-cadence`, `tpt-testkit`, `tpt-query`, `tpt-model`, `tpt-webrtc`, `tpt-replicate`, `tpt-version`, `tpt-operations`.

Not found on GitHub (public API returned 404; private repos also return 404 unauthenticated, so they may still exist):
`tpt-colour-manage`, `tpt-colour-icc`, `tpt-net`, `tpt-js`, `tpt-url`, `tpt-encoding`, `tpt-sandbox`, `tpt-kinetix-kg`.

Note: `tpt-browser` itself has no GitHub repo yet (404). It needs creating before its first push.

- [x] Locate the missing repos on GitHub (12 found, 8 not found publicly; see lists above)
- [ ] Confirm whether the 8 not-found repos are private, unnamed differently, or not yet created
- [x] Clone the 12 GitHub-hosted repos into sibling folders (done: tpt-layout, tpt-canvas, tpt-raster, tpt-colour, tpt-cadence, tpt-testkit, tpt-query, tpt-model, tpt-webrtc, tpt-replicate, tpt-version, tpt-operations)
- [x] Fetch `tpt-kinetix` (already cloned locally; up to date with origin/master at d9d5ddb, v0.3.0 release line)
- [ ] `tpt-canvas`: replace stale `math`, `color`, `text`, `raster`, `testkit` modules with real crates
- [x] `tpt-raster`: replace `stubs/` (tpt-color, tpt-canvas, tpt-testkit) with real crates. Done: `Surface` implements `tpt_canvas::CanvasBackend`; stubs deleted; 0 test failures, clippy `-D warnings` clean, `thumbv7em-none-eabihf` and `wasm32` builds pass. Unsupported operations are counted, not drawn (stroke, glyphs, images, clip, blend, layers, blur, multi-stop gradients). `tpt-raster` owns rasterisation (decision 2026-12-28).
- [ ] `tpt-query`: replace local data model with `tpt-model`
- [ ] `tpt-replicate`: replace `stubs/` (tpt-operations, tpt-primitives, tpt-uir) with real crates
- [ ] `tpt-layout`: replace git-pinned `tpt-text` adapter in `tools/` with a single workspace-pinned adapter
- [ ] Rename `tpt-color` references to `tpt-colour` (keep a deprecated alias only if needed, with a removal date). Done in `tpt-raster`; still open in `tpt-canvas`, `tpt-text`, `tpt-testkit`, `tpt-colour`, `tpt-operations`.
- [ ] Fix stale README claims across repos
- [ ] `tpt-text`: reconcile claimed Unicode version with actual data version, record known failures
- [ ] Pin the updated `tpt-kinetix` commit/release
- [ ] Run the §7.15.16 media verification checklist (18 items)
- [ ] Confirm `tpt-kinetix-kg` is not in any production graph
- [ ] Confirm browser media features pull no C dependencies and no server runtimes
- [ ] Resolve or explicitly gate AAC and H.264 publication policy (§7.15.3)
- [ ] Resolve duplicate dependency issues (e.g. `rand_core`)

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
- [~] `Cargo.lock` generated (committed once the first commit is made)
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
- [ ] §7.1 `FragmentMap` struct (owned by `tpt-layout-web`; stub the type here)
- [ ] §7.2 `StyleTree` trait
- [ ] §7.3 `ComputedStyle` → `LayoutStyle` / `PaintStyle` projection types (`LayoutStyle` stays `Copy`)
- [ ] §7.4 `TextMeasurer` trait contract (implemented by `tpt-text`)
- [x] §7.5 numeric types: `CssNum` (f32), `Px` (i32, 1/64 px), `Fx` (16.16), `Rational` timebase (`src/contracts/numeric.rs`, `src/contracts/rational.rs`)
- [x] §7.5 mandatory conversions in one module: `Fx→Px`, `f32→Px`, `Px→Fx`, `f32→u8` (`round_to_u8`); halves away from zero. `Px→f32` included. `round_to_u8` is a stand-in until `tpt-raster` exists.
- [x] §7.5 round-trip tests asserting each documented loss bound (in `numeric.rs` and `rational.rs`)
- [ ] §7.6 colour: one canonical colour type from `tpt-colour`, with `tpt-canvas::Color` as alias/adapter
- [ ] §7.7 paint/stacking contract types (`DisplayList` reference, `unsupported()` counter)
- [ ] §7.8 viewport and scroll contract types
- [ ] §7.9 `Environment` struct
- [ ] §7.9 container-query loop: constant max 4 passes, document order, non-convergence diagnostic
- [ ] §7.10 `ResourceLoader` capability trait (no I/O in engine crates)
- [ ] §7.12 IPC: versioned message schema, bounded deserialisation, unforgeable handles (types only)
- [ ] §7.13 persistence: `tpt-model`-based record types, version + migrations (types only)
- [ ] §7.15.4 `MediaPacket`, `VideoFrame`, `AudioBuffer` types with rational timestamps
- [ ] §7.15.12 `VideoColorMetadata` type (public)
- [ ] §7.15.2 media capability matrix type with all required flags, including `hardware_accelerated = false`

### 0.5 Identity, numeric and colour tests

- [x] Generational id tests: stale id → `None`, no slot reuse
- [x] Numeric round-trip tests, one per seam (§7.5 rule 3)
- [x] Rounding tests: halves away from zero (§7.5 rule 1)
- [ ] Projection tests: `LayoutStyle` remains `Copy` (compile-time assert)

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
- [ ] A/V sync drift test harness (§7.15.5)

### 0.9 Process skeleton (spec §6, Phase 0 exit)

- [ ] Empty renderer composes every participating crate
- [ ] Browser process skeleton: capability broker, shell placeholder
- [ ] Renderer process skeleton: no ambient authority (types only in Phase 0)
- [ ] Site isolation design recorded in a repo design doc (enforced Phase 4)

### 0.10 CI gates (spec §14) — every repo

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] `cargo test --no-default-features`
- [ ] `cargo build` no_std target
- [ ] `cargo build` wasm32 target
- [ ] `cargo deny check licenses bans sources advisories` (all targets, all features)
- [ ] `cargo tree -d` (fails on duplicates)
- [ ] Unsafe audit (unsafe only in quarantined platform crates, P6)
- [ ] Prod-footprint check
- [ ] Determinism digest check
- [ ] Fuzz smoke
- [ ] Spec-trace check (`SPEC_TRACE.md`)
- [ ] Bench regression (baseline required, missing baseline = fail)

### 0.11 Browser-specific CI gates (spec §14)

- [ ] No stub crates in production graph
- [ ] No `tpt-kinetix-kg` in production graph
- [ ] No C or `-sys` dependencies in pure-Rust core (P5)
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
- [ ] `tpt-url` (missing; confirm or create)
- [ ] `tpt-encoding` (missing; confirm or create)
- [ ] `tpt-net` (missing; confirm or create), with TLS and `tpt-websec` checks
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
- [ ] `tpt-js`: VM (existing or new; spec §17 Q17, largest single item in Phase 3)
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
- [ ] Q6 Is the AAC licensing decision settled?
- [ ] Q7 Does H.264 remain unpublished or platform-routed?
- [ ] Q8 Is CENC ClearKey verified against the target browser APIs?
- [ ] Q9 Does `tpt-kinetix` provide an HLS/DASH client, or only packaging?
- [ ] Q10 Does `tpt-audio` exist and satisfy the audio graph/I/O contract?
- [x] Q11 Do `tpt-net`, `tpt-js`, `tpt-url`, `tpt-encoding`, `tpt-sandbox`, `tpt-store` exist? Answered in `docs/inventory.md`: no local folder for the first five (also not on GitHub); `tpt-store` is a folder with source but no manifest.
- [ ] Q12 Is there a shared id/arena primitive in `tpt-math` or `tpt-archon` that §7.1 should use?
- [ ] Q13 Does `tpt-canvas::DisplayList` support everything §7.7 needs, or does it need a versioned extension?
- [ ] Q14 Does `tpt-text` support vertical writing modes to the degree `tpt-layout` does?
- [ ] Q15 Where does the compositor live: `tpt-nova`, `tpt-gpu`, or `tpt-browser`?
- [ ] Q16 Does `tpt-archon` provide capability IPC across OS processes, or only in-process?
- [ ] Q17 Is `tpt-js` existing or new?
- [ ] Q18 Numeric type for CSS computed values: keep `f32`, or adopt a decimal from `tpt-math` for exact `calc()`?
- [ ] Q19 MSRV: maximum across the stack once de-stubbed and media is included?
- [ ] Q20 Does the AppFront tree already satisfy §7.2, or does it need an adapter crate?
