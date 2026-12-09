# ST-143: WebAuthn counter

Chantier 5, epic E5-A. No dependency. Crates: `arbitre-core` (`Authenticator`), `arbitre-cli` (`serve`).

## Need
A cloned authenticator or a replayed assertion passes: the signature is checked (`serve/webauthn.rs:111-135`) but the 4-byte counter of the authenticator data (offset 33) is never read, and `Authenticator` (`core/src/presence.rs:104-110`) has no field to remember it. The test at `webauthn.rs:335` states "counter zero or seven" both verify.

## Verdict
Confirmed. Nuance: platform authenticators (Touch ID, iCloud passkeys) report 0 on every assertion, so the rule is the WebAuthn one: if the stored and the new counter are both 0 the check is skipped; otherwise the new one must be strictly greater.

## Acceptance criteria
- AC-1 A verified assertion with a counter not above a non-zero stored one is refused `proof_invalid`, and consumes its challenge (as every refusal does).
- AC-2 Stored 0 and new 0 passes and stores 0; stored 0 and new 7 passes and stores 7.
- AC-3 A legacy authenticator record without `sign_count` reads as 0.
- AC-4 The counter is stored after a proof that passed every check.

## Contract change (thawed until v2)
`Authenticator` gains `sign_count: u32`; record field `sign_count` (text), absent reads 0. `verify_assertion` returns the counter with the key.

## Tasks
T-1 field, T-2 check, T-3 persist. See `04_plan.md`.

## Out of scope
Attestation formats other than ES256; credential backup flags.
