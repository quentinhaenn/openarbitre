use anvil_ctdd::lex::{Builtin, Decimal, Kw, Lit, Op, Tok, Token, lex};

fn tok(kind: Tok, line: u32, col: u32) -> Token {
    Token { kind, line, col }
}

fn kinds(src: &str) -> Vec<Tok> {
    let (tokens, diags) = lex(src);
    assert_eq!(diags, vec![], "no diagnostic expected for {src:?}");
    tokens.into_iter().map(|t| t.kind).collect()
}

#[test]
fn a_comment_line_is_dropped_and_lines_still_count() {
    let (tokens, diags) = lex("% c\n\\domain x");
    assert_eq!(diags, vec![]);
    assert_eq!(
        tokens,
        vec![
            tok(Tok::Keyword(Kw::Domain), 2, 1),
            tok(Tok::Term("x".into()), 2, 9)
        ]
    );
}

#[test]
fn percent_in_a_line_is_a_literal() {
    let (tokens, diags) = lex("\\when d > 50%");
    assert_eq!(diags, vec![]);
    assert_eq!(
        tokens[3],
        tok(
            Tok::Literal(Lit::Percent(Decimal {
                units: 50,
                scale: 0
            })),
            1,
            11
        )
    );
    assert_eq!(tokens.len(), 4);
}

#[test]
fn an_unknown_keyword_is_located() {
    let (_, diags) = lex("\\domain x\n\\then y \\foo");
    assert_eq!(diags.len(), 1);
    assert_eq!(
        (diags[0].code, diags[0].line(), diags[0].col()),
        ("unknown_keyword", 2, 9)
    );
}

#[test]
fn all_45_keywords_lex() {
    let words = [
        "domain",
        "rigor",
        "bound",
        "invariant",
        "refusal",
        "policy",
        "transition",
        "temporal",
        "property",
        "degraded",
        "forall",
        "exists",
        "unique",
        "except",
        "unless",
        "given",
        "when",
        "initial",
        "and",
        "or",
        "not",
        "implies",
        "in",
        "precedes",
        "only",
        "may",
        "forbid",
        "from",
        "within",
        "at",
        "expires_in",
        "after",
        "cooldown",
        "allow",
        "was",
        "becomes",
        "changes",
        "created",
        "then",
        "ensure",
        "reject",
        "with",
        "unavailable",
        "times_out",
        "full",
    ];
    assert_eq!(words.len(), 45);
    let mut lexed = 0;
    for w in words {
        let (tokens, diags) = lex(&format!("\\{w}"));
        assert_eq!(diags, vec![], "\\{w}");
        assert_eq!(tokens.len(), 1, "\\{w}");
        assert!(matches!(tokens[0].kind, Tok::Keyword(_)), "\\{w}");
        lexed += 1;
    }
    assert_eq!(lexed, 45);
    assert_eq!(kinds("\\expires_in"), vec![Tok::Keyword(Kw::ExpiresIn)]);
    assert_eq!(kinds("\\times_out"), vec![Tok::Keyword(Kw::TimesOut)]);
}

#[test]
fn durations_normalize_to_ms() {
    let got = kinds("500ms 5s 15min 2h 30d");
    let want: Vec<Tok> = [500, 5_000, 900_000, 7_200_000, 2_592_000_000]
        .into_iter()
        .map(|ms| Tok::Literal(Lit::Duration(ms)))
        .collect();
    assert_eq!(got, want);
}

#[test]
fn two_character_operators() {
    let (tokens, diags) = lex("a >= b != c <= d");
    assert_eq!(diags, vec![]);
    let ops: Vec<(Tok, u32)> = tokens
        .into_iter()
        .filter(|t| matches!(t.kind, Tok::Op(_)))
        .map(|t| (t.kind, t.col))
        .collect();
    assert_eq!(
        ops,
        vec![
            (Tok::Op(Op::Ge), 3),
            (Tok::Op(Op::Ne), 8),
            (Tok::Op(Op::Le), 13)
        ]
    );
}

#[test]
fn decimal_keeps_its_scale() {
    assert_eq!(
        kinds("0.50 0.5"),
        vec![
            Tok::Literal(Lit::Decimal(Decimal {
                units: 50,
                scale: 2
            })),
            Tok::Literal(Lit::Decimal(Decimal { units: 5, scale: 1 })),
        ]
    );
}

#[test]
fn a_title_is_one_line_and_hides_keywords() {
    assert_eq!(
        kinds("\"a \\invariant b\""),
        vec![Tok::Title("a \\invariant b".into())]
    );
    let (_, diags) = lex("\\invariant INV-01 \"abc\n\\forall q");
    assert_eq!(diags.len(), 1);
    assert_eq!(
        (diags[0].code, diags[0].line(), diags[0].col()),
        ("title_unclosed", 1, 19)
    );
}

#[test]
fn builtins_are_reserved_words() {
    assert_eq!(
        kinds("count first length empty counter"),
        vec![
            Tok::Builtin(Builtin::Count),
            Tok::Builtin(Builtin::First),
            Tok::Builtin(Builtin::Length),
            Tok::Builtin(Builtin::Empty),
            Tok::Term("counter".into()),
        ]
    );
}
