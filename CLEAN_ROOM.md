# Clean-room policy and provenance log

`tpt-browser` follows the clean-room rule in [spec.txt](spec.txt) §2.1 (P3) and
the oracle/ingestion firewall in §2.2 (P12).

## Rules

Contributors must not:

- copy, port, or translate code from other browser engines (Blink, Gecko, WebKit,
  LibWeb, Servo, Stylo) or from FFmpeg
- wrap CSS parsers or style engines (`cssparser`, `selectors`, `lightningcss`,
  `stylo`) or the HTML parser `html5ever`
- paste implementation code from Stack Overflow or other copyleft sources
- add a dependency whose licence is not allowed by `deny.toml` (spec §2 P2)
- use AI-generated code that reproduces non-permissive implementation code

Contributors should:

- read public specifications and cite the spec section in doc comments
- write their own implementation and tests
- add a row to the log below for each batch of work, including AI-assisted work

Black-box oracles (for example web-platform-tests, reference decoders) may be used
to compare output. Their source and assets are not vendored into this tree (P8).

## Provenance log

| Date | Contributor | What was written | Sources | Review status |
| --- | --- | --- | --- | --- |
| 2026-12-15 | Repository owner, with an AI coding assistant | Project files: `LICENSE-MIT`, `LICENSE-APACHE`, `deny.toml`, `.gitignore`, this file, `SPEC_TRACE.md`, `README.md`. `LICENSE-APACHE` is the unmodified Apache-2.0 text copied from `tpt-css`. | `spec.txt` in this repository, and the standard MIT and Apache-2.0 licence texts. | Copied licence text. No code. |

## Notes on the log

- The log names roles, not personal details.
- "AI-assisted" rows must say which parts were generated.
- No row has been reviewed by a second person yet.
