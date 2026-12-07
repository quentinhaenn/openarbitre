# Review: ST-26

## PR 1 (T-1 to T-3: extractor, facts, `diff-eval run`)

Reviewers invoked on the diff: `reviewer` (conformity to specs, plan, architecture, C-TDD) and `ponytail:ponytail-review` (over-engineering). Verdict: **APPROVED with minor items**, none blocking.

### Conformity
- RG-ST26-1 to 7, 10, 11 and INV-ST26-1 to 4, 6, 7, 8: implemented and tested (`tests/extract_cases.rs` cases 1 to 29 and 38, `extract_facts.rs`, `extract_run.rs`). INV-ST26-5 (coverage) and RG-ST26-8, 9, 12 belong to PR 2 and 4. Case 25's `risk` is T-5; only the `config` decision is asserted here.
- Plan: T-1 to T-3 delivered; the module read touches manifests only (no parse of unchanged `.rs`), so the F-10 timing is far below the 10 s line (see PR body: 13 ms at worst over the last 10 merges).
- No new dependency, no `.github/`, `scripts/` or `.arbitre/` path, library part starts no process and reads no file (INV-ST26-7).

### Findings and what was done
- R-1 (minor, spec adaptation): `PublicItem` carries a `module` field and public items are keyed by `(module, kind, path)`, not by file, so a `foo.rs` to `foo/mod.rs` switch decides nothing (case 20). Recorded here; the decision file stays per file.
- R-2 (minor, spec adaptation): a created or removed crate gives one `module` decision; the decisions of its sub-modules are folded into it (archi: "one intent"). A bare `pub` in `src/main.rs` of a lib crate is not API.
- R-3 (minor, addition): an added or deleted `Cargo.toml` that backs no created or removed module (a workspace root) gives `adds|removes configuration <file>` instead of silence.
- R-4 (minor, known ceiling): the residual `config` is dropped when the manifest also has dependency decisions (as specified); a settings change in the same edit is then unreported. Knob (e) of T-6.
- R-5 (minor, known ceiling): the own-file exclusion of a workspace root manifest (`dir = ""`) is satisfied by any created module in the repository.
- Ponytail: lean, no cut worth the churn. `Origin` has one variant on purpose (ST-31 seam); `Coverage` and `Risk` are filled by PR 2.

### Wrong cases tried (mutation suspended)
Each broken once, the named test failed, code restored: `.arbitre/decisions/` let through (case 24); YAML compared without dropping `#` lines (case 22 and the noise property); `run` default `all` (case 35); sort by id only (case 26); baseline module rule on modified files (case 34); `pub(crate)` counted public (case 15 and facts); fn bodies kept in the signature (case 12 and facts); bin-only crate exports (facts, after adding a non-`main.rs` file to the test); comments kept in the signature; residual rule dropped (case 6); dependency change never reported (cases 3, 4); module own files not excluded (cases 18, 19, 8); `>` written `>=` (case 28); sub-modules of a new crate reported (case 8); line number in the id (22 tests incl. INV-ST26-4).
