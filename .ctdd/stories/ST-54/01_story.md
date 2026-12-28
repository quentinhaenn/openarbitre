# ST-54: Friction inbox

Light cycle (`docs/decisions/light-cycle.md`): size S, new module in its own namespace, no frozen-contract change (see Scope), no authorization, presence or executor.
Source: `.ctdd/cadre/04_plan.md` v4.3, "Friction inbox".

## Need

The pilot meets a friction (something that slows, annoys or is missing) in the middle of work. Today it is lost or kept in a head. They want to note it in one line from any screen, with where it happened, and decide later what to do with it.

## Scope

- New module `inbox` (crate `arbitre-inbox`), records `inbox/friction/<id>`, stored on entry through the store, never only in the page.
- Actions: `inbox.add`, `inbox.list`, `inbox.triage`. Also reachable from the CLI and MCP (derived), and from the web API (catalogue-driven).
- Frozen contract untouched: own namespace, no new record in `arbitre/`, no foundation command word. New refusal ids are add-only.
- The module is off until enabled (`DEFAULT_ON` is core, a Full zone: arbitration A-1). The Inbox screen offers the enabling.

## Acceptance criteria

- AC-1 Capture: `inbox.add` takes a text (1 to 500 characters once trimmed), an optional `kind` (`friction` default, or `need`: frame 08 has both tabs) and optional `project`, `screen`, `ref` (a request or story id) and `screenshot`. It returns the entry with an id, the time and status `new`. Whitespace only: refused `friction_empty`.
- AC-2 A screenshot stays a local file: only its path is stored, never its content; a value that is a URL (`://`) is refused `screenshot_not_local`.
- AC-3 List: `inbox.list` returns the entries, oldest first, `status` filtering (`new` by default, or `story`, `backlog`, `drop`, `all`). An unreadable record is skipped and reported by `revalidate`.
- AC-4 Triage: `inbox.triage {id, to}` with `to` one of `story`, `backlog`, `drop` moves a `new` entry. An unknown id is refused `friction_unknown`; an entry already triaged is refused `friction_triaged`.
- AC-5 Stored on entry: after `add` the entry is in the store (a later call reads it back), not held by the caller.
- AC-6 Interface: the greyed Inbox becomes real when the catalogue offers `inbox.list`, `inbox.add`, `inbox.triage`; the top bar pen or the F key (ignored while typing in a field) opens a one-line capture from any screen, with Friction/Need tabs, the current screen, project and request shown, Enter to save, Esc to cancel, an optional screenshot file path; the sidebar Inbox shows the count to triage; the screen lists and triages. With the module off, the screen offers to enable it.

## Out of scope

- "story" triage only records the decision; it does not create a plan item or story file (arbitration A-2).
- Frame 08's "Attach a screenshot of this screen" (capturing the screen from the browser): needs a server route that writes a file, which is not a wiring of the foundation. The capture takes the path of a local file instead (arbitration A-3).
- Editing an entry or re-triaging it.

## Tasks

- T-1 Crate `arbitre-inbox`: record decode, `add`, `list`, `triage`, `revalidate`, tests with wrong cases.
- T-2 Wire the module (`Cargo.toml` of the CLI, `all()`), CLI test through the binary.
- T-3 UI: model + capture modal + Inbox screen, remove `GREYED.inbox`, tests, rebuild `crates/web/dist`.
- T-4 Phase 8 review, CI green, PR.
