# Repo inventory

Spec references: §5.2 (repo inventory), §15 Phase 0. Recorded from the local sibling
folders in `d:\Programming\1PRODUCTION\Open Source\` on 2026-12-28. Nothing outside this
repo was edited to produce it.

Status key:

- **exists**: a folder with a crate manifest and Rust source.
- **source only**: Rust source, but no manifest at the folder root.
- **folder only**: the folder exists but holds no Rust source.
- **missing**: no local folder. The GitHub check is noted where it was done (TODO.md, Phase -1).
- **stub?**: `todo!()` or `unimplemented!()` found in at least one file. This is a rough
  marker. It does not prove the crate is a stub.

`.rs` counts exclude `target/`. Versions are the top-level `version =` line of the manifest.

## Assumed crates (spec §15 Phase 0 list)

| Crate | Local status | `.rs` files | Version | Stub markers | Notes |
| --- | --- | --- | --- | --- | --- |
| `tpt-math` | exists | 162 | (workspace manifest) | none | Spec Q12 asks whether it has a shared id/arena primitive. Not checked. |
| `tpt-simd` | exists | 277 | 0.1.1 | none | |
| `tpt-crypto` | exists | 239 | 0.1.0 | none | |
| `tpt-webrtc` | exists | 65 | 0.1.0 | none | Also on GitHub (TODO Phase -1). |
| `tpt-gpu` | exists | 224 | 0.1.0 | none | Spec Q15: compositor location open. |
| `tpt-archon` | exists | 190 | 0.1.0 | none | Spec Q16: cross-process IPC not verified. |
| `tpt-nova` | exists | 158 | 0.1.0 | none | Spec Q15: compositor location open. |
| `tpt-media` | exists | 180 | 0.2.0 | 1 file | |
| `tpt-wasm` | exists | 161 | 0.1.0 | none | |
| `tpt-audio` | exists | 95 | 0.1.0 | none | Spec Q10: audio graph contract not verified. |
| `tpt-appfront` | exists | 146 | 0.2.0 | 2 files | |
| `tpt-store` | source only | 55 | n/a | none | No `Cargo.toml`. Spec Q11 and Phase 2 say "confirm status". |

## Crates the spec lists as unknown or missing

| Crate | Local status | Notes |
| --- | --- | --- |
| `tpt-net` | missing | Not on GitHub (TODO Phase -1). |
| `tpt-js` | missing | Not on GitHub. Spec Q17: existing or new is open. |
| `tpt-url` | missing | Not on GitHub. |
| `tpt-encoding` | missing | Not on GitHub. |
| `tpt-sandbox` | missing | Not on GitHub. |
| `tpt-kinetix-kg` | missing | Not on GitHub. Must stay out of production graphs (§14). |
| `tpt-colour-manage` | missing | Not on GitHub. Needed for §7.6 gamut mapping. |
| `tpt-colour-icc` | missing | Not on GitHub. Needed for §7.6 ICC handling. |

## Other crates named in the spec or TODO

| Crate | Local status | `.rs` files | Version | Stub markers |
| --- | --- | --- | --- | --- |
| `tpt-kinetix` | exists | 533 | (workspace manifest) | 1 file |
| `tpt-cadence` | exists | 199 | 0.1.0 | none |
| `tpt-css` | exists | 109 | 0.1.0 | none |
| `tpt-text` | exists | 47 | 0.1.0 | none |
| `tpt-websec` | folder only | 0 | n/a | n/a |
| `tpt-html` | folder only | 0 | n/a | n/a |
| `tpt-dom` | folder only | 0 | n/a | n/a |
| `tpt-layout-web` | folder only | 0 | n/a | n/a |
| `tpt-paint` | folder only | 0 | n/a | n/a |

## GitHub-hosted crates (cloned per TODO Phase -1, not inspected here)

TODO Phase -1 records these 12 as cloned into sibling folders. This inventory did not
open them, so their status is taken from TODO.md:
`tpt-layout`, `tpt-canvas`, `tpt-raster`, `tpt-colour`, `tpt-cadence`, `tpt-testkit`,
`tpt-query`, `tpt-model`, `tpt-webrtc`, `tpt-replicate`, `tpt-version`, `tpt-operations`.

## Not checked by this inventory

- Whether each crate's API matches the §7 contracts. Only presence and source size were checked.
- Whether any crate depends on a forbidden crate from `deny.toml` (`symphonia`, `wasmtime`, etc.).
  That needs `cargo tree` in each repo.
- `cargo tree -d` duplicate status, and licence status. These need the sibling manifests to build.
