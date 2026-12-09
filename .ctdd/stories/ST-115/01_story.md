# ST-115: zones algebra

Full cycle (the zone gate itself), epic E2-B, size M. Independent of the codegraph stories: can run first or in parallel.

## Need

Audit 2.3: `Zones::union` concatenates base and head patterns, then `zone_of` defaults to `Full` only for paths no pattern covers. A path uncovered at base but covered `Gen` by a head `zones.toml` becomes `Gen`: the PR lowered its own zone.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| `union` lets a PR lower `Full` to `Gen` | confirmed | `crates/diff/src/zones.rs:35-40` (`union` = `concat` of patterns), `:82` `covered_zone(..).unwrap_or(Zone::Full)` applied after the concat; base `Std=["crates/**"]`, head adds `Gen=["docs/**"]`: `docs/a.md` is `Gen`, was `Full` at base. Used by `crates/diff/src/lib.rs:111` (`zones_at`) and documented as safe in `lib.rs:108` and `extract/risk.rs:8` |
| both sides declared and the same path covered | by design, already right | `covered_zone` takes `.min()` (strictest), so same-path conflicts are strict today |
| `scripts/full-paths.toml` native in diff | confirmed gap | only `crates/cli/src/wiring/agents_chantier.rs:652-660` reads it, and only for the cycle proposal; `diff.summary` zones ignore it (judge enforces it in `scripts/lib/judge.py`) |
| glob is O(P x S) | false | `zones.rs:112-130` `segments` and `segment` are backtracking: `(0..=s.len()).any` nests per `**` and per `*`; exponential on adversarial patterns |
| bracket sets unsupported | by design | `zones.rs:67` refuses `[`, kept |

## Acceptance criteria
- AC-1: effective zone of a path = strictest of `zone(base)` and `zone(head)`, each side computing its own default `Full`; when exactly one side declares zones, the other counts as all-`Full`; when neither declares, `summarize` is `[]` as today.
- AC-2: paths listed in the base's `scripts/full-paths.toml` are `Full` whatever `zones.toml` says; read on the base only.
- AC-3: `glob` runs in O(P x S) per pattern (segments) and linear per segment; the same answers as before on every existing case.
- AC-4: no other caller of `Zones::union` remains; the name `union` goes away (strictest is `Zones::strictest`).

## Tasks
T-1 algebra; T-2 full-paths native; T-3 glob.
