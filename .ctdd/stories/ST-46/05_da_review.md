# Devil's Advocate review: ST-46, React interface

Phase 5 applied by hand: the `devil-advocate` skill returned instructions only; its 7 axes and severities were followed. Code read: `crates/cli/src/serve/{routes,gate,expose}.rs`, `crates/web/src/*.rs` (Leptos), `scripts/ci.sh`, `scripts/ci.d/*`, `.github/workflows/ci.yml`. One iteration, one revision (the cycle in this story is written while PR 1 is built, so the review also read that code).

## Iteration 1: PASSE AVEC RÉSERVES

### [MAJEUR] F-1: "committed build = sources" may differ between the Mac and the CI runner
- **Axe**: Cas d'erreur. **Source**: AC-9, `03_archi.md` CI. **Tâche**: T-9.
- **Description**: the check rebuilds in CI (Linux) and compares to files built on a Mac. Vite 8 and Tailwind 4 use native binaries per platform; the plan assumes identical output and pins only Node.
- **Preuve**: nothing in the plan says what happens when the first CI run shows a diff.
- **Resolution**: kept as an open arbitration (A-2): the check is written strict; if the first CI run differs, the platform cause is fixed or the build is made in CI and committed from there. Recorded, not solved here.

### [MAJEUR] F-2: a second click while a prompt is open replaces it
- **Axe**: Edge cases, Sécurité. **Source**: RG-5, `store.tsx` `askTouch`/`askConfirm`. **Tâche**: T-3.
- **Description**: `act` stores one pending prompt; a second click on Authorize while the production confirmation is open overwrites it and orphans the first promise (seen in the browser check: the typed text was lost).
- **Resolution (applied)**: one pilot action at a time in the store (`alone`).

### [MAJEUR] F-3: PR 1 alone greys parts that are real (Today, Sessions, Knowledge)
- **Axe**: Complétude. **Source**: AC-1, plan PR split. **Tâche**: T-3, T-5, T-6.
- **Description**: between PR 1 and PR 2 the page claims "Not implemented yet" for screens whose API exists.
- **Resolution**: accepted; the three PRs are one stack, PR 1's body says so. Nothing ships from PR 1 alone.

### [MAJEUR] F-4: one `gesture.show` per request on every change
- **Axe**: Over/Under-engineering. **Source**: `store.tsx` `loadCards`. **Tâche**: T-3.
- **Description**: with 200 requests each change of the store triggers 200 reads.
- **Resolution**: accepted with a `ponytail:` comment naming the ceiling (about 200) and the upgrade (a batch read); the frame sizes the list for about 200.

### [MINEUR] F-5: pull request link built from an agent-supplied locator
- **Axe**: Sécurité. **Source**: `Panel.tsx` `prOf`. The pattern accepted any non-space text before `#`.
- **Resolution (applied)**: `owner/repo` of word characters, dot and dash only; the host stays github.com, link has `noopener noreferrer`.

### [MINEUR] F-6: the Radix dialog injected a `<style>` that the CSP blocked
- **Axe**: Régressions. **Source**: `expose.rs` CSP, browser console. **Resolution (applied)**: native `<dialog>`; Radix dropped (two dependencies fewer).

## Axes sans faille détectée
- Cohérence: RAS, the module split mirrors the Leptos one and the contract is the catalogue.
- Sécurité (pilot): RAS, the gate is server side (`gate.rs`) and the page cannot skip it; a forged `seen` fingerprint is refused by the server.
- Régressions (server): RAS until T-8; the only Rust change is the CSP string and the removal of a crate nothing else depends on (to verify in T-8).

## Recommandation
Revision applied for F-2, F-5, F-6; F-1 to F-4 recorded. No iteration 2.
