# ST-134: agents, store keys scoped by project

Chantier 4, epic E4.2 (governance). Audit 4.1.5.

## Need
Two projects of the same pilot that both run a work item named `st-1` share one record: the second overwrites or reads the first's phases, verdicts and epic.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| keys `agents/chantier/<name>` unscoped | confirmed | `agents_chantier.rs:45` `CAT="chantier"`, `:363` `view.state(CAT, name)` with `name` only |
| `agents/phase_verdict/<story>.<phase>` unscoped | confirmed | `agents_phase_docs.rs:20,364` key `format!("{story}.{phase}")` |
| `agents/epic/<name>` unscoped | confirmed | `agents_epic.rs:18,556` |
| `agents/milestone/<m>` unscoped | confirmed | `agents_dates.rs:1` (key is the text itself) |
| `agents_story_docs.rs` does not canonise symlinks | false | the file does not exist; `agents_phase_docs.rs:151-158` reads through `stories_of` and `plain_dir`, which use `symlink_metadata` on `.ctdd`, `stories` and the story dir (`agents_progress.rs:312-330`), and `regular()` on each file |

## Rules
**RG-134-1 Scoped key.** Every key of the four categories is `<project>/<name>`. `project` and `name` are `[a-z0-9-]+`, 1 to 32 characters each; neither contains `/`.

**RG-134-2 The project of an action.** It is the project of the caller's repo (membership as `arbitre_project` reads it), else the explicit `project` input where the action already has one; no project is `project_unknown`, never a shared default.

**RG-134-3 Reads stay inside.** `list` and `show` return only the caller's project's records.

**RG-134-4 Legacy adoption.** A legacy unscoped record (no `/` in the key) is adopted by the single project that exists at read time: rewritten under that project's scope and the old key deleted, in one apply. With two or more projects it is left alone and listed as `legacy_unscoped` for the pilot (no guess).

**INV-134-1 No cross-read.** No query by project A returns a record written under project B, for all four categories.

## Acceptance criteria
- AC-1 Two projects hold a chantier, an epic, a verdict and a milestone of the same name, independently.
- AC-2 A pilot with one project loses nothing: legacy records are readable the same day.

## Out of scope
UI changes (chantier 6); the memory partitions (chantier 3).

## Dependencies
Chantier 1: none required (keys are module data). Tracing how a chantier action learns its project is T-1 (`grep of_project` shows only the orchestrator path uses it today).
