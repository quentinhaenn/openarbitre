# ST-104: specs

Sources: `crates/agents/src/triage.rs`, `crates/cli/src/mcp/call.rs` (gate, catalogue test), `crates/cli/src/wiring/agents_progress.rs` (`progress_list`, `check`), `agents_epic.rs`, `docs/contract/ST-94.md`, `.ctdd/stories/ST-94/02_specs.md` (RG-94-1, 7, 9).

## Decisions
- **D-1 No new outcome.** `inbox.propose {to, text, ref}` already carries a duplicate: `to: drop`, `text` (500 characters) names the existing item and its state, `ref` = a label shared with the existing item's note. The pilot reads the text and accepts or dismisses. The "link" is the id in the text (`ST-52`, epic name). Extension needed: none.
- **D-2 Two read-only actions.** `agents.epic.list` (epics with their stories, ids and titles: planned work) and `agents.progress.list` (stories with steps and tasks from `state.json`: done and in progress). Neither is `mutating`; neither writes.
- **D-3 `repo` pinned.** `agents.progress.list` takes absolute `repo` paths and reads their `.ctdd/stories`. A triager is refused any `repo` but the one of its session (the repository of its session record), else `triage_forbidden`; no `repo` is filled with the session's. `agents.epic.list` takes no path. `plan.list` is not added (out of scope).

## Rules
**RG-104-1** `triage::ALLOWED == ["agents.epic.list", "agents.progress.list", "inbox.list", "inbox.propose"]`; `allow_rules()` gives the four `mcp__arbitre__...` rules; `check_allowed` passes those four and refuses the rest `triage_forbidden`. AC: `agents.epic.drop`, `agents.epic.open`, `agents.roadmap.dates.set`, `agents.progress.listx`, `plan.list` refused; the catalogue test lists exactly the four names; the settings file of a triager holds the four rules.

**RG-104-2** A triager's `agents.progress.list` with a `repo` other than its own repository: `triage_forbidden`, nothing read. With its own or none: output as for anyone. Other roles: unchanged. AC: both cases, plus another role with another repo still passes.

**RG-104-3** The prompt names the four tools (a test asserts every action it names is in `ALLOWED`, as RG-94-9), orders: call `agents.epic.list` and `agents.progress.list` once, then `inbox.list`; before proposing, compare each note to the epics, story ids, titles and task notes; on a match propose `to: drop`, `text` starting `Already exists as <id> (planned|in progress|done): ...` with one line on any detail worth merging, `ref` = the label of the matched item. No match: as before. Stays a fixed frame without note text. AC: prompt test asserts the four names, the words `Already exists as` and `drop`, and no note text.

**RG-104-4** `inbox.propose`, `inbox.accept`, role, launch and every other ST-94 rule are unchanged.

## Contract additions (`docs/contract/ST-104.md`)
Add-only: the triager role may also call `agents.epic.list` and `agents.progress.list` (refusal id `triage_forbidden` unchanged; it now also covers a `repo` outside the session's repository). This widens ST-94's "any action but `inbox.list` and `inbox.propose`" for the role: stated, no frozen-contract change.

## Wrong cases to try
A write action added to `ALLOWED`; a triager reading another repo; the `repo` pin removed; a prompt naming a tool not in `ALLOWED`; a `drop` text without the id.
