# ST-207 wave 2: detailed rules and plan (2026-12-22)

Details Part D of `02_specs.md` (RG-ST207-38 to 47) and the wave 2 table of `04_plan.md` now that ST-206 PR 3b and PR 1b are on `main`. It adds no scope. Where it narrows a rule, the row is listed in "Rows signed".

Principle (pilot, 2026-12-22, `docs/experiments/narration-local-2026-12-21.md`): observed facts, prior state, target state, declared justification and unknowns are separate, each with its provenance. A correct citation does not make a sentence faithful, so nothing a model wrote is ever the only carrier of a consequence, a negation, a condition or an exception: the source's own words and the code of both sides are always beside it. All of this works with no model.

## PR split (replaces the wave 2 rows of `04_plan.md`; grouped by pilot stop)

| PR | state `pr` | Tasks | Stop |
|---|---|---|---|
| 2a engine: declared sources, composition, carry, revisions; `diff.report` publishes `declared` | 3 | T-11, T-12, T-14, T-15 | Full review and contract rows W-1 to W-5 before merge |
| 2b action, stores, display | 4 | T-13, T-16, W2-E | authorization, `call.rs`, contract rows before merge |
| 2c thresholds file, scorer | 5 | T-17 | thresholds signed before the first scored run |

## W2-A Declared sources (RG-39 with RB-D6; new file `crates/diff/src/declared.rs`)

- **A1** A `Declared` item is a verbatim passage: `{id, role, source, ref, section?, path?, range?, text}`. `source` is `commit`, `comment`, `cycle_doc`, `pr_title` or `pr_body`; `role` is `prior`, `target`, `justification`, `unknown` or `unsorted`.
- **A2** The role comes only from the source's own heading, by a closed word list; order: the heading's own single match, else its parent's role, else `unsorted`. Two roles in one heading, or a negation in it (`non`, `not`, `no`, `never`, `without`, `out of scope`), or a role named elsewhere than at its start ("State before"), give `unsorted` and stop the inheritance: "Non-goals" under "Goals" is not a target. List (a heading starts with it): prior = before, prior state, current state, what exists, existing, today, previously; target = after, target state, target behaviour, acceptance criteria, expected, goal(s), what changes; justification = why, rationale, reason(s), motivation, justification, problem; unknown = open question(s), unknown(s), hypotheses, assumptions, to confirm. `Need` is not in it: it states the prior state in some stories and the target in others. A role is never guessed from the prose.
- **A3** Passages are blank-line paragraphs; a fenced block is one passage and a `#` inside it is not a heading. Text is never shortened or reworded; only comment markers are removed (A5).
- **A4** Commits: non-merge commits of `resolved..head`, oldest first, subject and body paragraphs, always `unsorted`. Every `...-by:` line holding an address, any case, is left out wherever it stands; "Stand-by: never for guests" stays. A message that is not UTF-8 gives `declared_unreadable` for that commit alone. More than 50 commits: the newest 50 and the limit `declared_truncated`.
- **A5** Comments: every contiguous full-line comment of the head holding an added line, whole (an edited line alone can lose the "never" of the line before), once per comment; each file is read once; `ref` `git_blob` at the head, with path and range, comment markers removed, `unsorted`.
- **A6** Cycle documents: for each `.ctdd/stories/<id>/` holding a changed path, `01_story.md` at the head; only passages with a role are kept. Reading is local; sending them to a model needs `allow_cycle_docs` (RG-20).
- **A7** The PR body is not in the local store today. It enters as an optional input of the library; until a source exists the report carries the limit `pr_body_unavailable`. Never fetched here.
- **A8** `diff.report` publishes `declared` (key absent when empty), in the deterministic profile too.

## W2-B Composition (RG-38, 39; new file `crates/diff/src/compose.rs`)

- **B1** `candidates`: fragments that are neither mechanical nor in `skip`, with their text; one context excerpt per block (10 lines each side, head side, else base side); one excerpt per observation evidence with a range; declared items except the title, which `build_request` adds. Except for changed lines, which are the change itself, anything under `.ctdd/` is sent as `CycleDoc`, evidence excerpts included, so `allow_cycle_docs` governs it. `build_request` returns which candidate each sent id came from.
- **B2** Ids kept; an id already used in this PR, by a kept, reinterpreted or withdrawn decision, gets `-2`, `-3` (RB-V4), except the inheritance of C3. Category kept. Importance: floor `high` when a cited fragment is in a `Full` zone. `symbols` and `impact` are filled from the comparison, as in the deterministic profile.
- **B3** A statement is `declared` only if (1) its text, white space folded, is the whole passage (a sentence taken alone can leave the exception in the next one), and (2) the passage's role fits the slot: `prior` for before, `target` for after, `justification` or `unsorted` for rationale, `unknown` for risks. Otherwise it is published `inferred`. In both cases `source` is `{type, id, revision, quote}` with the whole passage in `quote`.
- **B4** `support`: `declared` gives `resolved` scope `quote`; everything else the model wrote gives `inferred` scope `model`. Never `observed`, `executed` or `confirmed`.
- **B5** `changed` evidence is added by Anvil, one range per contiguous run of cited lines and side, never the whole block: old side claim `before`, new side claim `after`, `resolved`. An uncited line is never shown as support.
- **B6** Evidence the model cites: `context` for an excerpt or an uncited fragment, `rationale` for an item with a path; `resolved` and `inferred`. A cited fragment of the decision itself is skipped when it `supports` (B5 has it), kept when it contradicts. An item with no path (a commit) is not evidence: limit `evidence_without_excerpt`, naming the item and never the model's words. Reference type `git_blob`, cycle documents included.
- **B7** Contradicting evidence of an observation joins every decision that cites one of its fragments. The observation counts as addressed only if it has fragments, the decision cites them all, and the model cited excerpts overlapping every one of its contradicting passages. An observation without fragments or without contradicting evidence (a removed test, a rename) stays in `unaddressed`; structural observations follow B8.
- **B8** A structural observation whose fragments are not all cited by one decision keeps its deterministic decision: a model run never makes the report poorer. A decision stripped by C3 covers nothing.
- **B9** A performance claim (closed word list; "3 times" only before a comparative) in before, after, risks, alternatives or an evidence claim is removed, verbatim or not, and asked once: `Is this measured? No run is attached: "<text>"` (RB-D5). It may stay in a `declared` rationale, with the question. An emptied `after` reads `Changed: <paths>`, basis `observed`, scope `cited lines`.
- **B10** Every rule id, back-quoted name, and symbol of the comparison written with `_` or a capital (a plain word like `new` is English) found in a model claim must occur, as a whole word, in the cited range, else the evidence is dropped with a limit naming the decision (RB-E6). References and ranges are verified by `evidence.rs`.
- **B11** Outcome `Failed`: profile `enriched`, `partial`, reason `interpret_failed`, limit `interpret: failed (<offline or id>)`; decisions are the carried ones, then the deterministic ones they do not cover (ex3 when nothing is carried).
- **B12** `guarantees` stays `[]` (story, "Out of scope").

## W2-C Correspondence (RG-40, RB-V3 to V5; new file `crates/diff/src/carry.rs`)

- **C1** `same`, `moved`, bijection and withdrawal follow `decision-diff/04-architecture.md` "Identity, correspondence and revisions". An empty text never counts as "same old text" or "same new text": two unrelated additions at one point do not match. The anchor of a pure addition is not in the stored comparison; it is recomputed from the blocks of the file.
- **C2** All blocks `same` **and** evidence revision (D1) unchanged: id and presented text kept byte for byte; fragment ids and ranges updated; a context range is found again by its text, and dropped with a limit unless found exactly once. Floor, impact and observation evidence are recomputed every time.
- **C3** No block unmatched or shared, but one `moved` or the evidence revision changed: id kept, generated text removed (before, rationale, risks, questions, alternatives; category `other`; `after` as in B9), `changed` evidence rebuilt, limit `reinterpretation_needed` naming the id. A later run whose decision cites the same lines, else alone the same blocks with at least one common line, inherits the id and the review. A decision once stripped stays in this case, with its limit, until a run explains it.
- **C4** Otherwise `withdrawn`: `change_removed` when the base side of every former block is no longer changed, else `ambiguous`. The entry keeps `candidates` (blocks of the current head that were candidates); `successors` are the decisions citing one of them, recomputed at each composition, so a run made later on the same head still links them.
- **C5** An unmapped anchor, or a `line_map` error, is never "unchanged"; an unreadable base diff also gives the limit `correspondence_unavailable`. A decision that cited only part of a block follows its lines by their text; if one is not found exactly once, it is withdrawn (`ambiguous`).
- **C6** The predecessor is the last report of the PR that has a decision list, whatever its profile; its `withdrawn` entries are carried forward, never dropped.

- **C7** A deterministic decision is a fact read again at each head, not a text to keep: it is matched by its observation id. Still observed: the analyzer's current content, with the former id and review. No longer observed: `withdrawn` as in C4. A composed decision citing exactly its lines takes its id and review; one citing them all and more replaces it, and the fact is `withdrawn` with reason `superseded` and that successor.
- **C8** A decision is kept (C2) only if each quote it cites is still among the current sources of the same kind and path, and for a `declared` statement under a role that fits its slot; a commit is matched by its text, so a rebase keeps it, and `source` then names the current commit. When the commits were truncated (A4), a commit still in `resolved..head` counts as present.

Known limits: a comment that starts at the end of a code line and goes on below is quoted from its first full line; an address on the second line of a folded trailer is published; two facts with one name are told apart by their order only.

## W2-D Revisions (RG-41, RB-V1; new file `crates/diff/src/revision.rs`)

- **D1** `evidence(...)`: sha256 over `(path, side, text)` of the cited fragments and of all published evidence in file order (no line numbers), sorted callers and tests, guarantees, importance floor, and the text of the rationale sources: those the decision cites, those with a path among its files, and the PR body. The title counts only when cited. A cited source is hashed from its stored quote; whether it still exists is C8.
- **D2** Computed on demand and kept beside the report by its store (T-16), never in the decision; B.3 publishes it (the marker `review_fields_unavailable` stays as signed).
- **D3** `context_revision` gains `sources` (hash of the declared items), the real profile and the run id when there is one (RB-R9); with none of them the signed value is unchanged.

## W2-E Display (RG-47; `crates/web/ui`, in PR 2b, before `diff.interpret` is enabled)

- **E1** The contradiction alert uses only evidence with `observed` support: a model's claim never takes the place of an analyzer's.
- **E2** The source quote is shown beside every statement that has one, and `declared` passages are readable without a model.
- **E3** Model text is plain text: `![x](http://h/?q=1)` renders literally and requests nothing (test). Bidirectional and zero-width characters are made visible.

## Rows signed by the pilot on 2026-12-22 (written in `docs/contract/ST-207.md` section 14)

| Row | Change |
|---|---|
| W-1 | `Report.declared` (A1, A8) and the limits `declared_truncated`, `pr_body_unavailable` |
| W-2 | `Stmt.source` = `{type, id, revision, quote}`; rule B3, B4 (whole sentences, role fits the slot) |
| W-3 | `context_revision` formula (D3), the extension row P-9 of ST-206 assigned to B.2; run id included |
| W-4 | limits `evidence_without_excerpt`, `reinterpretation_needed`; `withdrawn` entries `{id, last_state, reason, successors, candidates}` |
| W-5 | fixtures ex1 and ex6 show model text as `observed`; under P-7 and B3 the engine can only publish `inferred` or a verbatim `declared`. Under B7 `o-rule-removed-RG-ST04-5.2#2` is addressed when the spec excerpt is cited, and unaddressed when `allow_cycle_docs` is off. Regeneration with C, after signature |
| W-6 | clarification of RB-V5: an empty text is never the "same" text (C1) |

## Tasks and briefs

- **T-11** compose (B1, B2, B5 to B8, B10 to B12). Reuse `account::{account, deterministic, claims}`, `interpret::{Candidate, Answer, apply_floor}`, `evidence::verify`.
- **T-12** declared and bases (A, B3, B4, B9). Reuse `blocks::run_git_output`, `mechanical`'s comment prefixes, `checkout::{entry_at, read_at}`.
- **T-14** carry (C). Reuse `blocks::{carry, canon_diff}`, `LineMap`.
- **T-15** revision (D), wiring of `declared` in `diff.report`.
Red tests by the story session: `crates/diff/tests/{declared,compose,carry,revision}.rs`. Coders: Sonnet, one per file group, never touching a test.
