# Functional specifications: ST-42, Shared memory (vocabulary, contradictions, freshness)

## Traceability
- Source: `01_story.md` (this folder); frame `.ctdd/cadre/02_specs.md` SPEC-US-35 (RG-35.8 to 35.15; INV-174 to 176; PROP-59 to 62; matrix rows 6 to 17, 21, 23 to 33) and RG-26.7 (INV-178; US-26 rows 12, 13); `05b_da_specs_v4.md` (Q-M1, Q-M3, Q-M4, K-2, K-10, K-11, K-14); `.ctdd/stories/ST-41/` (`02_specs.md`, `arbitrations.md`).
- Code read at `71ed474`: `crates/memory/src/{vocab,record,ops,key}.rs`, `crates/core/src/item.rs` (`ItemOp`, `may_set_status`, `apply_items`), `crates/sources/src/git.rs` (real `fingerprints`), `crates/agents/src/{launcher,session}.rs`, `crates/cli/src/wiring/{arbitre_memory,arbitre_pilot,agents_session}.rs`.
- Date: 2026-12-06. Status: DRAFT v2 (folds DA iteration 1: F-1 to F-5, F-7 to F-9, F-11; see `05_da_review.md`). Written in English. Phase 2 applied by hand: the `specificateur` skill returned instructions only; its format and classification rule were followed.

## Glossary

| Term | Definition |
|---|---|
| vocabulary | The TBox: one for the installation, no project or environment key. Definitions only (name, sort, domain, codomain, constraints); never a statement, a key or an example (INV-174). Version 1 is built in (ST-41 `vocab.rs`); stored versions start at 2. |
| entry | `{name, sort in {class, relation}, domain, codomain, single_valued, disjoint_with[]}`. Domain and codomain are class names (relations only). `single_valued` is `une_seule_valeur`; `disjoint_with` is `disjointes` (classes only). |
| frozen entry | An entry of version 1 (starting classes and relations): neither changed nor removed. |
| refused name | A name the pilot refused, or an entry the pilot removed: never proposed again; listed by `vocabulary`. Adding the entry explicitly un-refuses it. |
| trusted author | An attestation author that is the pilot (`user`) or a session OpenArbitre launched and proved by its token (`verified`, ST-38a). A session OpenArbitre did not launch is not trusted. |
| counting authors of name `n` in scope `P` | Distinct trusted authors of the active attestations of active knowledge or edges of `P` that use `n` (as a kind, or as an edge name). |
| question | An item of type `pending_decision` created by the foundation for the pilot, plus an `arbitre/memory-question` record `{kind, key, state, ...}`. Two kinds: `promotion` (key = name) and `contradiction` (key = motif and unordered pair). At most one open question per key. |
| contradiction | An unordered pair, with a motif (RG-ST42-2.1), over active knowledge or edges of one scope, not declared compatible. |
| compatible pair | A pair the pilot declared "both hold" for one motif. Never raised again for that motif. |
| lifted | A question closed because its contradiction (or promotion need) disappeared without the pilot answering it: "lifted by <who>" or "moot". |
| reader | Who looks at freshness: a launched session (sees its own working copy of its repository), anyone else (sees the default branch of each local clone). |
| place | `Place::Copy(dir)` for a launched session's copy, `Place::Default` otherwise (ST-33 `Repo::fingerprints`). |
| paths of k | Paths of the active `concerns` edges of `k` toward keyed individuals of kind `file/component` with a non-empty path. |
| bound session | A launched, verified session; its memory actions are bound to the project of its repository (RG-ST42-4.1). |

Names follow the code: the frame's `a_classe` is `kind_of`, `constat` is `finding`, etc. (ST-41 D-1). The new stored names are English.

## SPEC-US-1: The vocabulary grows from what sessions write

#### RG-ST42-1.1 : Versions of the vocabulary `@Invariant`
- **Ref:** US-1/AC-1.3, 1.5; RG-35.8; INV-174, 175
- **Formal:** `current = fold(version 1, stored versions in order)`; a stored version is `{n, at, by, change}` with `change in {add(entry), modify(entry), remove(name)}`; `n` strictly increases; past versions readable (`vocabulary(version = n)`); no change rewrites any knowledge. `remove(name)` adds `name` to the refused names; `add(entry)` removes it from them. `untyped(k)` (ST-41) is evaluated against `current`, never stored.
- **Pre (add, modify):** the caller is the pilot (action `pilot_only`); for a relation, domain and codomain are classes of `current`; `disjoint_with` names classes of `current`.
- **Errors:** modify or remove of a frozen entry -> `memory_entry_frozen`, vocabulary unchanged; add of a name already in `current` -> `memory_entry_exists`; modify or remove of an unknown name -> `memory_entry_unknown`; unknown domain, codomain or disjoint class -> `memory_vocab_unknown_end`; call from CLI or tool server -> `pilot_only` (core).

#### RG-ST42-1.5 : Names `@Invariant`
- **Ref:** US-1/AC-1.1; RG-35.9, 35.10; DA F-3
- **Formal:** the **normal form** of a name is its trim, lowercased, inner whitespace collapsed to one space. A name is *well formed* when its normal form has 1 to 64 characters, no control character, and no line break. Vocabulary membership, `untyped`, candidates and questions compare normal forms (so "Debt" and "debt " are one name). Vocabulary entries must be well formed and are stored in normal form (`memory_invalid` otherwise). A name that is not well formed is accepted by `assert`, `classify` and links as before (ST-41: never refused for typing), stays `untyped`, and is never a candidate. Question titles are built only from well-formed names (D-6).
- **Name sources (DA F-7):** a class name is read from the `kinds` of a knowledge and from the target of a `kind_of` edge; a relation name from an edge name.

#### RG-ST42-1.2 : Candidate and promotion question `@Property`
- **Ref:** US-1/AC-1.1 to 1.4; RG-35.10; INV-174; PROP-59; Q-M1, K-14
- **External state:** attestations, knowledge and edges of every scope, current vocabulary, refused names, open and closed questions, setting `arbitre.memory_n_promo` (integer >= 2, default 3, D-2).
- **Simulator:** simulated launched sessions (verified authors) asserting with names outside the vocabulary; simulated pilot answering.
- **Formal:** `candidate(n) <=> n not in current /\ n not in refused /\ exists scope P : |counting_authors(n, P)| >= N`. `candidate(n)` and no open question for key `n` -> one question "add `n` to the vocabulary?" with options `accept`, `refuse` (the question item carries these two options). Sort of the proposal: `relation` if any active edge uses `n`, otherwise `class` (D-3). The record stores only the proposed definition `(name, sort, domain, codomain, single_valued)`: domain and codomain = the most frequent classes of the observed ends (ties by name); `single_valued` only when no subject ever had two distinct values (RG-ST42-2.1 value rule). **Examples** are not stored: `question show(id, environment)` computes at most 3 statements per scope of that environment that use `n`, none when no scope of that environment uses it (Q-M1).
- **Moot and no flapping (K-14):** when no scope reaches `N` any more (knowledge withdrawn, edges retired) before the answer, the question closes `moot`, traced, recording the set of counting authors at that moment; it reopens (a new question for the same key) only when the counting authors include one not in that set.
- **Errors:** `accept` with a domain or codomain not in `current` -> `memory_vocab_unknown_end`, question stays open; answer to a closed question -> `memory_question_closed`; unknown option -> `memory_option_invalid`; unknown question -> `memory_question_unknown`.

#### RG-ST42-1.3 : Answering a promotion `@Property`
- **Ref:** US-1/AC-1.3; RG-35.10, 35.14 (answers)
- **Formal:** `answer(question, accept, adjustments?)` (action `pilot_only`) writes in one batch: the new vocabulary version (`add` of the entry, domain, codomain, constraints as adjusted), the question closed `answered`, the item `Choose`d and done. `refuse` writes the refused name, the closure and the item choice. Contradiction questions raised or lifted by the new version are reconciled in the same batch (RG-ST42-2.2).
- **Errors:** as RG-ST42-1.2.

#### Case matrix: US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Third distinct trusted author | Nominal | three launched sessions write kind `debt` | N = 3, `debt` unknown | one question `promotion:debt`, with a proposal | 1.2 (frame 6) |
| 2 | Two authors only | Edge | two launched sessions | N = 3 | no question | 1.2 |
| 3 | Unlaunched sessions | Edge | five sessions via bare MCP | | no question (not trusted) | 1.2 |
| 4 | Accept | Nominal | `answer accept` | question open | vocabulary version n+1; the three findings are no longer `untyped`; nothing rewritten | 1.3 (frame 7) |
| 5 | Refuse then more use | Edge | `answer refuse`; tenth use | | never proposed again; `debt` listed as refused | 1.3 (frame 8) |
| 6 | Two scopes reach N | Edge | `debt` reaches N in P1 then P2 | question open | still one question | 1.2 (frame 29) |
| 7 | Examples by environment | Nominal | `question show(env = personal)` | `debt` employed only in an employer project | definition only, no example | 1.2 (frame 28) |
| 8 | Moot | Edge | authors withdraw their knowledge | question open | closed `moot`, traced | 1.2 |
| 9 | Moot does not flap | Edge | withdrawn knowledge restored by the same authors | question moot | no new question; a new distinct author then reopens one | 1.2 (K-14) |
| 10 | Accept with unknown end | Error | domain `widget` | `widget` not a class | `memory_vocab_unknown_end`, still open | 1.3 |
| 11 | Answer twice | Error | | closed | `memory_question_closed` | 1.3 |

## SPEC-US-1b: Editing the vocabulary

#### RG-ST42-1.4 : The pilot edits an added entry `@Invariant`
- **Ref:** US-1/AC-1.5; RG-35.8; Q-M3; INV-174
- **Formal:** pilot-only actions `vocabulary set(entry)` (add or modify) and `vocabulary remove(name)`. Frozen entries refused (RG-ST42-1.1). A change that removes a contradiction closes its question `lifted by the pilot` in the same batch (RG-ST42-2.2).

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 12 | Remove a promoted entry | Nominal | remove `depends_on` | 7 open contradiction questions (single-valued) | version n+1; edges become `untyped`; 7 questions `lifted by the pilot`; `depends_on` refused | 1.4 (frame 30) |
| 13 | Remove a frozen entry | Error | remove `concerns` | | `memory_entry_frozen` | 1.4 (frame 31) |
| 14 | Starting vocabulary has no exclusive pair | Nominal | `classify(src/migrations, trap)` | version 1 | no question | 2.1 (frame 24) |
| 15 | Read an old version | Nominal | `vocabulary(version=1)` after a change | | version 1 entries, unchanged | 1.1 |
| 16 | Session edits | Error | CLI or tool call | | `pilot_only`; absent from help and tools | 1.4 |

## SPEC-US-2: Contradictions are questions

#### RG-ST42-2.1 : `contradictions` is a pure function `@Invariant`
- **Ref:** US-2/AC-2.1, 2.2; RG-35.11; INV-176; PROP-60
- **Formal:** over the active knowledge and active edges of one scope, with `current` and the compatible pairs, `contradictions` is the set of unordered pairs with a motif: (a) `contradicts(x, y)` between two active knowledge; (b) a relation `r` in `current` with `single_valued`, edges `r(s, v1)`, `r(s, v2)` active, `value(v1) != value(v2)` (the pair is the two edges), with `value(v)` = the key for a keyed individual, otherwise the statement lowercased with spaces collapsed; equal values are an agreement and never a contradiction; (c) a class `C1` with `C2 in disjoint_with(C1)` in `current`, edges `kind_of(i, C1)`, `kind_of(i, C2)` active on one keyed individual (the pair is the two `kind_of` edges; the class of the individual's key does not enter). Minus pairs declared compatible for that motif. Same inputs give the same set whatever the order of arrival or of the input list. No inference beyond the three motifs.
- **Errors:** none (pure); an edge whose endpoint is missing is skipped, never an error.

#### RG-ST42-2.2 : Reconciliation of questions in the write `@Property`
- **Ref:** US-2/AC-2.2 to 2.5; RG-35.12; PROP-60; DA reservation (same transaction, incremental)
- **External state:** open and closed questions, the store.
- **Simulator:** concurrent simulated sessions asserting, withdrawing, correcting; a vocabulary change; simulated pilot.
- **Formal:** every write of the memory (`assert`, `classify`, `withdraw`, `restore`, `withdraw_edge`, `correct`, `confirm`, vocabulary change, answer) computes, from the subjects it touches, the contradictions of their neighbourhood before and after, and in the **same batch** (one `apply_items`, ST-41 meaning of "transaction"): creates one question per new contradiction (record key = hash of motif and sorted pair; item id = derived from the key and a generation), closes a question whose contradiction disappeared as `lifted` with `by` = the author of the write (the pilot for a vocabulary change), reopens (new generation) a contradiction whose question is closed when the contradiction appears again. `contradicted(k) <=> k is in a pair of an open question` (derived; never stored). A vocabulary change that adds a constraint reconciles every pair of the scopes concerned.
- **Concurrency:** two processes that reconcile on stale reads can both create the same question item id; the core refuses the second (`id taken`). The writer rereads and retries once; a contradiction left without question by two simultaneous writes is repaired by `memory reconcile` (D-4) and by the next write touching either subject. The derived `contradicted` state does not depend on the question existing.
- **Errors:** reconciliation never refuses a write (INV-ST41-1: an assertion is never lost for a reason that is not its own): if the batch with its question ops still fails after the retry, the write is applied **without** the question ops and the result carries `reconcile: pending`; `memory reconcile` and the next write touching a subject repair it (D-4).
- **Liveness (DA F-1):** a question is open only if its record is `open` **and** its item is active. A record `open` whose item is done, deleted or missing counts as no question: reconcile writes a new generation and a new item. The item id is explicit and derivable: `mq-<record id>-<generation>`; the interface passes this item id to `answer` and `question show`, which resolve the record from it (parse, then confirm by reading the record). Only `Actor::Foundation` and `Actor::Pilot` (through `answer`) close a question item.

#### RG-ST42-2.3 : The pilot answers a contradiction `@Property`
- **Ref:** US-2/AC-2.3, 2.6; RG-35.12; RG-35.14 (user-knowledge alert is not raised by the pilot)
- **Formal:** `answer(question, option)` (action `pilot_only`), options `keep_first`, `keep_second`, `both`, in one batch: `keep_*` withdraws the other knowledge (motif a) or retires the other edge (motifs b and c), author = the pilot (no alert); `both` records the compatible pair for that motif; then the question is closed `answered`, the item `Choose`d. Contradictions that the withdrawal creates or lifts are reconciled in the same batch.
- **Errors:** question lifted or answered -> `memory_question_closed`, nothing withdrawn; unknown option -> `memory_option_invalid`.

#### RG-ST42-2.4 : Lifted by a session `@Property`
- **Ref:** US-2/AC-2.4, 2.5; RG-35.12
- **Formal:** a contradiction that disappears without the pilot (a side withdrawn, corrected, or its edge retired by a session) closes its question `lifted by <author text>` and the reading of the question and of both knowledge shows that, with the alert; the question is never shown `answered`. The question item is set done by the foundation (creator = foundation, `may_set_status`).

#### RG-ST42-2.5 : Question answers go through the memory `@Invariant`
- **Ref:** US-2, US-1; RG-35.7 (answering is "choose an option"); CONFLIT-ST42-3
- **Formal:** a `pending_decision` whose id starts `mq-` and whose record exists is a memory question; it cannot be closed, chosen **or reopened** through `arbitre.item.choose`, `arbitre.item.done` or `arbitre.item.reopen`: they are refused `use_memory_answer`, because the effect (vocabulary, withdrawal, compatible pair) would be lost, or a closed question would show again with no open record. `arbitre.memory.answer` is the only way (A-3). Any other pilot-side change of such an item is repaired by the liveness rule (RG-ST42-2.2).

#### RG-ST42-2.6 : One grouped stack item "knowledge to arbitrate (N)" `@Invariant`
- **Ref:** US-2, US-3; A-8 amended; Q-M4
- **Formal:** `N = open questions (promotion and contradiction, all scopes) + alerts on the pilot's knowledge not marked seen (RG-ST42-3.4, 3.6)`. While `N > 0` exactly one active `pending_decision` item exists for the pilot, created by `Actor::Foundation`, id `mg-<generation>`, title `Knowledge to arbitrate (<N>)` (a number only, no name, no statement), with a record `arbitre/memory-question/group` `{kind: group, generation, item}`. Reconcile (every write that reconciles questions, same batch) creates it when `N` goes above 0, rewrites its title (`ItemOp::Update`) when `N` changes, and sets it done when `N` returns to 0; a later `N > 0` opens the next generation (same liveness rule as questions). Questions stay one per pair (A-4) and take **no stack slot of their own**: they are records only (no item), listed by `memory question list` and answered through `memory answer <question id>`; this supersedes the item-per-question wording of RG-ST42-2.2 (liveness: a question is open iff its record is `open`; reopening a closed one writes `generation + 1`), RG-ST42-2.5 (the guard covers the group item `mg-` only) and the `mq-<record>-<generation>` item ids (the question id is the record id `mq-<H>`). Never one item per alert; nothing is stored about alerts. The group item is closed only by reconcile: `item.choose`, `item.done` and `item.reopen` refuse it `use_memory_answer` (id prefix `mg-`).
- **Errors:** none (reconcile never refuses a write, RG-ST42-2.2).

#### Case matrix: US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 17 | Explicit `contradicts` | Nominal | session links `contradicts(k2, k1)` | both active | one question; both `contradicted` on read | 2.1, 2.2 (frame 9) |
| 18 | One-value relation violated | Edge | `version_min(s, k_a)` then `(s, k_b)` | statements "1.2", "1.4" | one question | 2.1 (frame 10) |
| 19 | Same value twice | Edge | statements "1.4" and "1.4" | single-valued | no question | 2.1 (frame 25) |
| 20 | Simultaneous opposite writes | Edge | two sessions, any order, two processes | | one question after the pair of writes (or after `reconcile`); same set for every permutation | 2.1, 2.2 (frame 11) |
| 21 | Exclusive classes | Edge | `deprecated` and `maintained` disjoint after a promotion; two sessions classify `src/db` | | one question on the two `kind_of` edges; `keep_first` retires the other edge | 2.1, 2.3 (frame 23) |
| 22 | Constraint added on existing data | Edge | accept single-valued | 7 violating pairs | 7 questions (A-4 default); each `contradicted` | 2.2 (frame 12) |
| 23 | Lifted by a session | Edge | session corrects k2 | question open | closed `lifted by <session>`, alert, never `answered` | 2.4 (frame 13) |
| 24 | Both hold | Nominal | `answer both` | | pair compatible for that motif; no question again; other motifs unaffected | 2.3 (frame 14) |
| 25 | Answer after lifted | Error | | lifted | `memory_question_closed`; nothing withdrawn | 2.3 |
| 26 | Contradiction reappears | Edge | a withdrawn side is restored | question closed `lifted` | new question (new generation) | 2.2 |
| 27 | Plain `item.choose` on a question | Error | `arbitre.item.choose` | memory question open | `use_memory_answer` | 2.5 |
| 59 | Group item follows N | Nominal | two contradictions open, then one answered, then the last | | one item `Knowledge to arbitrate (2)`, title updated to `(1)`, done at 0; next contradiction opens `mg-2` | 2.6 |
| 60 | Alert counts | Edge | a session corrects knowledge the pilot attested | no question open | N = 1 (the alert), item created; the pilot's own withdrawal leaves N unchanged | 2.6, 3.4 |
| 61 | Group item answered out of band | Error | `item.choose`, `item.done`, `item.reopen` on `mg-...` | | refused `use_memory_answer`; a record open with a non-active item: next write opens the next generation | 2.6 |
| 28 | Withdrawal in a different scope | Edge | pair across two projects | | impossible: no edge crosses scopes (ST-41) | 2.1 |

## SPEC-US-3: Freshness, confirm, correct, alerts

#### RG-ST42-3.1 : Freshness is derived `@Property`
- **Ref:** US-3/AC-3.1 to 3.4; RG-35.13; INV-169; PROP-61; K-2, K-8, K-9
- **External state:** fingerprints kept by the latest attestation; content of the files seen by the reader.
- **Simulator:** `SimRepo` (fingerprints per place, set per path); real git for the adapter contract (squash, deleted branch, uncommitted change, removed copy).
- **Formal:** `att(k)` = the most recent attestation of `k` (by `at`, then id). `to_recheck(k, reader) <=> paths(k) != empty /\ exists p in paths(k) : fp(att(k), p) is missing, or absent, or != fp(p, reader)`, where `fp(p, reader)` is read **in the repository of `p`** (`Repo::fingerprints`, place per reader, one call per repository for the whole page); a path absent for the reader is `to_recheck`. A knowledge with no path is never `to_recheck` because of code (`no_path`). A repository that cannot be read gives `to_recheck` with reason `repo_unreadable`; freshness is never `up_to_date` unless computed. Independent of any commit: depends on contents only. The attestation's revision is shown, informative.
- **Place of the reader (K-9):** a bound session reads its own repository at `Place::Copy(its copy)` and every other repository of the project at `Place::Default`; any other caller reads every repository at `Place::Default`. A repository entry that is not an existing directory is unreadable (A-6).
- **Result fields:** `freshness in {up_to_date, to_recheck, no_path}`, `freshness_reason?`, `revision` (informative). Replaces ST-41's `not_evaluated`.

#### RG-ST42-3.2 : Confirm `@Property`
- **Ref:** US-3/AC-3.5; RG-35.14; PROP-62; K-8
- **Formal:** `confirm(id)` adds an attestation to `k` with the fingerprints of `paths(k)` read at the confirmer's copy (a launched session: its copy; otherwise the copy of the current directory when it is a repository of the project); `att(k)` advances; freshness is recomputed. `confirmed(k) <=> the attestations of k have >= 2 distinct trusted authors` (derived; A-1). A knowledge with no path can be confirmed from anywhere.
- **Errors:** withdrawn -> `memory_withdrawn`; a path of `k` absent from the confirmer's copy -> `memory_path_absent` (points to `correct`); path-bearing knowledge and the confirmer in no copy -> `memory_no_copy`; unknown or other-scope id -> `memory_not_found`.

#### RG-ST42-3.3 : Correct `@Property`
- **Ref:** US-3/AC-3.5, 3.6; RG-35.14; PROP-62
- **Formal:** `correct(id, statement')` writes, in **one batch**: a new knowledge `k'` (same kinds and same `concerns` by default, caller's attestation with fingerprints as `assert`), the edge `derived_from(k', k)`, and the withdrawal of `k` traced with the caller. No question to the pilot: only two active contradicting knowledge raise one (RG-ST42-2.2 still reconciles).
- **Errors:** as `assert` (statement, links) plus `memory_withdrawn`; nothing written on refusal.

#### RG-ST42-3.4 : Alert on the pilot's knowledge `@Invariant`
- **Ref:** US-3/AC-3.6; RG-35.14, 35.15; Q-M4; INV-177
- **Formal:** derived, never stored: `alert(k) = user_knowledge_withdrawn` when the latest withdrawal of `k` is by a session and an attestation of `k` has author `user` (ST-41), refined to `user_knowledge_corrected` when an active edge `derived_from(k', k)` exists; `alert(e) = user_edge_retired` for an edge retired by a session whose attestation has author `user`. Shown in `read` and in each `search` row; filterable (`states` contains `alerted`); their count feeds the grouped stack item (RG-ST42-2.6). Nothing is blocked. The pilot's own withdrawals and answers never alert.

#### RG-ST42-3.5 : States and filters in results `@Invariant`
- **Ref:** US-3, US-2; RG-35.6; INV-ST41-8
- **Formal:** each result and each `read` carries `untyped`, `contradicted`, `freshness`, `confirmed`, `alert`. Output types follow ST-41's string fields so agents' code does not change (ST-41 A-2): `freshness` in {`up_to_date`, `to_recheck`, `no_path`}, `contradicted` in {`yes`, `no`}; new sibling fields `freshness_reason` and `question` (item id, when open). The filter `states` accepts `untyped`, `contradicted`, `to_recheck`, `confirmed`, `alerted`; it runs while a page is filled (as the kind filter), so a page is never short of matches that exist. `memory_state_unavailable` remains only for an unknown state name.

#### RG-ST42-3.6 : The pilot marks an alert seen `@Invariant`
- **Ref:** US-3/AC-3.6; RG-35.14; Q-M4; A-8 (Quentin, 2026-12-06); INV-ST42-10
- **Formal:** `seen(id)` (action `pilot_only`, `Actor::Pilot`) takes the id of a knowledge or of an edge whose alert (RG-ST42-3.4) stands, and writes one record `arbitre/alert-seen/<id>` with `at` = the time of the withdrawal it acknowledges (the `at` of the knowledge's latest trace; `0` for an edge, which is retired once). An alert **counts in N** iff `seen(id)` is absent or the alert's `at` is greater than the recorded one: a new withdrawal of the same knowledge (restored, then withdrawn again by a session) is a new alert and counts again. Nothing else changes: the knowledge, its trace and its attestations are untouched, the alert stays in `read` and `search` (with `alert_seen: true`) and the `alerted` filter still matches it. The record is written in the same batch as the reconcile step, so the grouped item follows N at once (RG-ST42-2.6). Idempotent: marking a seen alert seen again writes the same record.
- **Errors:** an id with no standing alert (unknown, no withdrawal by a session, the pilot's own act, an edge not retired by a session) -> `memory_no_alert`, nothing written; call from the CLI or the tool server -> `pilot_only` (core).

#### Case matrix: US-3

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 29 | File modified | Nominal | read | content of `src/auth.rs` differs from `att(k)` | `to_recheck` | 3.1 (frame 15) |
| 30 | Revision gone, content same | Edge | read after squash, branch deleted, copy removed | same content | `up_to_date` | 3.1 (frame 17) |
| 31 | Uncommitted change | Edge | author asserted on a modified file; sibling at same head reads | | author `up_to_date`, sibling `to_recheck` | 3.1 (frame 26) |
| 32 | Confirm | Nominal | session confirms | `to_recheck` | attestation added; `up_to_date`; `confirmed` if a second distinct trusted author | 3.2 (frame 16) |
| 33 | Path deleted | Edge | read; then `confirm` | file absent in the confirmer's copy | `to_recheck`; `memory_path_absent` | 3.1, 3.2 (frame 27) |
| 34 | No path | Edge | convention on the whole repository | | `no_path`, never `to_recheck` | 3.1 (frame 2) |
| 35 | Repository unreadable | Error | read | entry not a directory | `to_recheck`, reason `repo_unreadable` | 3.1 |
| 36 | Multi-repository project | Edge | knowledge about repo B read from a session of repo A | | repo A at the session's copy, repo B at default branch | 3.1 (K-9) |
| 37 | Correct | Nominal | `correct(k, ...)` | | `k'` active, `derived_from`, `k` withdrawn, one batch, no question | 3.3 |
| 38 | Session corrects the pilot's convention | Edge | `correct(k, ...)` | attestation `user` | alert `user_knowledge_corrected` on `k` | 3.4 (frame 32) |
| 39 | Pilot withdraws own knowledge | Edge | | | no alert | 3.4 |
| 40 | Confirm in no copy | Error | MCP outside any repository | path-bearing | `memory_no_copy` | 3.2 |
| 41 | Filter `to_recheck` over many pages | Edge | 45 knowledge, 30 stale | | pages 20 and 10, no gap | 3.5 |
| 42 | Confirm a withdrawn knowledge | Error | | withdrawn | `memory_withdrawn` | 3.2 |
| 43 | Unverified authors | Edge | two unlaunched sessions confirm | | attestations added; `confirmed` stays false | 3.2 (A-1) |
| 62 | Mark an alert seen | Nominal | `seen(k)` | session corrected `k`, N = 1 | N = 0, group item done; `k` untouched, still `alerted`, `alert_seen: true` | 3.6 |
| 63 | A new alert counts again | Edge | `seen(k)`, then `k` restored by the pilot and withdrawn again by a session | | N = 1 again | 3.6 |
| 64 | Seen without alert | Error | `seen(k)` on a knowledge nobody withdrew, on the pilot's own withdrawal, on an unknown id | | `memory_no_alert`, nothing written | 3.6 |
| 65 | Seen is pilot only | Error | CLI or tool call | | `pilot_only`; absent from help and tools | 3.6 |

## SPEC-US-4: A launched session gets its project's memory

#### RG-ST42-4.1 : Binding `@Invariant`
- **Ref:** US-4/AC-4.1 to 4.3; RG-26.7; INV-178; frame US-26 rows 12, 13; RG-35.3
- **Formal:** the project of a session is the declared project whose repositories contain the repository the session was launched on (the session record keeps it). **Repository identity (DA F-4):** both sides are compared by canonical path (symlinks resolved, trailing slash and relative forms removed) when they are existing directories; an entry or a session repository that is not a directory matches only by exact string. No folder-name matching for binding (ST-41 keeps it for the current-directory evidence only). A session whose copy no longer exists gets no revision and no fingerprints (absent, never guessed). For a bound session every memory action (`assert`, `classify`, `confirm`, `correct`, `search`, `read`, `withdraw`, `restore`, `withdraw-edge`, `reconcile`) takes that project as default and refuses another: `memory_scope_forbidden`. `project list` shows a bound session only its own project. `vocabulary` is read-only, scope-free and open. The attestation of a bound session is `verified`, carries its tool, and its revision and fingerprints come from **its own copy** (the path recorded at launch), not from the current directory of the tool server.
- **Errors:** project named other than the bound one -> `memory_scope_forbidden`; the session's repository belongs to no project -> `memory_no_project` for every scoped action (the session keeps the vocabulary).

#### RG-ST42-4.2 : Launch result and watching `@Property`
- **Ref:** US-4/AC-4.4, 4.5; RG-26.7, RG-26.5
- **External state:** declared projects; launcher capabilities.
- **Simulator:** `SimLauncher` with and without the memory capability; declared projects in the store.
- **Formal:** `agents session launch` result carries `memory`: `tools` when the launcher has `Capability::Memory`, otherwise `none: launcher without memory capability` (the project is not resolved at launch: the `agents` module reads only its own namespace, so the project of the repository is resolved at the session's first memory call, `memory_no_project` when there is none; A-9); the launch message (`LaunchSpec.prompt`) gains **one fixed line** saying the memory tools exist (`arbitre memory ...`, `vocabulary` readable; A-5 amended), with no project name, no vocabulary and no memory content, and only when the launcher has `Capability::Memory`; a session on a repository of no project is launched all the same. A launcher without capability `Memory` makes the rule "memory in the session" appear in the watched rules of `session list` with its reason; the command line stays available. The launched tool server config already lists every action of the catalogue (ST-38a), so no further wiring is needed for the capable launcher.
- **Errors:** none refused at launch for lack of a project (AC-4.4).

#### RG-ST42-4.3 : Verified authorship `@Invariant`
- **Ref:** US-4/AC-4.3; RG-35.3; RG-21.10 (ST-38a); K-11; INV-ST41-3
- **Formal:** `verified(attestation) <=> author = user (interface) \/ the caller is a started session whose token matched` (ST-38a `identify`). A session claiming an identity without the token is refused by ST-38a (`identity_mismatch`) before any memory action; an unstarted identity stays accepted and unverified (ST-41 behaviour). Trusted authors are the verified ones (glossary).

#### Case matrix: US-4

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 44 | Memory at launch | Nominal | launch on a repo of project A; session searches without a project | A has knowledge | A's knowledge; attestation `verified` with the copy's head | 4.1 (US-26 row 12) |
| 45 | Other project | Error | session names B | | `memory_scope_forbidden` | 4.1 |
| 46 | Repository of no project | Edge | launch | repo in no project | launched all the same; scoped actions `memory_no_project`; `vocabulary` works | 4.1, 4.2 (US-26 row 13) |
| 47 | Launcher without memory capability | Edge | `SimLauncher.without(Memory)` | | rule listed as watched | 4.2 |
| 48 | Attestation from the copy | Nominal | session asserts on a file; tool server cwd elsewhere | | revision and fingerprints of the session's copy | 4.1 |
| 49 | `project list` | Edge | bound session | 2 projects | only its own | 4.1 |
| 50 | Wrong token | Error | `ARBITRE_SESSION` of a started session without its token | | `identity_mismatch` (ST-38a), nothing written | 4.3 |
| 51 | Unlaunched session | Edge | MCP without identity | | accepted, `verified=false`, free of the project binding | 4.3 |
| 52 | Repo moves between projects | Edge | repo moved A to B | live session | live session resolves the project at each call: now B (documented, D-5) | 4.1 |
| 53 | Repository written another way | Edge | project entry `/work/r/`, session launched on `/work/./r` or through a symlink | | same canonical path: bound | 4.1 |
| 54 | Copy removed | Edge | session asserts after its copy was cleaned | | accepted, revision and fingerprints absent | 4.1 |
| 55 | Question item done, deleted or reopened out of band | Error | `item.done`, `item.reopen`, `item.choose` | memory question | the three refused `use_memory_answer`; a record open with a non-active item: next write opens generation n+1 with a new item | 2.2, 2.5 |
| 56 | Name variants | Edge | "Debt", "debt ", "DEBT" by three launched sessions | | one name, one question | 1.5 |
| 57 | Hostile name | Error | kind of 5,000 characters or with a line break | | assertion accepted, `untyped`, never a candidate, no title built from it | 1.5 |
| 58 | Question write fails | Error | simulated failure of the question ops | | the assertion is written, `reconcile: pending`; `memory reconcile` creates the question | 2.2 |

## Dependencies

| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-41 memory (ops, records, index) | Internal | formats, `assert`, `classify`, `withdraw`, search | Blocking, merged |
| ST-33 `Repo::fingerprints` (real since ST-41) | Internal/external (git) | freshness and confirm | Blocking, merged |
| ST-38a sessions (`identify`, session records, `LaunchSpec`) | Internal | verified identity, repository and copy of a session | Blocking, merged; the `proven` accessor (CONFLIT-ST42-5) |
| ST-36 pilot-only actions (interface) | Internal | answer and vocabulary edits offered by the interface | Non-blocking: actions exist as `pilot_only`, called by the interface |
| core `apply_items`, `pending_decision`, `may_set_status` | Internal | question items | Blocking, merged |
| settings (`arbitre.settings.set`) | Internal | `arbitre.memory_n_promo` | Non-blocking |
| git CLI | External | fingerprints | Blocking, installed |

## Conflicts and ambiguities

| # | Rules | Description | Proposed resolution |
|---|---|---|---|
| [CONFLIT-ST42-1] | frame RG-35.8/35.5 vs ST-41 code | frame names `a_classe`, `fichier/composant`; code has `kind_of`, `file/component` | code names win (ST-41 D-1); display names are French |
| [CONFLIT-ST42-2] | Q-M2 ("no grouping") vs RG-35.12 and frame row 12 (one parent, 7 children) | the parent group per TBox version survived the Q-M2 answer in the frame | Arbitration A-4; default: no parent, one question per pair; row 12 amended to "7 questions" |
| [CONFLIT-ST42-3] | RG-35.7 ("answer = choose an option", core `item.choose`) vs effects | core `choose` only records the option and closes; vocabulary, withdrawal and compatible pair would be lost | RG-ST42-2.5 and Arbitration A-3 |
| [CONFLIT-ST42-4] | ST-41 D-3 (every session unverified) vs RG-26.7, RG-35.10 (trusted authors) | ST-38a is merged: the check exists | RG-ST42-4.3 turns it on; Arbitration A-1 |
| [CONFLIT-ST42-5] | RG-26.7 vs `Rec` in `agents_session.rs` | the session record stores `repo` but `Rec` does not expose it | a `proven` accessor of `agents_session.rs` (id, tool, repo, copy), plan T-5 |
| [CONFLIT-ST42-6] | RG-35.13 "default branch of the local clone" vs project repository entries | ST-41 accepts any name without `:`; the adapter takes a directory | Arbitration A-6 |
| [CONFLIT-ST42-7] | RG-35.10 name used as kind and as relation | one question per name, two sorts | D-3: relation if any active edge uses it, else class |
| [CLASSIFICATION A VALIDER] | RG-ST42-3.1 | `@Property` (depends on files) but its pure comparison is an `@Invariant` over given fingerprints | pure comparison tested as invariant, reading as property |

## Candidate invariants

### @Invariant
- `INV-ST42-1` : the vocabulary is one for the installation; versions strictly increase, past versions readable; frozen entries never change; no change rewrites knowledge (INV-174).
- `INV-ST42-2` : `untyped`, `contradicted`, `to_recheck`, `confirmed`, `alert` are derived, never stored (INV-175).
- `INV-ST42-3` : `contradictions` is a pure function: same set for any order of arrival; equal values never contradict; compatible pairs excluded (INV-176).
- `INV-ST42-4` : at most one open question per key (record open and item active); a question stores no statement or example, a promotion stores only the definition; names compare in normal form and a question title is built only from a well-formed name.
- `INV-ST42-5` : a memory question is answered only through `memory answer`; the plain `item.choose` and `item.done` refuse it.
- `INV-ST42-6` : an attestation author is `verified` only for the pilot or a started session proven by its token; only verified authors count for promotion and `confirmed`.
- `INV-ST42-7` : a bound session acts in the memory of its repository's project only, otherwise refused (INV-178).
- `INV-ST42-8` : freshness depends on file contents only, never on a commit surviving; never `up_to_date` unless computed.
- `INV-ST42-9` : the pilot's answers, vocabulary edits and project declarations are `pilot_only`: absent from CLI help and tool server.
- `INV-ST42-10` : an alert is derived from the withdrawal or retirement trace; never blocking; the pilot's own acts never alert; the pilot may mark one seen (it leaves N, nothing else changes) and a new alert counts again.

### @Property
- `PROP-ST42-1` : a name outside the vocabulary used by `>= N` distinct trusted authors in one scope and not refused gives exactly one question, all scopes together, storing the definition only; accepted: version n+1; refused: never again; below `N` before the answer: moot, not flapping (PROP-59). Simulator: launched sessions, pilot.
- `PROP-ST42-2` : for any interleaving of asserts, withdrawals, corrections and vocabulary changes by simulated sessions, the set of open questions equals the set of current contradictions (after `reconcile`), one per `(motif, pair)`; closed without the pilot means `lifted`, never `answered` (PROP-60).
- `PROP-ST42-3` : `to_recheck` holds iff some path of the latest attestation has a missing, absent or different fingerprint at the reader's place; unchanged by squash, deleted branch, removed copy; no path never `to_recheck`; unreadable repository never `up_to_date` (PROP-61).
- `PROP-ST42-4` : `confirm` adds an attestation with the confirmer's current fingerprints (refused on an absent path); `correct` is one batch: new derived knowledge plus withdrawal, no question; a session withdrawing or correcting what the pilot attested alerts (PROP-62).
- `PROP-ST42-5` : the permutation of the order in which two sessions' writes arrive does not change `contradictions` nor the derived states of the memory.

## Decisions taken by default (details in `arbitrations.md` when they need Quentin)

- D-1 Stored names English; new records `arbitre/tbox-version` (one change per version; entries and refused names are folded from the versions, one source of truth, DA F-9), `arbitre/compatible`, `arbitre/memory-question` (declared here, the first consumer; ST-41 A-3). The frame's `tbox-entry` is not a separate record (deviation noted in `arbitrations.md`).
- D-2 `N` is the setting `arbitre.memory_n_promo`, integer >= 2, default 3 (A-2).
- D-3 One question per name; sort `relation` if an active edge uses the name, else `class`.
- D-4 `memory reconcile` (any caller, takes the project like every scoped action, idempotent) repairs questions left missing by a race or a failed question write; a write whose question ops fail after one retry is applied without them (`reconcile: pending`), never refused.
- D-11 A contradiction that reappears after being answered or lifted reopens (new generation); under Q-M2 (no flood guard) this is accepted.
- D-12 Folder fingerprints in a copy include untracked files that are not ignored; the default branch never does: a folder-level statement can read `to_recheck` from build debris. Documented ceiling (`ponytail:`), file-level statements are unaffected.
- D-5 A session resolves its project at each call from its repository (live bind, no snapshot).
- D-6 Question titles carry no statement (`Add <name> to the vocabulary?`, `Contradiction in <project>: <id> and <id>`); statements are read at display.
- D-7 `question show(id, environment)` is `pilot_only` (the interface reads it) and takes the environment explicitly; no global "current environment" exists (A-5 minor).
- D-8 Frame row 12 amended in plan fiche: one question per violating pair, no parent (A-4).
- D-9 `confirm` in no copy is refused for path-bearing knowledge (`memory_no_copy`).
- D-14 Alerts can be marked seen by the pilot (RG-ST42-3.6, Quentin 2026-12-06): one record `arbitre/alert-seen/<id>`; error id `memory_no_alert` added to D-10.
- D-15 The launch result does not name the project (A-9): the `agents` namespace cannot read the memory's projects.
- D-13 A-5 and A-8 amended by Quentin (2026-12-06): one launch-message line, one grouped stack item `mg-<generation>`; alerts stay derived (RG-ST42-3.4) and only their count feeds the group item.
- D-10 Error ids added (add-only, in `CONTRIBUTING.md`): `memory_entry_frozen`, `memory_entry_exists`, `memory_entry_unknown`, `memory_vocab_unknown_end`, `memory_question_unknown`, `memory_question_closed`, `memory_option_invalid`, `memory_withdrawn`, `memory_path_absent`, `memory_no_copy`, `memory_scope_forbidden`, `memory_no_project`, `use_memory_answer`, `memory_no_alert`.
