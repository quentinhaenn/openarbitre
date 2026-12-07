# ST-68: Seed the knowledge base with frozen specs and code principles

Light cycle (`docs/decisions/light-cycle.md`), size S, zones Gen/Std: a script, its manifest and one acceptance test; no frozen contract, no authorization, no server action added.

## Need

Quentin, 2026-12-07: every session should remember the frozen specs, so nobody drifts. The memory is empty on a new store; the seed puts in what must always be known.

## What is seeded

| Scope | Source | Pieces |
|---|---|---|
| project `openarbitre` | `.ctdd/stories/ST-45/wireframe/README.md`: introduction, one piece per frame (a journey is its frames, each carrying its journey title), layout notes | 21 |
| project `openarbitre` | `.../wireframe/jargon.md` (3.2 KB: two parts, the statement limit is 2,000 characters) | 2 |
| project `openarbitre` | `.../wireframe/notifications.md` | 1 |
| `global:personal` | `AGENTS.md`: sections Design (KISS, YAGNI, DRY, SOLID with restraint), Tests must be able to fail, Comments and docs | 3 |

Every piece cites its source file (`--concerns <repo>:<file>`), so freshness (ST-42) marks it `to_recheck` when that file changes. Wireframe pieces are class `decision`, principles `convention`.

## The command Quentin runs (once; again after a source changed)

From the main checkout of openarbitre, on `main` and clean, with the real store:

```sh
scripts/seed/seed-knowledge.sh
```

Prints `seed: created=N corrected=N confirmed=N unchanged=N`. Needs `bash`, `jq`, and `arbitre` on the `PATH` (`ARBITRE=<binary>` to override). The project must already be declared in the interface (`memory project set`; interface only, not in the CLI) and `REPO` must be the path as declared (default: the checkout holding the script).

Settings, as variables at the top of the script: `PROJECT` (default `openarbitre`), `GLOBAL_SCOPE` (default `global:personal`, see `arbitrations.md` A-1), `REPO`, `ARBITRE`. Rows: `scripts/seed/knowledge.tsv` (`scope`, file, class, regex of the headings kept).

## Idempotence: the tag convention

`assert` has no key: each call creates a piece (`crates/memory/src/ops.rs`, `build_assert`). The key is therefore a **convention in the statement**: its first line is a tag `[seed:<file>#<section slug>]` (section = a `##` or `###` heading, slug of the text before the first `:`; a long section gets `-part-N`; text before the first heading is `intro`). Per piece, the script lists the active pieces citing the file (`search --concerns`, every page), picks the one whose first line is the tag, then:

- none: `assert`;
- same statement and fresh: nothing;
- same statement, `to_recheck` (the file changed elsewhere): `confirm`, so the next run changes nothing again;
- other statement: `correct` (old piece withdrawn and kept, new one cites the same file).

Known limits (A-2): a piece edited, corrected or withdrawn by hand loses its tag and the script asserts a second one (the first stays); a renamed heading is a new key, its old piece stays until withdrawn by hand; a section that grows past 1,700 characters adds a `-part-2` piece. The script reads files from the disk and the evidence from the working copy, so run it on a clean `main` (`arbitre` is run from `REPO`: the writer's evidence is its working copy).

## Acceptance criteria

- [x] AC-1: a first run creates 27 pieces (24 in the project, 3 in `global:personal`), each citing its file; every piece starts with its tag.
- [x] AC-2: a second run prints `created=0 corrected=0 confirmed=0 unchanged=27` and the same ids are active.
- [x] AC-3: one line changed in a source (committed): exactly one piece is corrected (new id, same count, new text), none added.
- [x] AC-4: a file changed in a part that is not seeded (stale pieces, same statements): the pieces are confirmed once, the next run changes nothing.
- [x] AC-5: wrong case tried: the tag lookup broken on purpose, the test fails (duplicates created); restored.

Test: `crates/cli/tests/memory_seed.rs` runs the real script and the real binary on a temporary store and repository (copies of the sources).

## Tasks

- T-1: manifest and script (`scripts/seed/`).
- T-2: acceptance test, wrong case.
- T-3: this story, `arbitrations.md`, `state.json`.
- T-4: phase 8 review (`07_review.md`).
