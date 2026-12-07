# Devil's Advocate review: ST-28, what changed between two iterations

Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md`, `03_archi.md`, `04_plan.md` v1, ST-26 (`02_specs.md`, `04_plan.md`, `state.json`), ST-64 (`02_specs.md`), cadre `02_specs.md` SPEC-US-17, `03_archi.md` D-5, the merged code in `crates/diff/src/`.

## Verdict global
**PASSE AVEC RÉSERVES.** The comparison itself is sound and small. The risks are around it: what feeds it (verdicts that an adversarial agent can write, a stored summary that cannot yet carry the data) and the order in which other stories land. Iteration 1; the majors are folded into specs, architecture and plan v2 below, no second iteration needed.

## Failles identifiées

### [MAJEUR] F-1 : the slowest link is outside the story
- **Axe** : Cohérence. **Source** : ST-26 `state.json` (`PR 4` waits for the accepted test split, A-6, which waits for G-3, Quentin's labelling); `04_plan.md` v1 T-5, T-6.
- **Description** : `diff.delta` needs `decisions` in the stored summary, which only ST-26 PR 4 writes. T-5 and T-6, hence the third completion criterion ("forced push gives N acceptances lost" through the CLI), can wait weeks while the library is done.
- **Preuve** : plan v1 lists the dependency once, without saying which tasks it blocks.
- **Resolution (plan v2)**: dependencies stated per task; PR split puts the library first (PR 1, 2) and only PR 3 waits; the kernel criteria (cases 1 to 21) are met without PR 3.

### [MAJEUR] F-2 : the digest edits files that three ST-26 PRs are still editing
- **Axe** : Régressions. **Source** : `03_archi.md` table (`extract/mod.rs`, `paths.rs`, `rust/structure.rs`); ST-26 PR 2 to 4.
- **Description** : `Decision` gains a field and every constructor of a decision must fill it. ST-26 PR 2 (risk, coverage), PR 3 (fixes from the measuring rounds) and PR 4 (summary) all touch these files.
- **Resolution (plan v2)**: T-2 is one field plus substance lines next to the facts; it lands after ST-26 PR 3 when that is open; a conflict is resolved by rebasing, never by duplicating the builders.

### [MAJEUR] F-3 : digests are comparable only within one extractor
- **Axe** : Cas d'erreur / Edge cases. **Source** : RG-ST28-1; ST-26 `04_plan.md` T-6 (knobs change what a decision rests on).
- **Description** : two stored summaries made by different extractor versions can hold different digests for the same unchanged decision; the delta would report a "modified" decision and reopen an accepted one for nothing, after every extractor upgrade.
- **Resolution (specs, plan v2)**: digest carries a format prefix `1:`; a prefix mismatch between the two iterations is a refusal (`decisions_unavailable`, reason `digest_format`); literal digests are pinned by tests so that an accidental change of any substance fails.

### [MAJEUR] F-4 : a verdict in the branch's file is agent-writable
- **Axe** : Sécurité & intégrité. **Source** : cadre `03_archi.md` D-5 (the file lives in the branch, versioned with the modification), `02_specs.md` RG-16.4; RG-ST28-3 step 5.
- **Description** : the agent that opens the PR can commit `accepted` blocks with the right digests. `settled` then hides those decisions from the pilot: INV-ST28-3 ("settled only through a valid verdict") is only as strong as the authenticity of a verdict, which this story does not decide. Chaining over iterations does not help (a forged block at iteration n-1 is present in the previous reviews at n).
- **Resolution**: out of this story's reach; recorded as a requirement on ST-27 (the reader returns only verdicts it can attribute to the pilot, or declares the gap) and as question A-5 for Quentin with a recommendation. The limit is written in `docs/diff-check.md` (T-7). Not a blocker for the kernel: it trusts what the reader returns.

### [MAJEUR] F-5 : which decisions file at a head, when the branch name is unknown
- **Axe** : Cas d'erreur. **Source** : RG-ST28-7 (v1: `<branch>.toml`), ST-64 `summarize --pr` (only `refs/pull/<n>/head`, no branch name offline).
- **Description** : the reviewer's machine summarizes with `--pr`; the file name cannot be derived; `reviews` would be `{}`, every verdict looks lost and nothing is settled.
- **Resolution (specs, plan v2)**: `reviews` is read from the files under `.arbitre/decisions/` that the PR **adds or modifies** against the merge base (the report's changed files), whatever their name. A forced push that deletes the file leaves none: `{}`, so the loss is seen. Several files: union, same id in two files takes the first by sorted file name (`ponytail:`).

### [MAJEUR] F-12 : ST-27 is assumed, not read
- **Axe** : Complétude. **Source** : task statement; `01_story.md` "Assumptions on ST-27".
- **Description** : no ST-27 sheet was on any branch when this was written. The shape of a verdict, its digest, the never-delete rule and the reader are assumptions.
- **Resolution (plan v2)**: the assumptions are explicit requirements; a **re-read gate**: when ST-27's PR merges, its specs are compared with `02_specs.md` "Requirements placed on other stories" before T-1 starts, and any gap is a change to this story's specs in PR 2's first commit, not a silent adaptation.

### [MINEUR] F-6 : "first iteration" is claimed when the line is merely missing
- **Source** : AC-1.4, RG-ST28-5 step 3. A reviewer machine with no line for the key sees every decision as new. **Resolution**: same fields, the text says `(no earlier iteration on record)`; settled rows still follow valid verdicts.

### [MINEUR] F-7 : UX said a first iteration is all "to review"
- **Source** : `01b_ux.md` vs RG-ST28-3 step 5 (valid verdicts settle in any iteration). **Resolution**: UX text corrected: `first iteration: n decisions, k new`, settled rows still counted.

### [MINEUR] F-8 : INV-ST28-4 was muddled
- **Source** : `02_specs.md` v1. **Resolution**: now "every current id is in exactly one of `settled` and `to_review`".

### [MINEUR] F-9 : `settled` as counts hides ids the interface may want to expand
- **Source** : `01b_ux.md` hierarchy ("collapsed, expandable"). **Resolution**: `settled` is a list of `{id, state}`; the text still shows counts.

### [MINEUR] F-10 : `reviews` grows with the file, which never prunes
- **Source** : RG-ST28-7 and requirement (b) on ST-27. **Resolution**: documented ceiling (`ponytail:` at the reader call); a limit if records ever matter.

### [MINEUR] F-11 : two keys for one PR
- **Source** : RG-ST28-6. A PR summarized by branch on the agent's machine and by `--pr` on the pilot's lives in two lines of two stores. **Resolution**: stated in the docs: lines are per machine, the explicit `--since` is the bridge; covered by F-6's text.

### [MINEUR] F-13 : the `sha2` line may trip the dependency boundary check
- **Source** : `CONTRIBUTING.md` "Dependencies". **Resolution**: T-1/T-2 check first; fallback stored in `03_archi.md`.

### [MINEUR] F-14 : story AC-4.1 said "still live", specs say "valid against the current digest"
- **Resolution**: the story's AC aligned (a verdict that no longer applied is not a loss).

## Axes sans faille détectée
- Régressions on ST-64: RAS beyond F-2, the keys are add-only and `from_body` keeps them; the pure-read invariant is tested (case 32).
- Over-engineering: RAS, the line is the smallest thing that survives a forced push (a bare `--since` would hand the sha-hunting to the pilot, A-2's alternative); no new crate, no new trait.
- Edge cases: the matrix covers detached HEAD, bounds, damaged records, unusable summaries.

## Recommandation
Plan v2 folds F-1 to F-14. Go to the skeleton phase for PR 1 (T-2, T-4) whenever Quentin wants; PR 2 after ST-27 and its re-read gate (F-12); PR 3 after ST-26 PR 4.
