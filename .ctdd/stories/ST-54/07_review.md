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
