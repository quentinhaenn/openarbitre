# ST-207 wave 2: detailed rules and plan (2026-12-22)

Details Part D of `02_specs.md` (RG-ST207-38 to 47) and the wave 2 table of `04_plan.md` now that ST-206 PR 3b and PR 1b are on `main`. It adds no scope. Where it narrows a rule, the row is listed in "Rows to sign".

Principle (pilot, 2026-12-22, `docs/experiments/narration-local-2026-12-21.md`): observed facts, prior state, target state, declared justification and unknowns are separate, each with its provenance. A correct citation does not make a sentence faithful, so nothing a model wrote is ever the only carrier of a consequence, a negation, a condition or an exception: the source's own words and the code of both sides are always beside it. All of this works with no model.

## PR split (replaces the wave 2 rows of `04_plan.md`; grouped by pilot stop)

| PR | state `pr` | Tasks | Stop |
|---|---|---|---|
| 2a engine: declared sources, composition, carry, revisions; `diff.report` publishes `declared` | 3 | T-11, T-12, T-14, T-15 | Full review and contract rows W-1 to W-5 before merge |
| 2b action, stores | 4 | T-13, T-16 | authorization, `call.rs`, contract rows before merge |
| 2c thresholds file, scorer | 5 | T-17 | thresholds signed before the first scored run |

## W2-A Declared sources (RG-39 with RB-D6; new file `crates/diff/src/declared.rs`)

- **A1** A `Declared` item is a verbatim passage: `{id, role, source, ref, section?, path?, range?, text}`. `source` is `commit`, `comment`, `cycle_doc`, `pr_title` or `pr_body`; `role` is `prior`, `target`, `justification`, `unknown` or `unsorted`.
- **A2** The role comes only from the source's own heading, by a closed word list; a heading matching zero or two roles gives `unsorted`. A sub-heading without a role inherits its parent's. A role is never guessed from the prose.
- **A3** Passages are blank-line paragraphs; a fenced block is one passage and a `#` inside it is not a heading. Text is never shortened or reworded.
- **A4** Commits: non-merge commits of `resolved..head`, oldest first, subject and body paragraphs, all `unsorted` unless the body has headings. A paragraph made only of `...-by:` trailers is left out (it carries e-mail addresses). More than 50 commits: the newest 50 and the limit `declared_truncated`.
- **A5** Comments: runs of added full-line comments in changed blocks, `ref` `git_blob` at the head, with path and range, `unsorted`.
- **A6** Cycle documents: for each `.ctdd/stories/<id>/` holding a changed path, `01_story.md` at the head; only passages with a role are kept. Reading is local; sending them to a model needs `allow_cycle_docs` (RG-20).
- **A7** The PR body is not in the local store today. It enters as an optional input of the library; until a source exists the report carries the limit `pr_body_unavailable`. Never fetched here.
- **A8** `diff.report` publishes `declared` (key absent when empty), in the deterministic profile too.

## W2-B Composition (RG-38, 39; new file `crates/diff/src/compose.rs`)

- **B1** `candidates`: fragments that are neither mechanical nor in `skip`, with their text; one context excerpt per block (10 lines each side, head side, else base side); one excerpt per observation evidence with a range; declared items (`cycle_doc` as `CycleDoc`, the rest as `DeclaredRationale`).
- **B2** Ids kept; an id already taken gets `-2`, `-3`. Category kept. Importance: floor `high` when a cited fragment is in a `Full` zone.
- **B3** A `declared` statement whose text is not found verbatim in its source (white space folded) is published `inferred`: a paraphrase is a reading, not a declaration. In both cases `source` is `{type, id, revision, quote}` with the source passage in `quote`.
- **B4** `support`: verbatim gives `resolved` scope `quote`; everything else the model wrote gives `inferred` scope `model`. Never `observed`, `executed` or `confirmed`.
- **B5** For every block a decision cites, `changed` evidence is added by Anvil: old side claim `before`, new side claim `after`, `resolved`. The code of both sides is beside every generated before and after.
- **B6** Evidence the model cites: kind `changed` (fragment), `context` (excerpt) or `rationale` (item with a path); `resolved` and `inferred`. An item with no path (a commit) is not evidence: limit `evidence_without_excerpt`.
- **B7** An observation is addressed by a decision iff the decision cites all its fragments and, when it has `contradicts` evidence, one of these ranges. Its evidence then joins the decision. Otherwise it stays `unaddressed`.
- **B8** A structural observation no model decision addresses keeps its deterministic decision: a model run never makes the report poorer.
- **B9** A statement that is not verbatim and compares performance (closed word list) is removed and asked as a question: `Is this measured? No run is attached: "<text>"` (RB-D5).
- **B10** Evidence is verified like the analyzers' (`evidence.rs`); a drop is a limit naming the decision.
- **B11** Outcome `Failed`: profile `enriched`, `partial`, reason `interpret_failed`, limit `interpret: failed (<offline or id>)`, decisions of the deterministic profile (ex3).
- **B12** `guarantees` stays `[]` (story, "Out of scope").

## W2-C Correspondence (RG-40, RB-V3 to V5; new file `crates/diff/src/carry.rs`)

- **C1** `same`, `moved`, bijection and withdrawal follow `decision-diff/04-architecture.md` "Identity, correspondence and revisions". The anchor of a pure addition is not in the stored comparison; it is recomputed from the blocks of the file.
- **C2** All blocks `same`: id and presented text kept byte for byte, fragment ids and ranges updated.
- **C3** Some blocks `moved`, none unmatched or shared: id kept, but the generated text described other code: `before`, `after` are emptied, rationale `unknown`, risks and questions dropped, `changed` evidence rebuilt, limit `reinterpretation_needed` naming the id. A later run whose decision covers it inherits the id.
- **C4** Otherwise `withdrawn`: `change_removed` when the base side of every former block is no longer changed, else `ambiguous`; `successors` are the decisions citing a block that was a candidate.
- **C5** An unmapped anchor, or a `line_map` error, is never "unchanged".

## W2-D Revisions (RG-41, RB-V1; new file `crates/diff/src/revision.rs`)

- **D1** `evidence(...)`: sha256 over cited fragment and context texts in file order (no line numbers), sorted callers and tests, guarantees, importance floor, and the text hash of the rationale sources the decision cites, of those on its files, and of the PR title and body.
- **D2** Computed on demand, never stored in the decision; B.3 publishes it (the marker `review_fields_unavailable` stays as signed).
- **D3** `context_revision` gains `sources` (hash of the declared items) and the real profile; with no declared item and the deterministic profile the signed value is unchanged.

## Rows to sign (proposed; written in `docs/contract/ST-207.md` section 14)

| Row | Change |
|---|---|
| W-1 | `Report.declared` (A1, A8) and the limits `declared_truncated`, `pr_body_unavailable` |
| W-2 | `Stmt.source` = `{type, id, revision, quote}`; verbatim rule B3, B4 |
| W-3 | `context_revision` formula (D3), the extension row P-9 of ST-206 assigned to B.2 |
| W-4 | limits `evidence_without_excerpt`, `reinterpretation_needed`; `withdrawn` entries `{id, last_state, reason, successors}` |
| W-5 | fixtures ex1 and ex6 show model text as `observed`; under P-7 and B3 the engine can only publish `inferred` or a verbatim `declared`. Regeneration with C, after signature |

## Tasks and briefs

- **T-11** compose (B1, B2, B5 to B8, B10 to B12). Reuse `account::{account, deterministic}`, `interpret::{Candidate, Answer, apply_floor}`, `evidence::verify`.
- **T-12** declared and bases (A, B3, B4, B9). Reuse `blocks::run_git_output`, `mechanical`'s comment prefixes, `checkout::{entry_at, read_at}`.
- **T-14** carry (C). Reuse `blocks::{carry, canon_diff}`, `LineMap`.
- **T-15** revision (D), wiring of `declared` in `diff.report`.
Red tests by the story session: `crates/diff/tests/{declared,compose,carry,revision}.rs`. Coders: Sonnet, one per file group, never touching a test.
