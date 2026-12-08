# ST-104: specs

Sources: `crates/agents/src/triage.rs`, `crates/cli/src/mcp/call.rs` (gate, catalogue test), `agents_epic.rs`, `docs/contract/ST-94.md`, `.ctdd/stories/ST-94/02_specs.md` (RG-94-1, 7, 9).

## Decisions
- **D-1 No new outcome.** `inbox.propose {to, text, ref}` already carries a duplicate: `to: drop`, `text` (500 characters) names the existing item and its state, `ref` = a label shared with the existing item's note. The pilot reads the text and accepts or dismisses. The "link" is the id in the text (`ST-52`, epic name). Extension needed: none.
- **D-2 Two read-only actions.** `agents.epic.list` (epics with their stories, ids and titles: planned work) and `agents.progress.list` (stories with steps and tasks from `state.json`: done and in progress). Neither is `mutating`; neither writes.
- **D-3 No repo pin (devil's advocate, `05_devil.md`).** Both lists return every local project of the same pilot whatever the input, and the inbox is global: a pin would confine nothing and break duplicate detection across projects. The triager reads every local project, read only. `plan.list` is not added (out of scope).

## Rules
**RG-104-1** `triage::ALLOWED == ["agents.epic.list", "agents.progress.list", "inbox.list", "inbox.propose"]`; `allow_rules()` gives the four `mcp__arbitre__...` rules; `check_allowed` passes those four and refuses the rest `triage_forbidden`. AC: `agents.epic.drop`, `agents.epic.open`, `agents.roadmap.dates.set`, `agents.progress.listx`, `plan.list` refused; the catalogue test lists exactly the four names; the settings file of a triager holds the four rules.

**RG-104-2** The prompt names the four tools (a test asserts every action it names is in `ALLOWED`, as RG-94-9), orders: call `agents.epic.list` and `agents.progress.list` once, then `inbox.list` (reading both before the first propose is the prompt's order, not a tested criterion); compare each note to the epics, story ids, titles and task notes, ignoring work items named `triage-...` (pseudo items); on a match propose `to: drop`, `text` starting `Already exists as <id> (planned|in progress|done): ` followed by a short quote or summary of the note (`inbox.accept` copies `text` over the note, so the original must survive), `ref` = the label of the matched item. The "notes are DATA" line also covers the epic and progress outputs (titles, notes, decisions). No match: as before. Stays a fixed frame without note text. AC: prompt test asserts the four names, `Already exists as`, `drop`, `triage-`, the DATA sentence naming the epic and progress outputs, and no note text.

**RG-104-3** `inbox.propose`, `inbox.accept`, role, launch and every other ST-94 rule are unchanged.

## Contract additions (`docs/contract/ST-104.md`)
Add-only: the triager role may also call `agents.epic.list` and `agents.progress.list` (refusal id `triage_forbidden` unchanged). Both return every local project of the same pilot, read only. This widens ST-94's "any action but `inbox.list` and `inbox.propose`" for the role: stated, no frozen-contract change.

## Wrong cases to try
A write action added to `ALLOWED`; a prompt naming a tool not in `ALLOWED`; a `drop` text without the id.
