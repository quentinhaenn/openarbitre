# Decision: work state and cycle documents live in the store

- Date: 2026-12-22 · Decided by Quentin (ST-197, decisions D-1 to D-14; strict cutover on 2026-12-22) · Contract: `docs/contract/ST-197.md`. Rules: `.ctdd/stories/ST-197/01_story.md`.

## Context

A work item kept its tasks in `state.json` and its documents in `.ctdd/stories/<id>/`, in the session's own copy. The pilot saw them only through the newest copy found on disk, two copies could disagree, and the submit gate trusted a file the submitting agent could edit.

## Decision

1. **One place.** Tasks, plan summary, test lock and documents of a work item are records in the store, written by actions. No gate and no screen reads them from a file.
2. **Documents are immutable revisions** of three kinds: `sheet`, `da`, `review`. The state of a document comes from its phase and is never stored. A submission is bound to the commit and to the digest of the documents, so an approval covers both. The approved commit is the one handed over, stored on the `validated` entry of every phase; a later commit of the same session is not approved.
3. **The test lock is recomputed** from the validated skeleton commit at each code submit. The stored lock is an index for display: changing it changes no gate.
4. **`zones.toml` and `mutants_equivalents.toml` stay files**, edited and reviewed in the repository.
5. **Hand-run stories keep their files** (`.ctdd/stories/<id>/`, `state.json`) until the MVP ends. They are shown from the repositories of the project registry.
6. **Strict cutover, no legacy path.** The count of 2026-12-22 (backup of 01:36) found 1 work item, 0 not ended. A compatibility branch would have protected nothing.

## Conditions of the cutover (pilot, 2026-12-22)

- PR 1 and PR 2 are deployed together.
- Just before: a new count on a fresh backup, a verified restore, and no write between the last check and the migration.
- A work item in flight postpones the cutover. It is never closed to make the migration easier.
- After: the pilot accepts the cycle cards again (Settings > Agents) before any launch.

## Consequences

- One writing device: two devices writing the same story could give two revisions the same number.
- Backups are on the disk of the store: they protect against a bad write, not against the loss of the disk.
- A branch merged outside Anvil does not end its work item: the pilot ends it by hand.

## Restore drill

Script: `.ctdd/stories/ST-197/restore_drill.py`. It takes a dated backup and works on copies in a new private directory. It never opens the store, runs no git, and fails on a lost record, an altered field, an unreadable work item, or a store or backup that changed meanwhile.

```
python3 -I .ctdd/stories/ST-197/restore_drill.py \
  "$HOME/Library/Application Support/anvil/anvil.db.<YYYY-MM-DD>.bak" \
  <the anvil binary to deploy> <a new private directory>
```

**Result on the pilot's backup: not run yet** (pilot stop). Tried on a made-up store only: passes, and refuses a file that is not a backup, an existing directory, a damaged file, an altered field and an unreadable work item; warns when the live store, `-wal` included, is newer than the backup.

## Restore runbook

1. Stop `anvil serve`: `launchctl bootout gui/$(id -u)/dev.anvil.serve`. Check that no `anvil` process is left.
2. Move `anvil.db`, `anvil.db-wal` and `anvil.db-shm` aside, together. A stale `-wal` or `-shm` beside a replaced file corrupts it.
3. Copy the chosen `.bak` to `anvil.db`.
4. Start it again (`launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/dev.anvil.serve.plist`) and compare the work items with the drill's output.
5. Keep the files moved aside until the pilot has checked the app.
