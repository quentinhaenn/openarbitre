# ST-104: the inbox triager checks what already exists

## Need (pilot, 2026-12-08)
The triager (ST-94) proposes things that already exist: it never looks at stories, epics or tasks, planned or done. It must check them and say so in its proposal ("already exists as <id>", "already done", with the existing item named and a proposal to drop or merge the note).

## Acceptance criteria
- AC-1 The triager may also call `agents.epic.list` and `agents.progress.list`, both read only; every other action stays refused `triage_forbidden`. Both return every local project of the same pilot (read only; the inbox is global).
- AC-2 Its prompt makes it read both before the first `inbox.propose`, and tells it to propose `to: drop` with a `text` that names the existing id and whether it is planned or done, and a `ref` shared with the note it duplicates; the text keeps a short quote of the note, since `inbox.accept` copies it over the note.
- AC-3 No new write path: the triager can still write nothing but proposals. `inbox.propose` is unchanged (no new field, no new outcome).

## Tasks
- T-1 Authorization: widen `ALLOWED` to four actions; tests.
- T-2 Prompt: the check-first rule and the wording of a duplicate; tests.
- T-3 Contract file and glossary.

## Out of scope
`plan.list` (plan stack: no done items, nothing the two lists lack); fuzzy matching of notes against titles beyond what the agent judges; a new proposal field or a `duplicate` outcome; showing a link in the inbox screen.
