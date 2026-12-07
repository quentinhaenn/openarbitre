# ST-60 review (self-check only; the real review is run by the coordinator)

Sheet: `.ctdd/stories/ST-60/01_story.md`. Shipped in one PR with ST-56.

## Self-check
- AC-1 to AC-6 each have a test: `crates/agents/src/note.rs` (clean, 300/301), `crates/cli/src/wiring/agents_subs_tests.rs` (stored, shown, not in the key, nothing stored on refusal), `crates/web/ui/src/card.test.ts` (read from show). The panel renders the text through React (no raw HTML).
- Not touched: `gesture.rs`, `key.rs`, the deposit key, `agents_pilot.rs`.
- Wrong cases tried (each made a test fail): length check removed; `why` write inverted.

## debt (berzerk 2026-12-07)
- `conformance` not run locally (the GitHub `ci` check runs it). Mutation testing is suspended, so no `cargo mutants` run; catch-up files: `crates/agents/src/note.rs`, `crates/cli/src/wiring/agents_subs.rs`, `crates/cli/src/wiring/agents.rs`.
- A redeposit with another `why` keeps the first one (A-1), with no way to update it.
- `why` is plain text in the panel: no markdown, no folding of a long text (300 characters at most).
