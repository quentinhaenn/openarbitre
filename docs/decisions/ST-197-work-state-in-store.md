# Decision: work state and cycle documents live in the store

- Date: 2026-12-22 · Decided by Quentin (ST-197, decisions D-1 to D-14; strict cutover on 2026-12-22) · Contract: `docs/contract/ST-197.md`. Rules: `.ctdd/stories/ST-197/01_story.md`.

## Context

A work item kept its tasks in `state.json` and its documents in `.ctdd/stories/<id>/`, in the session's own copy. The pilot saw them only through the newest copy found on disk, two copies could disagree, and the submit gate trusted a file the submitting agent could edit.

## Decision

1. **One place.** Tasks, plan summary, test lock and documents of a work item are records in the store, written by actions. No gate and no screen reads them from a file.
2. **Documents are immutable revisions** of three kinds: `sheet`, `da`, `review`. The state of a document comes from its phase and is never stored. A submission is bound to the commit and to the digest of the documents, so an approval covers both. The approved commit is the one handed over, read from the hand-over itself; a later commit of the same session is not approved.
3. **The test lock is recomputed** from the validated skeleton commit at each code submit. The stored lock is an index for display: changing it changes no gate.
4. **`zones.toml` and `mutants_equivalents.toml` stay files**, edited and reviewed in the repository.
5. **Hand-run stories keep their files** (`.ctdd/stories/<id>/`, `state.json`) until the MVP ends. They are shown from the repositories of the project registry.
6. **Strict cutover, no legacy path.** The count of 2026-12-22 (backup of 01:36) found 1 work item, 0 not ended. A compatibility branch would have protected nothing.

## Conditions of the cutover (pilot, 2026-12-22)

- PR 1 and PR 2 are deployed together.
- Just before: a new count on a fresh backup, a verified restore, and no write between the last check and the migration.
- Just before too: read `agents.story.verdicts` once with the old binary. The new one has no such action, and a verdict still waiting there would be lost.
- A work item in flight postpones the cutover. It is never closed to make the migration easier.
- After: the pilot accepts the cycle cards again (Settings > Agents) before any launch.

## Consequences

- One writing device: two devices writing the same story could give two revisions the same number.
- Backups are on the disk of the store: they protect against a bad write, not against the loss of the disk.
- A branch merged outside Anvil does not end its work item: the pilot ends it by hand.

## Restore drill

Script: `.ctdd/stories/ST-197/restore_drill.py`. It takes a dated backup and works on copies in a new private directory. It never opens the store, runs no git, keeps full copies of the store in that directory (delete it when done), and fails on a lost record, an altered field, an unreadable work item, or a store or backup that changed meanwhile.

```
python3 -I .ctdd/stories/ST-197/restore_drill.py \
  "$HOME/Library/Application Support/anvil/anvil.db.<YYYY-MM-DD>.bak" \
  <the anvil binary to deploy> <a new private directory>
```

**Result on the pilot's backup, 2026-12-22 11:20 (+0100): passed, not a go for the cutover** (the live store was written after this backup).

- Run on a private copy of `anvil.db.2026-12-22.bak` (01:36:34, 2,379,776 bytes, sha256 `48385efbd9d941584e422f58709ecfc1c0670aae2b7a02a24ba2bf8942799c37`), with the binary of #510 before `main` was merged in.
- `integrity_check`: ok on the backup, the opened copy, the restored store and a second backup made from it.
- 408 records, the same fields after opening, after the restore and in the second backup; 1 work item, 0 not ended, 0 unreadable. 4 s in all.
- The real store: file dates and sizes only, the same before and after. Stopping and starting `serve` was not rehearsed.
- Run from a copy, the script cannot compare the backup with the live store: compare the dates by hand, or run it on the backup in place.

Before that, tried on a made-up store: passes, and refuses a file that is not a backup, an existing directory, a damaged file, an altered field and an unreadable work item; warns when the live store, `-wal` included, is newer than the backup.

## Restore runbook

1. End the live agent sessions (`anvil agents session list`, then `anvil agents session stop --id <id>`). The status line of a live session opens the store and can create an empty one between two steps below. If a stop is refused with `copy_in_use`, revoke the approval that uses the working copy first. If the store does not open, close the agents outside Anvil, then go on.
2. Stop `anvil serve`: `launchctl bootout gui/$(id -u)/dev.anvil.serve`. Check that no `anvil` process is left.
3. In the store's folder, copy the chosen backup to a temporary name: `cp anvil.db.<YYYY-MM-DD>.bak anvil.db.restore`. Check that the file is there before step 4, which moves the old store aside in any case.
4. Move the old store aside, its `anvil.db.home` too, and rename, in one command. A stale `-wal` or `-shm` beside a replaced file corrupts it. Without `anvil.db.home` the store put back only reads, so no agent wakes before step 5.
   ```
   d=aside-$(date +%s); mkdir "$d" && { mv -n anvil.db anvil.db-wal anvil.db-shm anvil.db.home "$d"/ 2>/dev/null; mv -n anvil.db.restore anvil.db; }
   ```
   If `anvil.db.restore` is still there, something created a store in between: stop it and run the same command again. Each run makes its own folder.
5. Start `serve` again (`launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/dev.anvil.serve.plist`). The page says the store is a copy: take it over (one Touch ID). The take-over cancels every unused approval, those the backup brought back included. A session whose working copy is in this folder stays: Anvil may resume it from here on, without any approval. One whose working copy is elsewhere is released; the page shows how many before the touch. Then start `serve` once more (`launchctl kickstart -k gui/$(id -u)/dev.anvil.serve`): the runs a restart cut are closed only when it starts, and not on a copy.
6. Compare the work items with the drill's output, and keep the files moved aside until the pilot has checked the app.

Do not leave `anvil.db.home` in place (`.ctdd/stories/ST-243/step-0.md`): the store put back would act at once, wake the sessions the backup holds as live, and accept the approvals they had already used. A backup from before the first key cannot be taken over: put a later one back.
