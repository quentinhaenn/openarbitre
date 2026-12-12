# ST-183: Review triage sort

Light cycle (size M, zone Gen: `crates/web/ui/**` only; no frozen-contract, authorization, presence or executor file touched). Epic: `.ctdd/cadre/refonte-6b-epics.md`, row ST-183. Uses the row fields of ST-181 (`group`, `impact`, `decisions`, `difficulty`).

## Need

Review shows what to do first (D2): grouped by default, a menu to sort otherwise, and a score on each row.

## Acceptance criteria

- AC-1 Default "Triage": group 1 to 4, in group 2 failing checks first, then impact (high, medium, unknown, low), decisions (more first, none last), difficulty (XL first), last update (newest first), locator. Both environments are merged into one order. A row with no `group` is in group 4.
- AC-2 Headings, in Triage only, never for an empty group: "Waiting for your review", "Yours, open", "Yours, draft", "Everything else".
- AC-3 Other modes, one flat list: "Updated" newest update first; "Age" oldest update first; "Repository" `owner/repo` A to Z (case ignored), Triage order inside; "Size" most changed lines first, then newest update; "Impact" impact, decisions, difficulty, newest update, whatever the group.
- AC-4 A row reads "impact high · L"; `unknown` reads "impact unknown · M"; a row without the two fields shows no score.
- AC-5 The page never computes zone, impact or difficulty.

"Age" uses the last update: `prs.list` carries no creation date.

## Tasks

See `04_plan.md`.
