# ST-225: a summary says what it could not check

Light cycle. Contract: `docs/contract/ST-118.md`, amendment ST-225 (accepted by the pilot, 2026-12-22).

## Need

`diff check --base` tells when the base's rules file was refused and only the head's rules applied (#602). `diff summarize` knew it and did not store it, so the review page showed the rules as clean. `untested_rules` treated a law spec or tests it could not read as absent, and could name a rule wrongly.

## Acceptance criteria

- AC-1 The stored summary, `diff.summarize` and `diff.summary` carry `base_refused` (`true` or `false`), on the first answer and on every later read.
- AC-2 A summary stored before the key is returned without it, never as `false`.
- AC-3 The review page shows three states: rules applied, base refused, base evaluation unknown. The last two never read as clean; unknown offers to compute again.
- AC-4 A changed law spec, or tests, that cannot be read give no claim in `untested_rules`; `note` names them. The verdict does not change.

## Tasks

- T-9 `base_refused` in `Summary`, stored, served and shown (AC-1 to AC-3).
- T-10 unread law specs and tests in `untested_rules` (AC-4).
