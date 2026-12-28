# Site isolation design

Status: design recorded in Phase 0 (TODO.md §0.9). Enforcement is Phase 4.
Spec references: §6 rules 1–5, §11 rules 1–2, §7.12 (IPC), §5.2 (`tpt-websec`).

## Principle

Site isolation is designed now, not retrofitted (spec §6 rule 4). Phase 0 fixes the
types and the authority model that enforcement will use. The process split does not
exist yet. Nothing in this document is enforced by the Phase 0 code.

## Who computes what

- Origin, site and storage key are computed only in `tpt-websec` (spec §6 rule 5).
  No other crate, including this shell, derives a site from a URL.
- The browser process asks `tpt-websec` for a site key when it picks a renderer. The
  renderer never computes its own site.
- Storage keys are computed by `tpt-websec` and passed to the storage layer. The
  storage layer does not compute them (spec §7.13 rule 2).

## Renderer assignment (Phase 4 target)

- One renderer process per site instance (spec §6). A navigation whose site key
  differs from the current renderer's key gets a new renderer.
- The browser process records `site key -> renderer` and never hands a renderer a
  handle for another site's storage, network grant or media grant.
- Cross-site iframes run in a separate renderer. Same-site iframes may share one.
  The spec does not state this rule (no mention of iframes or cross-site), so the
  exact boundary is open and belongs to `tpt-websec`.

## Authority in a renderer

A renderer starts with no grants (`src/process/renderer.rs`). Every capability is a
`CapabilityHandle` issued by the broker (`src/process/browser.rs`) and checked on use.
A renderer compromise therefore yields only the grants for its own site instance.

## Messages

- Every IPC message is an envelope with a version and a bounded length
  (`src/contracts/ipc.rs`). Malformed input terminates the sender, not the broker.
- Handles are never inferred from message contents. They are transferred explicitly.

## Open items for Phase 4

- Cross-process handle transport: depends on `tpt-archon` IPC support (spec §17 Q16).
- Site key definition and the cross-site iframe rule: owned by `tpt-websec`.
- Shared memory for frames and buffers: granted and revocable (spec §7.12 rule 3).
- Whether the GPU process holds per-site state, or only per-surface state.
