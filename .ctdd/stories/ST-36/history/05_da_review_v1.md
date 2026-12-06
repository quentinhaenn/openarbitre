# Devil's Advocate review: ST-36 (iteration 1, plan v1 and specs v1)

## Verdict
**BLOQUÉ.** One blocking contradiction in the specs (the first window can never open) and four major gaps; the rest of the plan holds.

## Findings

### [BLOQUANT] F-1 : The challenge route needs an open window, so a window can never open
- **Axe** : Cohérence
- **Source** : `02_specs.md` RG-ST36-4.5, last bullet ("Challenge request … it needs an open window") against RG-ST36-3.1 and US-3/AC-3.1, AC-3.2, AC-3.7.
- **Tâche(s)** : T-4, T-5
- **Description** : the one route that hands out the challenge for purposes `open` and `enrol` is stated to need an open window. Opening is what the challenge is for; the first enrolment happens with no window and no authenticator.
- **Preuve** : with a closed window, `challenge(open)` is refused, so `open` has no challenge to verify; scenario 1 of the US-3 matrix cannot run.

### [MAJEUR] F-2 : The planned tests cannot inject the clock and the lock reader
- **Axe** : Cohérence, Edge cases
- **Source** : plan T-4, T-5 ("tests in `crates/cli/tests/serve_presence.rs`", "`serve_go.rs`"); codebase: `crates/cli` is a binary crate, `tests/serve.rs` spawns the process; ST-35 injects test doubles only in-crate (`CallFn`, `Ctx`).
- **Tâche(s)** : T-4, T-5, T-6
- **Description** : scenarios that need a manual clock (window expiry, 30.0 s boundary, 60 s old display) and a simulated lock cannot be written from `tests/` against a spawned binary. The plan names a "`--port 0` test hook" that does not exist.
- **Preuve** : `grep "Ctx {" crates/cli` finds no integration test building a server context; `tests/serve.rs` spawns the binary.

### [MAJEUR] F-3 : The window is checked before a slow forge read, not after
- **Axe** : Sécurité, Cas d'erreur
- **Source** : RG-ST36-4.1 (step 2 then step 6 then 7), RG-ST36-4.3 ("bounded by the port's own time limit"), RG-ST36-3.2 (lock closes within 2 s).
- **Tâche(s)** : T-5
- **Description** : the window is read at step 2; the forge read at step 6 may last many seconds; the screen can lock or the window expire meanwhile, and the action then runs on a window that was closed. The 2 s lock guarantee is void for the go.
- **Preuve** : nothing in the gate re-reads the window after step 6.

### [MAJEUR] F-4 : "Abandoned after 10 s" contradicts "one refresh in flight"
- **Axe** : Cohérence, Cas d'erreur
- **Source** : RG-ST36-1.2 ("abandoned" and "at most one in flight"); plan T-6 ("detached and abandoned; a flag keeps a second one from starting").
- **Tâche(s)** : T-6
- **Description** : an abandoned run still occupies the flag, so a run hung on `gh` stops all later reads for good; the one-minute criterion then fails and nothing but an age on screen tells why. If the flag is released, two runs overlap.
- **Preuve** : RG-ST36-1.3 relies on a read at most every 30 s.

### [MAJEUR] F-5 : `modified_at` has no definition in the contract the production delay depends on
- **Axe** : Complétude
- **Source** : RG-ST36-4.4, D-9; ST-33 fields (`deposited_at` only); ST-44 redeposit (rewrites fields, no stated timestamp).
- **Tâche(s)** : T-5
- **Description** : "30 s since the gesture last changed" needs a timestamp that moves when the content moves. No lane-A field is named for it; `deposited_at` may not be rewritten on redeposit, and any write to the extension (an authorization, a stale marker) would reset a naive "last write".
- **Preuve** : `crates/cli/src/wiring/agents.rs` writes `deposited_at` from the clock at first deposit; ST-44 specs D-10 name no timestamp for the refreeze.

### [MINEUR] F-6 : Unauthenticated enrolment while none is enrolled, and a forged `Origin` header, are accepted but not written down
- **Axe** : Sécurité
- **Source** : RG-ST36-3.4, RG-ST36-5.1; threat model (global rules).
- **Description** : a local process can set headers and enrol first, or drive the pilot route while a window is open. The threat model accepts it; the specs' risk list does not say so.

### [MINEUR] F-7 : How the sync server drives the async `Forge::read` is not stated
- **Axe** : Cohérence
- **Source** : `crates/core/src/ports.rs` (`LocalBoxFuture`), `arbitre_pilot.rs` (`block_on`), RG-ST36-4.3.
- **Description** : the gate must block on a local future from a worker thread, with the time limit coming from ST-34's adapter; neither is written in the plan.

## Axes sans faille détectée
- Complétude (US-1 to US-6 each have rules, matrices and tasks) : RAS apart from F-5.
- Régressions : RAS beyond the `Ctx` growth (in-crate only) and the message of the generic seam (tests assert the id `presence_required`, not the text).
- Over/Under-engineering : RAS; the simplifications of the plan hold.

## Recommandation
Return to the Planner and the Specifier: F-1 and F-2 to F-5 before the skeleton; F-6, F-7 stated.
