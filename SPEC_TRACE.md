# Spec trace

This file maps [spec.txt](spec.txt) sections to modules, algorithms, and tests
(spec §14, CI gate "spec-trace check"). It is empty because no engine code exists
yet. Phase 0 starts the first rows.

Status key: **done** = implemented and tested. **partial** = implemented with the
gap named in the last column. **todo** = not started.

| Spec | Requirement | Module | Tests | External | Status | Known gaps |
| --- | --- | --- | --- | --- | --- | --- |
| §2 P1 | Dual licence MIT OR Apache-2.0 | `LICENSE-MIT`, `LICENSE-APACHE` | n/a | n/a | done | Per-file headers not yet decided. |
| §2 P2, §8.7 | Dependency licence allowlist | `deny.toml` | `cargo deny check licenses` (CI) | n/a | todo | CI not wired yet. |
| §7.1 | Identity contract (`NodeId`, `BoxId`, `StyleId`) | not started | not started | n/a | todo | |
| §7.5 | Numeric contract and conversions | not started | not started | n/a | todo | |
| §7.14 | Conformance harness (`tpt-testkit`) | not started | not started | not run | todo | |
