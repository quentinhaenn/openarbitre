# ST-37b: cross-story follow-up (ST-34, ST-36, ST-37)

A follow-up, not a feature. It closes three gaps named in the ST-37 PR body ("Open points") and in `07_review.md` (RG-ST37-4.2 partial).

1. `arbitre serve` calls `agents.exec.recover` once at start, so a run cut by a restart is closed (outcome `unknown`, cause `lost`) without waiting for the pilot's next request.
2. `d_exec_secs` (ST-37 `D_EXEC`) can be set by the pilot: new pilot-only action `agents.settings.exec-limit`, one field in the settings screen.
3. A contract test for `pending_source_read` (ST-34 writes, ST-37 reads): `closed` closes the gesture, any other value only clears the field.

Out: no go-screen hook (see `pr_body.md`); no change to the executor's rules.
