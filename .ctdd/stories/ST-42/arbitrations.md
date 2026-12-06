# Arbitrations for Quentin: ST-42 (phases 1 to 5 done, phase 6 waits)

The plan holds the recommended option of each entry; a different answer is cheap to apply before phase 6.

## A-1 : Who counts as a trusted author?
- **Question**: promotion (`N` distinct authors) and `confirmed` (two distinct authors) need a notion of "distinct author" (K-11). ST-41 marks every session unverified (D-3); ST-38a is merged, so a session OpenArbitre launched can now be proven by its token.
- **Options**: (a) only the pilot and proven launched sessions count, for promotion and for `confirmed`; unlaunched sessions write, read and withdraw but never count; (b) promotion counts proven authors only, `confirmed` also counts an unproven author as `(tool, declared id)`.
- **Recommendation**: (a). One rule, no way for a session to inflate counts by inventing ids. Cost: until sessions are launched through OpenArbitre, nothing is promoted or confirmed (the frame already says so for `N_promo`).

## A-2 : Value of `N`, the promotion threshold
- **Question**: AMB-42 left "3 proposed, to fix in the story".
- **Options**: (a) a pilot setting `arbitre.memory_n_promo`, default 3, minimum 2; (b) a constant 3; (c) a constant 2 or 5.
- **Recommendation**: (a). One line of code, no release to change it; Q-M2 accepts the early flood, so the pilot may want to raise it.

## A-3 : How does the pilot answer a memory question?
- **Question**: core `item.choose` only records the option and closes the item; accepting a name, keeping a statement or declaring a pair compatible needs an effect (vocabulary, withdrawal, record).
- **Options**: (a) a dedicated `pilot_only` `memory answer` that does effect and choice in one batch; `item.choose`, `item.done` and `item.reopen` refuse a memory question (`use_memory_answer`); (b) amend the core so the choice triggers the effect (an ST-A1-style amendment that stops the other lanes); (c) let `item.choose` close and derive the effect at the next write.
- **Recommendation**: (a). Core untouched. ST-45 and the interface stories call `memory answer` for these items. Cost: the interface needs to know that a question is answered through it.

## A-4 : Group contradiction questions under a parent?
- **Question**: the frame row 12 and RG-35.12 group the contradictions born from one vocabulary version under a parent (7 pairs, one parent, 7 children); Q-M2 says "no grouping, an early flood is accepted".
- **Options**: (a) one question per pair, no parent, row 12 amended to "7 questions"; (b) keep the parent for contradictions born from one vocabulary change (a parent item, its lifecycle, children closed with it).
- **Recommendation**: (a). Q-M2 read literally; (b) adds an item type with its own lifecycle for a case the pilot has already said he accepts. Frame row 12 and PROP-60 wording amended in T-9.

## A-5 : How does a launched session "receive" the memory and the vocabulary?
- **Question**: RG-26.7 says the session gets memory access and the vocabulary without setup.
- **Options**: (a) tools only: the tool-server config of ST-38a already exposes every action; memory actions are bound to the session's project and default to it; `vocabulary` is readable; the launch result says which project (or `none`); a launcher without the new `Capability::Memory` is shown "watched"; (b) also write the project name and the vocabulary into the launch prompt.
- **Recommendation**: (a). A prompt preamble goes stale at the next vocabulary change and costs tokens in every session; the session reads `vocabulary` when it needs it.

## A-6 : Repository entries of a project and freshness
- **Question**: reading the default branch needs a directory; `project set` (ST-41) accepts any name without `:`.
- **Options**: (a) keep accepting names; an entry that is not an existing directory makes freshness answer `to_recheck (repo_unreadable)`; `project list` shows `readable`; document that entries are clone paths; (b) make `project set` refuse an entry that is not a git directory (changes ST-41 behaviour and tests); (c) a separate name-to-path table (new format).
- **Recommendation**: (a). Non-breaking, honest in results, no new format; (b) can follow once real use shows names are never wanted.

## A-7 : Story size
- **Question**: the plan sums to 630 min (human scale) against 419 in the frame (+50%): the reconcile hook in every write, verified identity, session binding and `Capability::Memory` were not counted.
- **Options**: (a) keep one story, three PRs (rules, then records and surfaces, then launch binding and measure); (b) split into ST-42a (vocabulary, contradictions, questions: T-1, T-2, T-4 part, T-6 part) and ST-42b (freshness, confirm, correct, launch binding: T-3, T-5, T-7).
- **Recommendation**: (a). The measured bottleneck is arbitration, not typing (estimates divided by 3 or more); the three PRs are the review guard, and both halves share T-4 and the identity change.

## A-8 : How does the pilot see an alert on his own knowledge?
- **Question**: Q-M4 asks an alert when a session withdraws or corrects what the pilot attested; ST-41 chose "in the reading, no new channel".
- **Options**: (a) derived from the withdrawal trace, shown in `read` and in each `search` row, filterable (`states` contains `alerted`); (b) also a stack item per alert.
- **Recommendation**: (a). A stack item per alert would flood the stack the product protects; the pilot (or the interface) filters on `alerted` when he looks. Nothing is stored.

## Minor points (grouped, defaults taken)
- Frame deviation: no separate `tbox-entry` record; entries and refused names fold from `tbox-version` (one source of truth). The frame's `compatible` and the new `memory-question` stay as records.
- Names compare in normal form (trim, lowercase, collapsed spaces), at most 64 characters, no control character; ill-formed names are accepted by `assert` and stay `untyped`, never candidates, never in a title.
- One question per name; sort `relation` if an active edge uses the name, otherwise `class`.
- `confirm` from outside any working copy is refused for knowledge about files (`memory_no_copy`); knowledge without a path can be confirmed from anywhere.
- `question show` is `pilot_only` and takes the environment explicitly (no global "current environment" exists in the code); `memory reconcile` is open to any caller and idempotent.
- A failed question write never refuses an assertion: the write goes through with `reconcile: pending`.
- A contradiction that reappears after an answer reopens; under Q-M2 no flood guard.
- `Place::Default` reads `origin/HEAD`, else the checked-out head of the clone (ceiling); folder fingerprints in a copy include untracked files (ceiling).
- Mutation testing stays suspended; the memory crate catch-up includes the new files.

## Quentin's answers (2026-12-06)

- **A-1, A-2, A-3, A-4, A-6, A-7**: recommendations accepted. Minor points: defaults accepted.
- **A-5, amended**: tools only, **plus one line in the launch message saying the memory tools exist** (no memory content in it).
- **A-8, amended**: alerts stay derived (read, search rows, `alerted` filter), **and the stack carries one small grouped item: "knowledge to arbitrate (N)"**, which counts the open memory questions (contradictions, recurring names) and the alerts on the pilot's knowledge, and opens their list. The questions stay one per pair (A-4) but take no stack slot of their own. Derived and reconciled on each write, never one item per alert. To be carried into specs, archi and plan before phase 6.

## Added in PR 3 (2026-12-06)

- **A-8, "seen" action (Quentin, 2026-12-06)**: alerts on the pilot's knowledge could only clear by restoring or withdrawing the knowledge. Decided: a `pilot_only` action `memory seen <id>` marks an alert as seen; the knowledge is untouched, the alert leaves N, a new alert on the same knowledge counts again. Written into specs RG-ST42-3.6 (rows 62 to 65), archi decision 13, plan T-10. Answers the question of the PR 2 body.
- **A-9, launch result and project (decided by default, reversible)**: specs RG-ST42-4.2 says the launch result names the project or `none`. The `agents` module reads only its own namespace (`ModuleStore`), the core is frozen, so it cannot read the memory's projects. **Default taken**: the result `memory` is `tools` (launcher has `Capability::Memory`) or `none: launcher without memory capability`; the project is resolved from the session's repository at each memory call (live bind, already D-5), `memory_no_project` when there is none. **Recommendation**: keep it. Alternative if Quentin wants the project name at launch: a core amendment letting a module read a named foreign category, or resolving in the surface after the action; both touch the frozen contract.
