# ST-224 plan

One PR. T-1 first (its types are the seam); T-2 and T-3 then run in parallel on disjoint files.

- **T-1 rules** (Std) `crates/agents/src/result.rs` + tests: `State`, `Row`, `step(row, event, by, at)`, the row to write or none, for the table of RG-224-2, text and `where` checks (RG-224-5, 6), order (RG-224-8). Pure, no store. Reuse: `refusal::Refusal`, `chantier::word`, `key::invisible`.
- **T-2 wiring** (Full) `crates/cli/src/wiring/agents_result.rs` + tests: four descriptors, store read and write under the lock `results.lock`, caller and project (RG-224-3, 4). Reuse: `agents_wake.rs` (push resolve) for the shape, `agents_scope::project_of_repo`. `crates/cli/tests/pilot_only/ST-224.txt`. Covers S-1 to S-17.
- **T-3 interface** (Gen) `crates/web/ui/src/results.ts` + tests, `screens/Results.tsx` (card "Ready for you"), the bell of `App.tsx` as a count and a link, sentences of the new refusals, input cases, fixture. The greyed Settings entry stays, reworded: it is about rules, not this. "Result ready" never joins the `Nature` type of ST-226.
- **T-4 who calls** `AGENTS.md`: one line for every session (record what the pilot asks for in the chat, deliver it once usable, with the signed binary only), under the exception of the contract's signature.

Devil's advocate (Opus, 2026-12-22): go with changes; B1 to B4, I1 to I8 and the cuts are folded in the specs, except B1's card change, which the pilot left out of this delivery.

Checks: targeted tests of T-1 and T-2, the affected conformance checks (new actions: namespaces, parity across surfaces), `npm test`, captures at 1440 and 390.
