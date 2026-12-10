# ST-130: plan

Zone Full (`crates/ctdd` is the gate every later check trusts). The owner session writes the skeleton and the red tests of every task in one commit; ONE fresh coder then makes them green without touching a test (`docs/decisions/tests-first-coder.md`). Order T-1, T-2, T-3.

### T-1 Crate and lexer (AC-1, AC-2)
- Files: `Cargo.toml` (member is automatic; `[profile.dev.package.arbitre-ctdd] opt-level = 2` like `arbitre-diff`, for the model checker), `crates/ctdd/Cargo.toml`, `src/lib.rs`, `src/lex.rs`, `src/diag.rs`, `tests/lex.rs`, `Makefile` (`ctdd:` target, `arbitre-ctdd` and `arbitre-codegraph` added to `ALL`), `scripts/lib/graph.py` (`"arbitre-ctdd": frozenset()`, a foundation amendment listed in the PR).
- Reuse: nothing in the repository lexes this syntax; `sha2` as `crates/diff` uses it.
- Types: `Token { kind: Tok, line: u32, col: u32 }`, `Tok { Keyword(Kw), Term(String), Value(String), Literal(Lit), Id(String), Title(String), Builtin(Builtin), Op(Op) }` (`Op`: `= != < <= > >= - : , . ( ) [ ]`), `Kw` the 45 keywords, `Lit { Int(i64), Decimal { units: i64, scale: u8 }, Percent(Decimal), Duration(u64 /*ms*/) }`, `Diagnostic { code: &'static str, line: u32, col: u32, message: String }`.
- RED (`tests/lex.rs`):
  - `a_comment_line_is_dropped_and_lines_still_count`: `"% c\n\\domain x"` gives `[Keyword(Domain)@(2,1), Term("x")@(2,9)]`.
  - `percent_in_a_line_is_a_literal`: `"\\when d > 50%"` gives the literal `Percent` 50 at column 11.
  - `an_unknown_keyword_is_located`: `"\\domain x\n\\then y \\foo"` gives one diagnostic `unknown_keyword` at `(2,9)`.
  - `all_45_keywords_lex`: each keyword of lang 5 written alone gives `Keyword`, counted 45 (list written in the test, not read from the crate).
  - `durations_normalize_to_ms`: `500ms 5s 15min 2h 30d` give `500, 5000, 900000, 7200000, 2592000000`.
  - `two_character_operators`: `a >= b != c <= d` gives `Op(Ge)`, `Op(Ne)`, `Op(Le)` at columns 3, 8, 13.
  - `decimal_keeps_its_scale`: `0.50` gives `{units: 50, scale: 2}`, `0.5` gives `{5, 1}`.
  - `a_title_is_one_line_and_hides_keywords`: `"\"a \\invariant b\""` gives one `Title`; a title with no closing quote on its line gives `title_unclosed` at its opening column.
  - `builtins_are_reserved_words`: `count first length empty` give `Builtin`, `counter` gives `Term`.

### T-2 Parser and tree (AC-3, AC-4)
- Files: `src/ast.rs`, `src/parse.rs`, `tests/parse.rs`, fixtures `tests/laws/pricing.law` (lang 4.2), `chantier.law` and `runs.law` (copies of `spike/`).
- Types: `Law { domain, rigor: Rigor, bound: u32 /*8*/, rules: Vec<Rule> }`, `Rule { id, title, line, kind: RuleKind }`, `RuleKind` one variant per primitive with the fields of `ast.png`, `Binder { q: Quant, var, within: Option<Path> }`, `Allow { path, from, to, more: Vec<Move>, when: Option<Expr> }`, `Move`, `Expr`, `Operand`, `Count { var, within, cond }`.
- RED (`tests/parse.rs`):
  - `pricing_parses_to_seven_rules`: ids `["INV-01","REF-01","POL-01","TR-01","TMP-01","PROP-01","DEG-01"]`, `rigor == Full`, `bound == 8`, no diagnostic.
  - `both_spike_laws_parse_clean`: `chantier.law` gives 8 rules and `TR-01` has 5 allows, the 3rd with one compound move; `runs.law` gives 6 rules; no diagnostic.
  - `a_block_ends_only_at_a_primitive_at_line_start`: a `\refusal` whose `\when` runs over 3 lines, the last starting with `\and`, is one rule.
  - `the_id_prefix_matches_the_primitive`: `\invariant REF-01 "x"` gives `id_prefix` at `(1,12)`.
  - `a_duplicate_id_names_both_lines`: `INV-01` at lines 3 and 7 gives `duplicate_id` at line 7 with message containing `line 3`.
  - `errors_do_not_stop_the_parse`: a file with a broken rule at line 3 and a good rule at line 6 returns the good rule and one diagnostic; two broken rules give two diagnostics, sorted.
  - `bound_header_is_read`: `\domain x\n\bound 12` gives `bound == 12`; no `\bound` gives 8.
  - `bare_bool_path_is_a_condition`: `\when phase.pilot` parses to `Expr::Path`.
  - `instant_minus_instant_parses_once`: `a.at - b.at > 5s` parses; `a - b - c` gives `syntax`.

### T-3 Canonical form and hashes (AC-5)
- Files: `src/canon.rs`, `tests/canon.rs`.
- RED (`tests/canon.rs`):
  - `canonical_text_of_ref_01` (the form printed in the `.spec`, lang 8): the canonical text of pricing `REF-01` is the literal `\refusal REF-01 \when discount > 50% \and profile != Management \reject \with authorization_required` (title gone, one space).
  - `rule_hash_is_the_sha256_of_the_canonical_text`: literal hex for `REF-01`, computed once and written in the test.
  - `format_title_comment_order_change_no_hash`: pricing reformatted (extra spaces, blank lines, comments, a title edited, rules reversed) gives the same `law_hash` and the same seven `rule_hash`.
  - `meaning_changes_the_hash`: `50%` to `51%` changes `REF-01`'s hash and the `law_hash`, and no other rule's hash.
  - `durations_and_decimals_normalize`: `\expires_in 2h` and `\expires_in 120min` give one hash; `0.50` and `0.5` give two.

Checks before push: `cargo fmt --check`, `make crate C=arbitre-ctdd`, `make graph` (new crate). Wrong case to try after green: let a `\` inside a title open a keyword; `a_title_is_one_line_and_hides_keywords` must fail.

Coder: Sonnet. Receives the red commit, this plan, `lang.md` sections 3 to 6.
