# Devil's Advocate review: ST-44 (iteration 1)

Inputs: `04_plan.md` v1, `02_specs.md` v1, `01_story.md`, `01b_ux.md`, `03_archi.md`; codebase at `0bc8d33` (`wiring/agents.rs`, `wiring/arbitre_item.rs`, `wiring/arbitre_pilot.rs`, `core/graph.rs`, `core/item.rs`).

## Verdict global
**BLOQUÉ.** One finding touches the core claim of US-4 (the answer "readable by that session alone" is contradicted by two read paths that already exist), and one planned test is infeasible as written. The rest is reservable.

## Failles identifiées

### [BLOQUANT] F-1 : "Only the carrying session can read the answer" is false for the merged read paths
- **Axe** : Sécurité & intégrité
- **Source** : `01_story.md` US-4/AC-4.1, AC-4.2 and Global rules ("never delivered to anyone but the session that deposited it"); `02_specs.md` RG-ST44-3.1, PROP-ST44-1; `04_plan.md` T-4 (adds `authorization`, `stale`, `to` columns to `agents.gesture.list`); code: `wiring/agents.rs` `gestures()` (any caller, every gesture, `status`, `waiting` session id), `wiring/arbitre_item.rs` `arbitre.item.list` / `.show` (status, options, chosen for any item)
- **Tâche(s) concernée(s)** : T-2, T-4
- **Description** : `agents gesture list` and `arbitre item list|show` are non-pilot actions with no identity check: any session already sees, for every gesture, whether it is done and (via `show`) the chosen option. T-4 widens the first with the authorization and the stale reason (with heads). AC-4.1 ("a session that did not deposit the gesture reads nothing") and PROP-33 are therefore unsatisfiable by `agents.reply` alone, and the plan has no task that either closes those paths or states that they are out of the claim.
- **Preuve** : a test written exactly as AC-4.2 says ("each reads only its own gestures, in every state") passes on `agents.reply` and still lets session B read A's answer through `item show`; the plan's T-4 criterion checks only `agents.reply`.

### [MAJEUR] F-2 : PROP-ST44-5 (two concurrent grants from two processes) cannot be run
- **Axe** : Cohérence
- **Source** : `04_plan.md` T-3 criterion ("two grants from two processes on one file"); `02_specs.md` PROP-ST44-5; `crates/cli/src/main.rs` `pilot_called` (the CLI refuses the pilot action before running it)
- **Tâche(s) concernée(s)** : T-3
- **Description** : `grant` is `pilot_only`; no binary run reaches it with `Author::UiUser`. The plan's own testing paragraph says success paths run in-process, which contradicts the two-process criterion.
- **Preuve** : `tests/pilot.rs` pins `pilot_only` exit 1 for every pilot action by CLI call.

### [MAJEUR] F-3 : The `stale` instruction is wrong for two of the three reasons
- **Axe** : Edge cases
- **Source** : `01b_ux.md` UX-2 and the `stale` row; `02_specs.md` RG-ST44-3.2 row 7 and RG-ST44-3.6 (redeposit seals against a clean copy; dirty → `gesture_copy_invalid`; absent → refused)
- **Tâche(s) concernée(s)** : T-2, T-5
- **Description** : a reading `stale` with reason `tracked_modified` or `copy_missing` says "deposit it again from your current head". The redeposit then refuses (`gesture_copy_invalid`). The session, which follows the text it reads, loops between the two refusals. Matrix US-3 row 7 shows the refusal but no reading text that leads out of it.
- **Preuve** : UX-2 pins one sentence for all `stale` readings; T-2 asserts it literally.

### [MAJEUR] F-4 : A grant racing a redeposit stores an authorization on the old fingerprint, and nothing says the taker must compare
- **Axe** : Sécurité & intégrité
- **Source** : `02_specs.md` RG-ST44-1.1 (read-check-write), RG-ST44-3.2 row 7, `03_archi.md` decision 6 (only the grant/send-back race is analysed); frame RG-25.2 ("empreinte changée → autorisation caduque")
- **Tâche(s) concernée(s)** : T-3, T-5; ST-37 (out)
- **Description** : grant reads fingerprint F1, a redeposit writes F2 and clears `authorized`, the grant then writes `authorized{F1}`. The reading catches it (row 7), the take (ST-37) is not told to compare `authorized.fingerprint` with the stored `fingerprint`; the extension contract in the glossary and in T-6 omits this rule.
- **Preuve** : INV on PROP-ST44-3 ("an authorization never survives a redeposit") is tested only sequentially.

### [MINEUR] F-5 : Row 9 and row 18 need a failing git, the plan says "real git"
- **Axe** : Cas d'erreur
- **Source** : matrix US-1 row 9, US-3 row 18; `04_plan.md` T-3, T-4
- **Description** : with the real `Git` adapter these rows need a missing binary; changing `PATH` in-process races other tests. The plan does not say how they are produced (a `Repo` stub in the generic `Agents<R>` would).

### [MINEUR] F-6 : Existing ST-33 tests and the `gesture list` schema may break
- **Axe** : Régressions
- **Source** : `crates/cli/tests/agents_deposit.rs` (repeated deposits, list rows); `04_plan.md` T-4, T-5
- **Description** : the replay branch now reads the head; list rows gain three columns. The plan does not name running the existing ST-33 suite unchanged as a completion criterion.

### [MINEUR] F-7 : Accepted risk AC-4.4 and the `next` of `authorized` are not documented/owned
- **Axe** : Complétude
- **Source** : `01_story.md` AC-4.4; `01b_ux.md` (`authorized` next names "ST-37"); `04_plan.md` T-6
- **Description** : T-6 does not list stating the same-account imitation risk; the `authorized` sentence is a constant that ST-37 must edit in `reply.rs`, which the plan does not hand over.

### [MINEUR] F-8 : T-3 is one L task for seven actions
- **Axe** : Over/Under-engineering
- **Source** : `04_plan.md` T-3 (100 min: five pilot actions, `resolve`, conformance, in-process harness)
- **Description** : the in-process harness (store, clock, `Context`, real git) is built inside the same task as the actions; a miss on it blocks everything in PR 2.

## Axes sans faille détectée
- **Complétude (specs)** : every RG-ST44, INV and PROP maps to a task; the three matrices are covered except the rows noted in F-5.
- **Cohérence avec la codebase** : child wiring files by `#[path]`, one `apply_items` per action, `pilot_only` helper pattern, no frozen type touched: all verified against the code.
- **Régressions du contrat gelé** : none; no amendment, no CI row.

## Recommandation
Back to the Planner for F-1 (and the story/spec wording it forces, to the Specifier) and F-2 to F-4. F-5 to F-8 may be folded without a new iteration.

---

# Iteration 2 (plan v2, specs v2, story, UX amended)

## Verdict global
**PASSE AVEC RÉSERVES.** F-1 to F-8 are folded; no blocking finding remains. The reservations below touch no core rule and need no third iteration.

## Verification of the iteration-1 findings
- **F-1** : AC-4.1 now says "through the reading of this story"; AC-4.5 and RG-ST44-3.7 state the open views and pin their three yes/no columns; P-7 and T-4 assert the list rows gain nothing else; Q4 carries the product choice. Closed.
- **F-2** : PROP-ST44-5 runs as two threads with two store handles on one file (T-3). Closed.
- **F-3** : the `stale` sentence is per reason (RG-ST44-3.2, UX table, UX-2), asserted literally per reason in T-2; matrix rows 28, 29. Closed.
- **F-4** : the taker rule is in the extension contract and in T-6; PROP-ST44-7 and matrix row 30 are tested in T-5 in both orders. Closed.
- **F-5 to F-8** : P-6 (failing git), the unchanged ST-33 suite as a criterion (T-4, T-5), T-6 docs and the ST-37 handover line, T-3 split into T-3 and T-3b. Closed.

## Nouvelles remarques (MINEUR, pas de nouvelle itération)

### [MINEUR] F-9 : the list's `stale: yes` is stored-only and can disagree with the live reading
- **Axe** : Cohérence
- **Source** : `02_specs.md` RG-ST44-3.7 (no git on the list) vs RG-ST44-3.2 row 7 (live)
- **Description** : an authorized gesture whose copy moved reads `stale` through `agents.reply` but `authorization: yes, stale: no` in the list until a go attempt or the take writes the marker. The interface (ST-36) must not present the list column as the live truth.
- **Preuve** : matrix row 31 asserts the columns on stored states only.

### [MINEUR] F-10 : the emptied-`PATH` child for row 18 could pass for another reason
- **Axe** : Cas d'erreur
- **Source** : `04_plan.md` P-6
- **Description** : an empty `PATH` makes `Git` fail as intended, but the binary might fail earlier for another reason; the criterion asserts the state word and the warning, which pins the intended path.

## Axes sans faille détectée
- Complétude, Cohérence avec le code, Régressions, Sécurité (after F-1, F-4) : RAS beyond the two notes above.

## Recommandation
Proceed to phase 6 (skeleton) once Quentin has answered Q1 to Q4 (defaults hold, recommendations (a)). F-9 goes into the T-6 doc line for ST-36; F-10 needs no change.
