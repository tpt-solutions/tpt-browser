# tpt-kinetix verification (spec §7.15.16)

Status key: **pass** = checked and met. **partial** = some of it met, the rest named. **fail** = checked and not met. **not checked** = no evidence gathered in this pass.

Pinned commit: `84157b6bfdcfc1841d915f8e42bd36b5f63e4e1b` (`master`, equal to `origin/master`). Latest tag: `v0.3.0`.
Method: `cargo tree -e normal` (production graph) on `tpt-kinetix-core`, `-demux`, `-mux`, `-av1`, `-vp9`, `-bitstream`, `-lossless`, `-lean`, plus greps of the source and docs. Nothing was built or tested in `tpt-kinetix`. Its own `Cargo.lock` and working tree were not changed.

The spec's §7.15.16 block lists **17** items. `TODO.md` said 18. This report uses the spec's 17.

| # | Item | Status | Evidence |
| --- | --- | --- | --- |
| 1 | Latest commit/release tag | pass | `84157b6` on `master`; newest tag `v0.3.0`. Pin is recorded here. Not yet written into a `Cargo.toml`. |
| 2 | Crate/module list | pass | 25 workspace members (the `[workspace] members` list in `Cargo.toml`), including `tpt-kinetix-kg`, `-splat`, `-stream`, `-ffi`, `-py`, `-node`. Browser-relevant decoders: `-core`, `-demux`, `-mux`, `-av1`, `-vp9`, `-bitstream`, `-lossless`, `-lean`. |
| 3 | Licence and `deny.toml` status | not checked | `deny.toml` exists with a licence allowlist. `cargo deny` was not run on `tpt-kinetix`. |
| 4 | `tpt-kinetix-kg` excluded from production graphs | pass (default features) | Not in the normal graph of any browser-relevant crate. It is in the workspace. `tpt-kinetix-demux` names it in a comment: its `http` feature (off by default) pulls `ureq`, not KG. |
| 5 | Any KG-generated code in shipped decoders | not checked | Needs a code-provenance review. Not attempted. |
| 6 | libzstd or other C default-on | pass for the browser graph (normal and build graphs, no `cc`, `-sys`, `bindgen` or `cmake`); fail in the workspace | `tpt-kinetix-splat` defaults to `zstd-encode`, which pulls the C `zstd` crate. Splat is not in any browser-relevant decoder's normal graph. |
| 7 | splat/stream/tokio gated off for browser use | pass | No `tokio`, `tpt-kinetix-stream` or `tpt-kinetix-splat` in the normal graphs of the browser-relevant crates. |
| 8 | `rand_core` and other duplicates | partial | `rand_core` does not appear in any browser-relevant normal graph. `tpt-kinetix-av1` has 31 duplicate lines in its normal graph, through `rav1e` 0.8.1 (an encoder). `cargo tree -d` on `demux` shows duplicates only under dev-dependencies (`criterion`). |
| 9 | AAC licensing decision settled | partial | `PATENTS.md` and `docs/what-works-with-my-files.md` say AAC is not published by the repo. Browser-side gating is still open (spec §7.15.3, TODO Q6). |
| 10 | H.264 unpublished or platform-routed | partial | `PATENTS.md` says H.264 is not published from the repo. `out-kinetix-h264` is a workspace member. It is not in the checked graphs. |
| 11 | CENC ClearKey verified | partial | Tests exist (`tpt-kinetix-cli/tests/cenc_package.rs`, `live_cenc.rs`). `pssh_clearkey` is public in `tpt-kinetix-mux`. Not run here. Verification against the target browser APIs is open (TODO Q8). |
| 12 | fMP4/CMAF append path exposed | partial | `FragmentWriter` (fMP4 writing) is public in `tpt-kinetix-mux`. An MSE-style append parser was not found. |
| 13 | WebVTT demux/mux exposed | partial | `tpt-kinetix-core::webvtt` is public. `tpt-kinetix-demux` exposes `MkvCue`. A WebVTT demux API for the browser was not found. |
| 14 | Capability reporting machine-readable | pass (kinetix `d2fe49d`, not yet pinned) | `tpt-kinetix doctor --json` prints one object: `container`, `playable`, `failures`, `tracks` (kind, codec, size), `findings` (level, message). Unit-tested; smoke-run on a hand-built IVF. The browser's matrix (`src/contracts/media_caps.rs`) has no default records, so nothing is checked against it yet. |
| 15 | WASM decode path verified | partial | CI builds only `tpt-kinetix-core` and `tpt-kinetix-demux` for `wasm32`. The AV1 and VP9 decoders are not built for wasm. |
| 16 | Real-time allocation contract documented | fail (contract now written; code does not meet it) | `tpt-kinetix/docs/real-time-contract.md` (2027-01-01) states the §7.15.14 contract and the status per decoder. `RealtimeDecoder::decode` fails allocation-free: it copies slices and clones the reference each call. Lock-free passes for that path; panic-free is not verified. AV1 and VP9 are not checked. |
| 17 | Timestamp and colour metadata types public | partial | `pub struct VideoColor` in `tpt-kinetix-core/src/stream.rs`. No public timebase or rational timestamp type was found in `core`. |

## Blocking findings for the browser

- Item 14 is resolved in kinetix (`doctor --json`). The browser still needs a check that reads that JSON against `CapabilityMatrix` records; that check waits until the matrix has records that `tpt-kinetix` verification supports.
- Item 16 means §7.15.14 (real-time decode) cannot be claimed.
- Item 8 means the AV1 decoder's production graph has duplicate versions. `multiple-versions = "deny"` in `tpt-kinetix`'s own `deny.toml` should reject this, so the workspace policy and the graph disagree. Not verified by running `cargo deny`.
- Item 6: the splat crate's default feature brings in C code. This is not in the browser graph. It stays a workspace-level default that the browser must never enable.
