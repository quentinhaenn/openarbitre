# ST-130: ctdd crate, extract the story contract

Chantier 4, epic E4.1 (compiler). Audit 4.1, Design C pass 0.

## Need
Today the story dossier is read by `crates/agents/src/sheet.rs` with one regex-like pass that knows `RG-<n>-<m>` and `T-n` only. `INV-*`, `CASE-*`, `DA-*` and the task attributes the router and the lock need (`Files`, `Symbols`, `Nature`, `PR`) are not extracted. One pure crate, `crates/ctdd`, becomes the only reader of the dossier text.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 4.1.1 `02_specs.md` may omit RG/INV without blocking | confirmed for INV, partly false for RG | `crates/agents/src/precheck.rs:27-36` refuses an RG in no task (`rule_not_planned`) but only reads `01_story.md`; `sheet.rs:35` knows `**RG-` only, no INV (no `INV` in `sheet.rs`) |
| 4.1.2 plan may not cover all RG/INV | partly false | same `rule_not_planned` for RG; INV and CASE never checked (see ST-131) |
| 4.1.3 `03_architecture.md` and `zones.toml` not compiled | confirmed | nothing in `crates/agents`, `crates/diff` reads `03_*.md`; `zones.toml` read only by `crates/diff/src/zones.rs:53` (see ST-133) |
| 4.1.4 skeleton to code black hole | confirmed | `precheck.rs:105-151` sees added lines only (`Changed.added`), never removed or edited ones (see ST-132) |
| 4.1.5 keys not scoped, symlinks not canonicalised | keys confirmed; symlinks false | `agents_chantier.rs:45,363` `CAT="chantier"`, key = bare name (see ST-134); `agents_progress.rs:312-330` `plain_dir` uses `symlink_metadata` on `.ctdd`, `stories`, the story dir, `regular()` on files. `agents_story_docs.rs` does not exist: the file is `agents_phase_docs.rs` |

## Rules
**RG-130-1 Item syntax.** A line that starts with `**RG-<story>-<m>`, `**INV-<story>-<m>`, `**CASE-<story>-<m>` or `**DA-<story>-<m>` defines that item, at that 1-based line. Ids of another story, indented lines and ids inside prose are not definitions.

**RG-130-2 Task syntax.** `**T-<n> title** (PR <p>)` opens a task. Its bullets: `- Covers:` (alias `- Rules:`), `- Files:`, `- Symbols:`, `- Nature:` (`mechanical` or `design`, default `design`), `- Reuse:`. `pr` is the number in `(PR <p>)`, absent when missing.

**RG-130-3 Total and strict.** `extract` never panics, returns every item in line order, refuses a duplicate id and an unknown `Nature` with the line of the fault.

**INV-130-1 Pure.** The crate has no dependency, no I/O, no clock. Text in, `Contract` out.

## Acceptance criteria
- AC-1 `arbitre_ctdd::extract(text, "130")` returns the typed `Contract` of RG-130-1..3.
- AC-2 `crates/agents` no longer owns a parser: `sheet.rs` is deleted and `precheck_sheet` calls `ctdd::extract` with the same findings as before (existing precheck tests stay green unchanged).
- AC-3 `make crate C=arbitre-ctdd` and `make agents` are green.

## Tasks
T-1 skeleton and types, T-2 extraction, T-3 move `sheet.rs` callers.

## Out of scope
Trace checks (ST-131), seals (ST-132), the compiled contract (ST-133), any file read: the caller passes text.

## Dependencies
None. Foundation amendment: a new pure crate (Cargo workspace member `crates/ctdd`, picked up by `members = ["crates/*"]`); `Makefile` gets target `ctdd`.
