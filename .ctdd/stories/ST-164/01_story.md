# ST-164: ctdd, an LL(1) grammar with no backtracking

Light cycle (`docs/decisions/light-cycle.md`): size S, zone Full crate but no behaviour change. Source: pilot review of `lang.md` 4.1 (2026-12-11): the EBNF had FIRST/FIRST conflicts; the parser already factored most of them but backtracks in `when` and `given`.

## Need
The grammar in `lang.md` 4.1 and the parser say the same thing, rule for rule, and the parser never goes back.

## Acceptance criteria
- AC-1 `lang.md` 4.1 is left-factored and names the parser function of each rule (done in this story's first commit).
- AC-2 `when` and `given` in `crates/ctdd/src/parse.rs` read the leading path once and decide on the next token: `\created` / `\becomes` (when), `\was` (given), else the expression continues from that path as its first operand (`expr_rest`). No saved index, no reset (`self.i = save` disappears).
- AC-3 Behaviour unchanged: every existing `crates/ctdd` test passes as it is; the one LL(2) point (term then `(`) stays.

## Tasks
**T-1 Factor `when` and `given`**
- Rules: AC-2, AC-3
- Files: `crates/ctdd/src/parse.rs`
- Reuse: `atom`, `operand`, `cmp_op`, `conj`, `disj`, `expr`: add `*_from` variants that start from an operand already read (`atom_from(Operand)`, `conj_from(Expr)`, `disj_from(Expr)`, `expr_from(Expr)`), and have the plain ones call them.

## Tests
No behaviour changes, so no new red test: the 72 existing `crates/ctdd` tests (lexer, parser, canon, sorts, model, check, resolve, trace, spec) are the net. Wrong case to try: drop the `\created` branch of `when`; `both_spike_laws_parse_clean` must fail.
