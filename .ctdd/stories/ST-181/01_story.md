# ST-181: PR triage engine

Light cycle (size M, zone Std `crates/prs/src/triage.rs` + Gen; no frozen-contract, authorization, presence or executor file). Epic: `.ctdd/cadre/refonte-6b-epics.md`, row ST-181. Rules R-TRI-1 to 3.

## Need

`prs.list` rows carry a score (D2) so the Review screen sorts by what matters: `group`, `zone`, `impact`, `decisions`, `difficulty`, `crates_touched`; the rows come back in triage order.

## Acceptance criteria

- `group`: 1 review requested, open, not draft; 2 mine (role `authored`), open, not draft; 3 mine, open, draft; 4 the rest (merged and closed included).
- `zone` (`full|std|unknown|gen`): strictest over the paths, rank full > std > unknown > gen. A path is zoned by the base tree of the registered clone: `scripts/full-paths.toml` first, else the covering zones pattern, else unknown. No clone, base commit not in the clone, unreadable zones or no path: unknown (a malformed `full-paths.toml` keeps its strict meaning: full). Above 100 files the zone comes from the first 100 (`paths_truncated`, a lower bound).
- `impact`: full `high`, std `medium`, gen `low`, unknown `unknown`.
- `decisions`: count of the stored `diff.summary` of the head; absent when none. Never computed on a read.
- `difficulty`: the largest of three buckets, upper bounds inclusive:

| Bucket | lines (added + removed) | files | crates (`crates/<name>/`) |
|---|---|---|---|
| S | <= 50 | <= 3 | <= 1 |
| M | <= 250 | <= 10 | 2 |
| L | <= 1000 | <= 30 | <= 4 |
| XL | > 1000 | > 30 | > 4 |

- Order: group; in group 2 red CI first; zone rank; decisions (more first, unknown last); difficulty (harder first); `updated_at` newest first; locator.
- A list read runs local git reads only: no clone, no fetch.
