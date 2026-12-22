# ST-134: agents, store keys scoped by project

Chantier 4, epic E4.2 (governance). Audit 4.1.5. Lines as of main `e01bd27e`.

## Need
Two projects of the same pilot that both run a work item named `st-1` share one record: the second overwrites or reads the first's phases, verdicts and epic. Four categories of module `agents` are keyed by the bare name.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| `agents/chantier/<name>` unscoped | confirmed | `agents_chantier.rs:49` `CAT`, `:367` `view.state(CAT, name)`, `:414-420` `writes` |
| `agents/phase_verdict/<story>.<phase>` unscoped | confirmed | `agents_phase_docs.rs:20,257,364,380` |
| `agents/epic/<name>` unscoped | confirmed | `agents_epic.rs:18,556,588,598,622,693-700`; the repo guard `epic_repo_mismatch` (`:565-575`) refuses a same-named epic of another repo, it does not scope it |
| `agents/milestone/<text>` unscoped | confirmed | `agents_dates.rs:14,56,132-139`; the key is the text itself |
| other readers of the bare name | found | `agents_end.rs:484` (`ended_set`), `:566,637,672` (writes); `agents_progress.rs:404` (`store_copy` reads every copy dir of that name), `:434` (`store_rows`); `agents_wake.rs:273,298,305` (sessions of "the same chantier"); `agents_epic.rs:640` (story size read from the chantier record); the worktree path `<data>/worktrees/<chantier>/<session>` (`crates/agents/src/session.rs:314`) and `chantier_of_path` (`resource.rs:191`, used at `agents_end.rs:174`, `agents_chantier.rs:578`) |
| names are `[a-z0-9-]` | false | epic names are up to 40 characters (`agents_epic.rs:19,64`), a milestone is free text up to 80 with `/` and spaces (`:21`), a verdict key is `<story>.<phase>` with a `.`; no validation is added or relied on |
| `agents_story_docs.rs` does not canonise symlinks | false | the file does not exist; `agents_phase_docs.rs` reads through `stories_of` and `plain_dir` (`agents_progress.rs:312-330`) |
| the module can read the project list | false | `Context.store` is a `ModuleStore` of `agents` (`crates/core/src/module.rs:61-69,79-84`): it cannot read `arbitre/project` records, and `crates/agents` depends on `arbitre-core` only (`Cargo.toml`). `arbitre_memory::membership::owner` (`membership.rs:12`) needs `ops::projects(&raw store)` (`arbitre_project.rs:153`): see Open question 1 |

## Rules
**RG-134-1 Scoped key.** The key of a record of the four categories is `key::id("p-", project) + "/" + name`: `p-` and 16 lowercase hex, then `/` (a 19-character prefix; `key.rs:15-17` gives 18 for the id). `name` is stored as it is today, with no new validation. A key is legacy when it has no such prefix; the test is the prefix shape, never "contains `/`" (a milestone text may). Every record of the four categories also carries a field `project` (the name), so a list shows it without reversing the hash.

**RG-134-2 The project of a record is its own.** Never the caller's input: a chantier's is `membership::owner` of its `repo` field (`Stored.repo`, `agents_chantier.rs:346`); an epic's of its `repo` field (`agents_epic.rs:38`); a verdict's of its story's chantier record; a milestone's of the epics that cite it (`target_write`, `agents_dates.rs:122`). The writes are `pilot_only` from the interface (`agents.chantier.*`, `agents.epic.*`, `agents.roadmap.dates.set`), the repo is the pilot's input. No project for a repo (none or two) is refused `project_required`, never a shared default (not `project_unknown`: `arbitre_item.rs:438` uses it as an output field).

**RG-134-3 Reads.** The pilot reads every project: list outputs gain a `project` column (empty for a legacy record). A session reads only its own project's records (its project is the one its copy was cut for, `<data>/worktrees/p-<hash>/…`; for a copy that names no project, `membership::owner` of its session `repo`; amended 2026-12-22, before: always the owner of `repo`); a legacy record is visible to a session only while exactly one project exists. A bare name that two projects hold, given by the pilot with no `project` input, is refused `name_ambiguous` and the message lists the projects; the actions that take a work item, story, epic or milestone name get an optional `project` input for it. A name held by one project resolves without it.

**RG-134-4 Legacy adoption.** Once, on the first mutating call of one of the four categories (not at store open, not from a read-only action), when exactly one project exists: every legacy record is rewritten under that project's scope and the old key deleted, in one apply. With two or more projects, legacy records stay, are shown with `project: ""`, and a write to one is refused `legacy_unscoped`.

**INV-134-1 No cross-read.** No read by a session of project A returns a record written under project B, for the four categories, the worktree copies and the sibling-session lookups.

## Acceptance criteria
- AC-1 Two projects hold a chantier, an epic, a verdict and a milestone of the same name, independently; their work copies do not mix in `progress`.
- AC-2 A pilot with one project loses nothing: legacy records are readable at once and adopted on the first write.
- AC-3 An epic named with `/`, spaces, 40 characters; a milestone with `/` and spaces; a verdict `st-1.sheet`: all round-trip.

## Out of scope
UI changes (chantier 6); the memory partitions (chantier 3); a gesture to adopt legacy records when several projects exist.

## Open question for the pilot
1. Where the module learns the project list. Options: (a) the key scope is the repository path (canonical) instead of the project: no project read, but a project with two repos splits its records; (b) `call::execute` (`crates/cli/src/call.rs`) resolves the projects from the raw store and hands them to the module through a new field of `Context` (a core change, chantier 1's type); (c) a read-only projects port on `Agents`, filled from the raw store by `modules::all()`'s caller. T-1 is written for (b) and its seam is one trait, so (a) and (c) change only T-1.
