# ST-159: sandbox preview

Chantier 6, epic E6-E. Pilot notes tagged "Besoin" and the precision that follows: a second `serve` on another port with a copied or fake store and Google writes cut, driven by an AGENT in a browser through scripted journeys (setup, triage, forecast, calendar sync, Gantt), bugs and frictions reported to the inbox with screenshots, the pilot validating only the result; Touch ID simulated (pilot decision), accepted only on a store marked sandbox at creation, refused on any other. Full cycle: it touches presence (authorization) and the serve. Needs chantier 5 (serve, presence routes) merged first.

## Verdicts
| Claim | Verdict | Evidence |
|---|---|---|
| no way to run the app on throwaway data | confirmed | `arbitre serve` takes the real store (`ARBITRE_STORE`); no marker or mode exists (a search for `sandbox` in `crates/` finds none) |
| simulated presence is safe only if tied to creation | design | a flag at serve start could be passed against the real store; a marker written once at creation of a new store, never added to an existing one, makes the mistake impossible by construction |
| Google writes must be cut | confirmed needed | `plan.blocks.apply` and `arbitre.calendar.connect` reach `oauth2.googleapis.com` and `www.googleapis.com` (`conformance.rs` `ALLOWED`) |
| an agent can drive the browser | by environment | browser skills exist in the harness; journeys are plain files so any driver reads them |

## Rules
**RG-159-1 Marked at creation.** `arbitre sandbox init --store <dir> [--copy-from <store>]` creates a NEW store directory containing a `sandbox` marker; with `--copy-from` the source is copied byte for byte first and never opened for writing. A target that already exists and is non-empty is refused `store_not_empty`. No command adds the marker to an existing store.
**RG-159-2 Simulated presence.** `POST /api/presence/open-simulated` opens the window only when the store has the marker; otherwise `sandbox_only` and no byte changes. The secret and window behave as a real window (same header), so the UI code path under test is the real one.
**RG-159-3 Google cut.** In a sandbox store `arbitre.calendar.connect`, `plan.blocks.apply` and `prs.account.connect` answer `sandbox_no_write` before any network call; reads of the copied data work.
**RG-159-4 Journeys.** `docs/journeys/<name>.toml` with `screen`, `steps` (text), `expect` (text) for `setup`, `triage`, `forecast`, `calendar-sync`, `gantt`; an agent session runs one per call and reports a friction with `arbitre inbox add` (screenshot path in the text). The runner is a brief, not code.
**INV-159-1** The real store's bytes are identical before and after any sandbox command (tests compare).

## Acceptance criteria
AC-1 the Rust tests; AC-2 the five journey files parse; AC-3 an agent run on a copied store produces at least one inbox note on a seeded defect (manual, pilot).

## Out of scope
A fake data generator beyond `--copy-from` (a fixture store is a follow-up); running journeys in CI (chantier 7 may add one later).
