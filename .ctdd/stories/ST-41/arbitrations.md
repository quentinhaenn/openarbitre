# Arbitrations for Quentin: ST-41 (phases 1 to 5 done, phase 6 waits)

The plan holds the recommended option of each entry; a different answer is cheap to apply before phase 6.

## A-1 : Where do `confirm` and `correct` live?
- **Question**: the frame lists them among the surfaces of RG-35.7 (ST-41 "Couvre" RG-35.1 to 35.7) but assigns RG-35.14 to ST-42 (35.8 to 35.14).
- **Options**: (a) ST-42 (needs freshness and fingerprints compared at read); (b) ST-41 (adds attest-again, correct = assert + withdraw + `derived_from`, and the user-attested alert).
- **Recommendation**: (a). Here, an assertion stays one write; `classify`, withdraw and restore are enough for sessions to start sharing. Cost of (b): about +60 min and rules that only make sense with "to recheck".

## A-2 : What do results say about the states ST-42 computes?
- **Question**: `to recheck`, `contradicted`, `confirmed` are exposed by RG-35.6 but computed by ST-42.
- **Options**: (a) report `not_evaluated`, refuse state filters (`memory_state_unavailable`); (b) hide the fields until ST-42.
- **Recommendation**: (a): never "up to date" when not computable (RG-35.13), and the field exists so agents' code does not change at ST-42.

## A-3 : Declare `tbox-entry`, `tbox-version`, `compatible` formats now?
- **Question**: the plan line says they are declared here (F-4 rule: single-consumer formats live in their consumer's story). Their only consumer is ST-42.
- **Options**: (a) base vocabulary v1 as a built-in constant now, the three formats in ST-42; (b) declare and freeze them now.
- **Recommendation**: (a) (YAGNI; a format frozen before its consumer's specs is the F-4 failure scenario). The ST-42 fiche and the ST-41 plan line get amended in T-8.

## A-4 : Real `Git::fingerprints` in ST-41 (it is a stub tagged "ST-42")
- **Question**: attestations are immutable and must carry fingerprints from the first write, else every knowledge of ST-41 is "to recheck" forever once ST-42 arrives.
- **Options**: (a) implement it now in `arbitre-sources` (T-2, M, 60 min); (b) record attestations without fingerprints until ST-42 (data loss on all early knowledge).
- **Recommendation**: (a).

## A-5 : Withdraw/restore and memory edges: own records or core amendment?
- **Question** (DA F-1): core stored status `deleted` is final, only the creator or the pilot can change status, and core edges accept only `blocks` between work items. The frame's wording (stored status, "arêtes typées du socle") does not work with the frozen core.
- **Options**: (a) own records: `withdrawn` field in `arbitre/knowledge`, edges in `arbitre/knowledge-edge`, core untouched; (b) amend core (non-final deletion for knowledge, free edge names between knowledge, any-author rule): an ST-A1-style amendment that stops the other lanes.
- **Recommendation**: (a). INV-167 ("actif ou supprimé") and INV-177 hold in spirit (traced, never erased, exportable); the wording of INV-167 is amended in T-8.

## Minor points (grouped, defaults taken)
- Statement limit 2,000 characters (D-2); stored kind names in English, French as display (D-1).
- `verified` is false for every session until ST-38a; true only for the pilot (D-3).
- Terms of 1 to 2 characters answered by a scan of the partition (D-6); dangling `concerns` edges allowed after withdrawing an individual, marked (D-7).
- "Caller's copy" = repository of the current directory when it is one of the project's repos; for an MCP server this may not be the session's copy (DA F-6): revision and fingerprints are then absent, never wrong.
- The search port gets a `partition` argument (frozen when ST-41 merges), unlike the frame's signature (archi 3).
- Crate-edge CI row for `arbitre-memory` is a `ci-change` PR needing your label (R-6).
- Row 3 of the frame matrix ("search of another project from a launched session") needs RG-26.7 (ST-42/ST-38a): not tested here, explicit scope only.
- Display-time threshold (AC-5.2) is measured in T-7 on your Mac, no timing assertion in CI.

## Quentin's answers (2026-12-06)

All recommendations accepted: A-1 (a), A-2 (a), A-3 (a), A-4 (a), A-5 (a); minor points: defaults taken.
- A-4, granularity: fingerprints stay per file. A change anywhere in a cited file marks every knowledge citing it "to recheck". Accepted as a known ceiling: mark it with a `ponytail:` comment at the fingerprint call. A finer mechanism (line range, symbol) is to design later, once ST-42 shows how noisy file granularity is (backlog).
- A-5: withdrawal is reversible by design (restore), which is the point: a knowledge withdrawn by mistake is restored with its attestations and edges.
