# ST-115: zones algebra

Full cycle (the zone gate itself), epic E2-B, size M. Independent of the codegraph stories and **lands FIRST among the chantier 2 PRs**: every later PR is judged by the gate it hardens. Devil's advocate findings: `05_devil.md`.

## Need

Audit 2.3: `Zones::union` concatenates base and head patterns, then `zone_of` defaults to `Full` only for paths no pattern covers. A path uncovered at base but covered `Gen` by a head `zones.toml` becomes `Gen`: the PR lowered its own zone.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| `union` lets a PR lower `Full` to `Gen` | confirmed | `crates/diff/src/zones.rs:35-40` (`union` = `concat` of patterns), `:82` `covered_zone(..).unwrap_or(Zone::Full)` applied after the concat; base `Std=["crates/**"]`, head adds `Gen=["docs/**"]`: `docs/a.md` is `Gen`, was `Full` at base. Used by `crates/diff/src/lib.rs:111` (`zones_at`) and documented as safe in `lib.rs:108` and `extract/risk.rs:8` |
| both sides declared and the same path covered | by design, already right | `covered_zone` takes `.min()` (strictest), so same-path conflicts are strict today |
| `scripts/full-paths.toml` native in diff | confirmed gap | only `crates/cli/src/wiring/agents_chantier.rs:652-660` reads it, and only for the cycle proposal; `diff.summary` zones ignore it (judge enforces it in `scripts/lib/judge.py`) |
| glob is O(P x S) | false | `zones.rs:112-130` `segments` and `segment` are backtracking: `(0..=s.len()).any` nests per `**` and per `*`; exponential on adversarial patterns |
| `diff.summary` can be asked for a base the caller picks | confirmed (blocking, `05_devil.md` B3) | strictest of base and head alone is defeated by choosing a lenient `base`; the tip of `default_base` is a third, caller-independent side |
| a PR can lower a zone for *later* PRs | confirmed (blocking, B1) | a new story `zones.toml` with `Gen=["crates/agents/**"]` merges as a lowering; the next PR then sees it at base. Needs a `zones_lowered` key in the summary |
| the gate files are "Full by omission" | false (B2) | today `crates/diff/src/rust/**` is Std; `zones.rs`, `checkout.rs`, `lib.rs`, `summary.rs`, `bounds.rs` are only Full if no zone covers them, which a PR can change. They go into `scripts/full-paths.toml` (native from T-2) |
| bracket sets unsupported | by design | `zones.rs:67` refuses `[`, kept |

## Acceptance criteria
- AC-1: effective zone of a path = strictest of `zone(base)` and `zone(head)`, each side computing its own default `Full`; when exactly one side declares zones, the other counts as all-`Full`; when neither declares, `summarize` is `[]` as today.
- AC-2: paths listed in the base's `scripts/full-paths.toml` are `Full` whatever `zones.toml` says; read on the base only.
- AC-3: `glob` runs in O(P x S) per pattern (segments) and linear per segment; the same answers as before on every existing case.
- AC-5 (B3): the zones used are the strictest of three: base, head and the tip of `default_base` (`origin/main` as configured, never a caller input). Each side computes its own default `Full`.
- AC-6 (B1): `summarize` returns `zones_lowered: [path]` (sorted, add-only key): for each file of the head tree, the zone under head-only declarations compared with the zone under base-only declarations; a path whose zone went down is listed. Empty when nothing is lowered.
- AC-7 (B2): `crates/diff/src/{zones,checkout,lib,summary,bounds}.rs` and `scripts/full-paths.toml` itself are added to `scripts/full-paths.toml` (native in T-2), so they are `Full` whatever any `zones.toml` says.
- AC-3 detail: glob is a DP over segments, O(|p|·|s|), plus the trailing-slash form: pattern `"scripts/ci.d/"` matches the files of that directory.
- AC-4: no other caller of `Zones::union` remains; the name `union` goes away (strictest is `Zones::strictest`).

## Tasks
T-1 algebra (strictest of three, `zones_lowered`); T-2 full-paths native and gate files; T-3 linear glob. Note for chantier 5 in `refonte-2-epics.md` (Deferred): `prs.merge` must recompute the summary, never trust the stored one.
