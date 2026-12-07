# Review: ST-25 (phase 8)

## PR 1: harness (T-1 to T-4, T-6)

Run with the `reviewer` skill (conformity to specs RG-ST25-1 to 10, INV-ST25-1 to 6, plan v2) and the `ponytail:ponytail-review` skill (over-engineering), on `git diff origin/main...HEAD`. Verdict: approved after the fix below.

### Fixed
- `--min-recall` and `--min-precision` accepted `+5` (Rust's integer parse takes a leading plus); now digits only (RG-ST25-5, "a bad P is a usage error"). Test row added in `usage_errors_exit_2_and_print_no_table`; wrong case tried: `all` to `any` in the check, the test fails.
- Spec conformity checked rule by rule: every refusal of RG-ST25-1 has a literal test with its position; INV-ST25-1 (order), 2 (unlabelled and violations move nothing), 3 (property over `hit <= den <= 200`), 4 (`prelabel` rewrites only the violations region, byte-exact), 5 (grep below), 6 (a refused set prints no table) are each pinned by a test that fails on a mutation (listed in the PR body).
- Over-engineering: nothing to delete; one binary file, no new dependency, no trait, `Category` serves gold and prediction. `net: 0 lines`.

### Open
- Plan wording: INV-ST25-5 greps `clone|fetch` in `src/`; that matches `.clone()` everywhere. The check run is on the git subcommand strings (`"clone"`, `"fetch"`, `"push"`, `"pull"`, `"ls-remote"`), empty outside `src/bin/`.
- `status` prints "1 cases" and "pre-filled on 1 cases" (no plural form); cosmetic, left for a later pass.
- When `changed` is missing or malformed, every decision file is also reported as "not in changed": noisy, not wrong.
- `with_violations` finds its markers by exact line: a case file saved with CRLF line endings is a tool error (exit 3, named), not a silent rewrite.
- `repo` of a case is passed to `git clone -- <repo>`; git's own default (`protocol.ext.allow = never`) forbids command-running transports. The set is committed and reviewed, so no extra check.
- The guide's three worked examples are real commits of this repository (`93f4f5c`, `a0cd952`, `96caed3`); the history has no pure typo or formatting pull request, so `cosmetic = true` has no worked example.
- Dry reading of the guide (plan T-6 completion), done with PR 2 on two pull requests outside the set, from title and file list only. tokio #8818 "enable wasm32-wasip3 support" (`ci.yml`, `tokio/Cargo.toml`, a test): `config` on `ci.yml`; the `Cargo.toml` change had no rule (guide gap, fixed: no dependency touched means `config`); the test follows. lemmy #6797 "Make sure the deleted community tags come in last" (two sources, a `Cargo.toml`, `Cargo.lock`): inside-function behaviour, so no decision, but a case with no decision could only be `cosmetic = true` and the guide said "formatting" (gap, fixed: the flag means "no structural decision"); the `Cargo.toml` needs a look at the link. Noted, not scored.
