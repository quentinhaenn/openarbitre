# ST-94: inbox triage by an agent, and the draft links back to its item

Full cycle required (touches authorization and adds a role): the sheet stops here for the pilot's decision (2026-12-08).

## Need

1. A "Triage" button in the inbox launches an agent that proposes, per `new` item: story / backlog / drop, a refined text, and a grouping (same `ref` for duplicates). The pilot accepts or edits; the agent never applies a final status.
2. "Hand to an agent" (ST-67) should record the resulting story/PR in the item's `ref`, so it links and later reads as done (ST-91 limitation).

## Findings (code read)

- `agents.story.draft` (`wiring/agents_session.rs`, `launch_story`) is `pilot_only`, picks a fresh chantier `story-<hex>` and launches role `story-writer` via `launch_of`. It returns `session, chantier, copy, branch, tool_ref, sandbox, model, memory`. No PR exists yet at that point; no session outcome carries a PR number (the `pr` in `agents_progress.rs` is a plan-task field, not a session result).
- `inbox.add/list/edit/triage` are NOT `pilot_only`: any agent session reaching the MCP can call `inbox.triage {to: drop|done}` today. A prompt asking the agent not to is not a guarantee.

## Smallest clean design

A. Authorization (blocking, pilot decides): make `inbox.triage` `pilot_only`, so a final status is only ever a pilot gesture. This changes who may call an existing action (`crates/cli/tests/pilot_only/*.txt`, `docs/contract/`): a contract change, not add-only.
B. Proposals: new add-only action `inbox.propose {id, to?, text?, ref?}` (mutating, not `pilot_only`) storing `proposal_to / proposal_text / proposal_ref` fields on a `new` item; it never touches `status`, `text` or `ref`. `inbox.list` returns them. The inbox UI shows them on the row with "Accept" (applies `inbox.triage` + `inbox.edit` as the pilot), edit, dismiss.
C. Launch: new pilot-only action `agents.inbox.triage {repo}` = `launch_of` with a new role `inbox-triager` (prompt: read `inbox.list`, call `inbox.propose` only; items framed as data like ST-67). The "Triage" button calls it; the `declared_repo` gate in `serve/gate.rs` applies as for `STORY`. New role = a role declaration (`agents_role.rs`) and an entry in `pilot_only/base.txt`.
D. Link back (item 2): the PR number is unknown at launch. Options: (i) store the chantier `story-<hex>` in `ref` at launch (immediate, groups the item, but `isDone` only reads `ST-nn`, so it never closes by itself); (ii) the story-writer, once its story id/PR is known, calls `inbox.edit {id, ref}` (item id passed in the prompt; `inbox.edit` stays open to agents, it cannot set a status). Recommended: A on `triage` only, (ii) for the link, (i) as fallback.

## Why stopped

A (authorization change on an existing action), C (new role and launch action) and the choice in D are pilot decisions per the brief. No code written.

## Questions for the pilot

1. `inbox.triage` pilot-only, `inbox.edit` left open to agents (the story-writer sets `ref`)?
2. New role `inbox-triager` and action `agents.inbox.triage`: go?
3. Proposal as three fields (B) rather than one JSON field: three preferred (decode stays trivial).

## Pilot decisions (2026-12-08)

1. A: yes, `inbox.triage` is `pilot_only`; agents keep `inbox.edit` (never a status).
2. C: yes, new role `inbox-triager` and action `agents.inbox.triage`; it only proposes (B, three fields).
3. D replaced: when a note becomes a story, its text is copied into the story (story sheet, "Origin" section) and the inbox item is deleted, not linked: no back-reference kept, so the store does not grow for nothing.
4. New: proposals are approved in bulk (tick several, one "Accept ticked"), not one by one; per-item edit and dismiss stay.

## Pilot decisions after the devil's advocate (2026-12-08, second round)

5. Replaces decision 3's timing: at a story launch the note keeps today's `inbox.triage {to: story}` (status `story`); once the story sheet with `## Origin` exists, the pilot deletes handed notes in bulk (`inbox.delete {ids}`, pilot-only). No back-link.
6. `inbox.edit` becomes `pilot_only` too (notes only: nothing else changes access), in the same tightening as `inbox.triage`.
7. All other DA findings (B-1, B-4 to B-11) are accepted as written in the review; the implementing agent records them in 05_devil.md.
