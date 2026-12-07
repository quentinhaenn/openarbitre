# ST-54 review (phase 8, light cycle)

The `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff; both returned instructions only (no sub-agent run), so their checklists were applied by hand by the implementing session. This is a self-review, not an independent read: a human or fresh-session read of the PR is still the real second look.

## Verdict: approved with the notes below

## Story conformity

| AC | Where | Test |
|----|-------|------|
| AC-1 capture, `friction_empty` | `crates/inbox/src/lib.rs` `add` | `add_returns_the_entry_...`, `whitespace_only_text_...` |
| AC-2 screenshot path only, URL refused | `add` | `a_screenshot_is_kept_as_a_local_path_...` |
| AC-3 list, filter, unreadable skipped | `list`, `decode`, `revalidate` | `list_is_oldest_first_...`, `an_unreadable_record_...` |
| AC-4 triage, `friction_unknown`, `friction_triaged` | `triage` | `triage_*` (3 tests), CLI test |
| AC-5 stored on entry | `ctx.store.apply`, read back via a fresh call | first test, CLI test (separate processes) |
| AC-6 interface | `screens/Inbox.tsx`, `inbox.ts`, `App.tsx`, `greyed.ts` | `inbox.test.ts` (model, context); the screens themselves are not unit tested (Gen zone, project habit) |

## Wrong cases tried

Rust (11 mutants incl. kind default and kind validation, all caught after one test was added): empty-text check removed, URL check changed, triaged guard inverted, id collision loop removed, status filter always true, sort reversed, bad-status check removed (survived at first, caught after the odd-status record was added to the revalidate test), default status `all`.
UI: F key typed in a field (caught), a need read back as a friction (caught), `ref` taken from the page instead of `g` (caught), default status `drop` instead of `new` (survived at first, caught after a row without status was added).

## Frame 08 check (ST-45 wireframe)

Done: where I am attached (screen, project, request, shown as a line), one line, Enter saves, Esc cancels, pen icon and F key (ignored in fields), Friction/Need tabs, Inbox listing with story/backlog/drop, count on the sidebar Inbox. Not done: capturing the screen itself (A-3); the frame's screenshot checkbox is a checkbox revealing a file path field. Original wording "could ride on `arbitre.item.*`" is not followed: the module keeps its own records (no frozen-contract change).

## Ponytail pass

- One crate and one file of logic (about 250 lines), no trait, no helper shared with `arbitre-plan` (its helpers are `pub(crate)`; two small copies, a third would call for a shared one).
- No pagination, no edit, no re-triage, no id prefix: out of scope in the story.
- `store_error`/`apply_error` repeat `plan`'s mapping: kept (cross-crate, 15 lines); move to core in a later boy-scout PR if a third module needs it.
- Nothing to delete found.

## Notes for the pilot

- A-1: module is off by default; the screen offers an Enable button. See `arbitrations.md`.
- A-2: "story" triage records the decision only.
- Surfaces validate the input against the schema before `execute`, so `triage` does not re-check `to`; a direct caller bypassing that would write an unreadable status (skipped by list, reported by revalidate).

## Independent review

Fresh-session read of the diff (reviewer and ponytail-review skills invoked; no CI script run, targeted tests only).

Verdict: merge after the two test fixes below (done).

Checked and holding:
- Triage once per entry: `friction_triaged` guard, wrong case run (guard disabled), a test fails. Unknown id refused; an unreadable record also reads as unknown.
- Module gate: off modules are refused by the foundation before `execute`; the CLI test now pins exit code 4.
- Inputs are checked against the schema on every surface (`serve/gate.rs`, MCP `call.rs`, CLI parser), so the `expect("just written")` calls and the unchecked `to` and `kind` cannot be reached with bad values. Text is capped at 500, screenshot at 1000, others at 200.
- Trust boundary: the screenshot is stored as a string, never opened or fetched by the server; the UI renders it as text (no link, no `href`), and React escapes the text. Nothing is interpolated into a path or command.
- Mutations tried (each reverted): triaged guard disabled, URL check narrowed to `http://`, text trim removed, id collision loop made a no-op (hangs, caught by timeout). All caught.
- Reuse: error mappers copy `plan`'s (noted by the author, two copies, acceptable). No dead code found. Ponytail: nothing worth cutting (net: 0 lines).
- Frame 08: tabs, one line, context line, Enter/Esc, pen and F key, screenshot option, count on the sidebar: covered. Screen capture itself is A-3.

Fixed (own commits):
- The CLI "off by default" assertion was `!= 0`; now `== 4`, and a bad `--to` is asserted refused (code 2).
- The URL refusal was only tested with `https://`; added a `file://` case.

Left, for Quentin:
- The URL check is the literal `://` (as AC-2 says): `data:` or `javascript:` strings pass as a "path". Harmless today (stored and shown as text, 1000 chars max); revisit if the screenshot ever becomes a link or is read by the server.
- Triage is read then write, not one transaction: two devices triaging the same entry at once both succeed, last write wins. Same ceiling as `plan` (`ponytail:` in `item.rs`); fine for a single-pilot inbox.
- The screens (`Inbox.tsx`, `Capture`) have no unit test (Gen zone, project habit).
