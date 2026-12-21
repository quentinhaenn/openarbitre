# Scope reduction of 2026-12-21: laws reader and check kept, editor and save postponed

[MVP README](README.md) · Pilot decision of 2026-12-21, recorded in the README log. Sources: ST-205 and ST-213 plans (PR #526, #531), `ST-205/session_breakdown.md` (Table A, the plans' own scale S 1, M 2, L 3), ST-209 plan and `state.json` (PR #510), ST-204 plan (PR #525). Nothing was run.

## 1. The decision

| Area | Decision |
|---|---|
| C.4 laws | Reading plus verification through `law.check`. The full editor and saving (`law.save`) are postponed. |
| Knowledge (C.6) | Only T-1, already delivered (pilot, 2026-12-21); T-2 to T-7 postponed (2.3). |
| Formal engine | No further development until the PDD Kit audit. |
| `law.check` and S-A5 (ST-209, #510) | Keep the minimum for effective verification and an honest display of guarantees (section 4). |

Amendments recorded: S1 (section 3), the frozen item "C.4 laws reader, editor and Bench" and the S-A5 split (README, *In*), rehearsal R4 and R6 needs (section 3.3).

## 2. Kept and postponed, per unit and task id

### 2.1 ST-205 (C.4 reader, #526)

| Task | Disposition |
|---|---|
| T-26, T-21, T-27 (PR F, frame fix) | Kept. ST-204 KN-79 and KN-80 wait for it; the read-only layer 4 uses the restore. |
| T-1 (CodeMirror amendment, pins, supply-chain check) | Kept. The read-only layer 4 editor and the diagnostics glue need it. The pin of `@codemirror/merge` (conflict view) is not installed until the editor returns. |
| T-2, T-3, T-5 (pure model, fixture data and port) | Kept for dialect, placement, facts, verdicts, Bench and the check reducer. The draft lifecycle and the save outcomes (cases, stubs, reducers) are cut from these tasks. |
| T-4, T-6 | Kept. |
| T-7, T-8, T-9, T-11 (editor chunk, Host, byte budget) | Kept (read-only use, lint glue for diagnostics). |
| T-10 (conflict view, `MergeView`) | Postponed. |
| T-12 to T-16, T-16b (place, frame, layers 1 to 4 read-only, evidence, pilot's read-side review) | Kept. The Laws to Knowledge round-trip rule keeps scroll, focus key and layer (PR F); selection and undo history are no longer promised. The stop after PR 3 stays. |
| T-14b (`LawStoreProvider` above the route switch) | Postponed. Its reasons were drafts and the save outcome; neither exists now. |
| T-17, T-18, T-19, T-22 (PR 4, edit side) | Reduced to a **check slice** (still after PR 3 and T-16b): Check control on the read view, check line, diagnostics panel on the exact range, toolbar with Check and Read. Edit mode, discard, leave ask, persistence are postponed. |
| T-20 (save region, receipt, stale list) | Postponed. |
| T-21b (Host hold, seen-at on leave, rail mark) | Postponed. A verdict still reads stale whenever the engine says so (`law.status` v2); only the "Changed since you left" banner (LW-27, LW-76, LW-77) goes. |

Rules the plans tie to the postponed work: LW-20, LW-23, LW-24, LW-27, LW-35, LW-36, LW-73, LW-76 to LW-78, LW-98, LW-99 (the exact list is the ST-205 lead's to cut). The ST-205 lead removes the cut ids from `state.json`, `01_story.md` and `02_specs.md` in its own PR; this note does not edit the plans.

### 2.2 ST-213 (wiring, #531)

| Task | Disposition |
|---|---|
| T-1, T-2, T-3, T-4 (contract diff and measurements, red tests, status v2 and `law.check` port, border review) | Kept. PR 1 now starts after the slim PR 4 and S-A5 PR 1. |
| T-5, T-6, T-7 (`law.save` wiring, unknown-outcome adapter, border review) | Postponed. ST-214 (unknown outcome after a lost response) loses its consumer here and is postponed with them. |
| T-8 (S1 demonstration) | Kept, reduced: S1 steps 3 and 7 (as amended), V1, V9, V10. V2, V3, V13, V14 and the unsaved-draft round trip go. |

### 2.3 Knowledge (ST-204, #525)

**Pilot decision (2026-12-21): Knowledge is limited to T-1, already delivered.** T-2 to T-7 are postponed (11 sessions: T-2 2, T-3 2, T-4a 2, T-4b 1, T-5 1, T-5b 1, T-6 1, T-7 1). Nothing is added (K-2, K-4, enrichment, graph write controls stay deferred as in the README). Reading taken, because Knowledge has no wave 1 in `execution.md` (T-1 is wave 0, T-2 on is wave 2): "wave 1 scope" means the scope of the plans validated so far, unchanged. **If the pilot meant "only what is already delivered (T-1)", say so**: 11 sessions would leave (T-2 2, T-3 2, T-4a 2, T-4b 1, T-5 1, T-5b 1, T-6 1, T-7 1). Savings below count 0 for Knowledge.

### 2.4 Formal engine and S-A5

- **S-A5 PR 1 (ST-209, #510):** finishes the minimum of section 4, then stops.
- **S-A5 PR 2 (ST-209 later plan: bound checks, test lock, `law.save`):** not started. `law.save` (RA-G12, RA-G13) is out by decision. Bound checks, law hashes at plan validation (RA-G5) and the test lock are frozen with the formal engine (**pilot confirmed, 2026-12-21**). The guarantees they carry are explicitly postponed: S1-V4, V5, V11 and AC5, and the `law_changed_since_plan` / `law_locked` gate parts. Until they return, the cycle does not detect a law changed after plan validation; screens must not claim it does.
- No plan exists for PR 2, so its sessions are not counted below.

## 3. S1 amendment

### 3.1 How R4 and S1 are met now

The pilot no longer drafts or saves a law in Anvil. The proposed text is a file written by the `spec-writer` session in its worktree. The pilot reads it in Laws, runs **Check** (`law.check {domain, text, worktree}`, read-only, no presence) and reads the verdict and diagnostics in place. The law reaches the repository through the writer's own commit, not through `law.save`.

| S1 step | Now |
|---|---|
| 1, 2 | Unchanged (Needs you, reading, hallmark with execution revision). |
| 3 | The pilot opens the worktree's proposed text read-only (layer 4) and presses Check: diagnostic `unresolved name link.grace_ends`, line 12, columns 55 to 69, shown on its range; Bench proposed column "not evaluable". There is no UI draft. |
| 4, 5, 6 | Unchanged (Bench provenance, send back, writer adds the `\resolve` in its worktree and resubmits). |
| 7 | **Replaced.** The pilot reloads the worktree's text and presses Check: no diagnostic. No save by the pilot. |
| 8 to 15 | Phases (sheet, DA, skeleton, code, review) and B's decision unchanged. The law-bound parts (law hashes at validation, `law_changed_since_plan`, `law_locked`, test lock) depend on S-A5 PR 2 and are not delivered while it is frozen (2.4). |

### 3.2 Variants and criteria

- Kept: S1-V1, V6, V7, V8, V9, V10 (toolbar with Check and Read), V12.
- Postponed with `law.save`: S1-V2, V3, V13, V14.
- Postponed with S-A5 PR 2 (pilot confirmed): S1-V4, V5, V11, AC5.
- Acceptance criteria: 1 and 2 kept. 3 (save on a changed base) postponed. 4 becomes: the verdict reads stale when the worktree's law differs from the verified one, and `pass` with its head after a verify. 5 depends on the test lock (pending). 6, 7, 8 unchanged.

### 3.3 Rehearsals

R4 needs S-A5 PR 1 and C.4 reading and check (was: S-A5 PR 2 and C.4). R6 runs S1 on the amended steps, without the `law.save` and law-bound gate parts.

### 3.4 Open point for A

Without `law.save`, nothing bumps the next base after a law edit (RA-G12). The writer's commit in its copy must carry the law forward by the existing cycle mechanics; A confirms, in S-A3 or S-A5 PR 2's later plan, which record RA-G5 reads.

## 4. #510 minimum before its pause

State from `state.json` on the branch (13 commits). Done and unchanged: T-1 (case keys, distinct counting), T-2 (verdict records, `stale`, `Drift`, `Missing`, guarantee words, Laws-screen stale guard), T-3a (diagnostic reshape), T-3b (per-term spans, hash pins), T-4 (six `agents` rules exercised). G-1 shows `todo` but #520 is merged: correct the file.

To finish, all of them (PR 1 is then complete and merges; nothing is added):

| Task | What it guarantees | Why `law.check` or the honest display needs it |
|---|---|---|
| T-13 | Contract rows (`law.check {domain, text, worktree?}`, `revision_moved`, `verdict_not_recorded`, `Missing`), glossary (`law_hash` is not the `.spec` `\law_hash`). Signature before merge. | `law.check` is a new action; ST-213 T-1 diffs its sample against it. |
| T-10 | `law.status` v2 facts: per domain `law_hash`, `spec_hash`, `revision {head, clean}`, `explored`; per rule `resolves`, `range`, `checks`, examples with mark. | The reader's rule in words, ranges and hallmarks; `facts.rs` is shared with `check`. |
| T-11 | `law.check`: read-only (tree and store byte-identical, mtime included), unknown domain or worktree refused, diagnostics are an answer, no evaluated value. | The verification itself. |
| T-18 | `\rigor` drift, raised or lowered, blocks every rule as `Drift`. | Without it a verdict could read fresh after the law's rigor changed: a guarantee shown safer than it is. |
| T-15 | Real engine proof: one `missing` diagnostic covering exactly `link.grace_ends`, line 12, columns 55 to 69. | The only end-to-end proof of the range C.4 displays (S1-V1). Needs T-3b, T-11 and ST-201 (merged). |
| T-14 | Instrumented `B0'` verdict: REF-01 `pass`, 14 distinct cases of 10, 3 tests, provenance, two runs identical. | The hallmark of amended S1 step 2. **The one separable item** (2 sessions): dropping it leaves generic display proven by T-1, T-2, T-4 on `agents` but not on F-ATLAS. Kept: R4 runs on F-ATLAS. |
| T-16 | `lang.md`, S1 wording (`unresolved` to `missing`, step 2 at `B0'`), AC5 and AC7 amendments (stop 3). | Wording the UI and the scenario must match. Its S1 edits and this note's banner do not overlap. |
| T-17 | Phase 8 review, local checks, `anvil diff summarize`, PR body. | Mandatory. |

## 5. Recomputed savings

Basis: Table A of `ST-205/session_breakdown.md` (rows already split by the plans' own shares), central figures, no reserve. Cuts follow section 2; a row shared between kept and cut work is counted as kept when in doubt (a lower bound on savings).

| Unit | Planned | Removed (arithmetic) | Kept |
|---|---|---|---|
| ST-205 | 46 | draft lifecycle, edit mode, toolbar 3.75 + T-14b 2 + save and conflict view 5 + T-21b 2 + T-17 render rules (2, keep 0.5 for the check slice) 1.5 + T-22 (2, keep 1) 1 = **15.25** | 30.75 |
| ST-213 | 15 | T-5 to T-7 6 + T-8 (2, keep 1; R15's own figure) 1 = **7** | 8 |
| ST-204 | 11 (T-2 to T-7) | T-2 to T-7 = **11** | T-1 (delivered) |
| S-A5 PR 2, formal engine | no plan | not quantified | |
| **Total** | **72** | 15.25 + 7 + 11 = **33.25** | **38.75** |

Check: 30.75 + 15.25 = 46; 8 + 7 = 15; Laws 38.75 + 22.25 = 61. Laws envelope with the 1 reserve session: 62 - 22.25 = **39.75**; about 36 percent of the Laws 61 is removed (22.25 / 61 = 0.365), not the 60 sessions of all C.4. Knowledge adds 11 removed sessions, for 33.25 in all. For scale: R15 (save wiring only) was 7; R16 (the whole edit side, which also removes the check) was about 37 (25 + 12); the chosen cut sits between them. These sessions are postponed, not abandoned.

## 6. Signed contract rows

**None is affected.** `docs/contract/` holds no `law.check`, `law.save` or `law.status` row: ST-209's rows (T-13) are unwritten and unsigned, and they are kept (section 4). `law.save` (RA-G12, RA-G13, A-C5b, RC-L12) appears only in the frozen framing (`contracts.md`, cadre documents, "defined"), which this decision, recorded in the README log, amends. One signed row mentions it in passing: `docs/contract/ST-208.md` (reopen, `phase_changed` tested with a `law_saved` history entry). It stays valid; the entry kind simply has no producer until `law.save` returns. I did not edit any signed row. If the pilot wants that line reworded, it is a pilot decision.

## 7. Follow-ups (owners)

- C lead: update ST-205 and ST-213 plans, `state.json` and `01_story.md` to this note; tell ST-204, ST-210 and ST-211 that no `LawStoreProvider` will be mounted in `App.tsx` for now.
- A lead: #510 as in section 4, fix `state.json` (G-1), answer 3.4.
- Pilot: confirmed 2026-12-21 (Knowledge limited to T-1; S-A5 PR 2 frozen with its guarantees explicitly postponed).
