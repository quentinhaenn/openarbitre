---
title: "C-TDD contract language: .law and .spec"
subtitle: "Chantier 4, the C-TDD compiler. Draft v0 for the pilot, 2026-12-10. Nothing implemented."
geometry: "a4paper, margin=18mm"
mainfont: "Helvetica Neue"
monofont: "Menlo"
fontsize: 10pt
---

# 1. Scope

This document fixes the contract language of C-TDD: what a human writes (`.law`), what the compiler writes (`.spec`), how a law is bound to code, and what the compiler and the verifier check. Source: the pilot's brief "Moteur de Contrats C-TDD (Spec-NL / Spec-DSL)" (Gemini, 2026-12-05), amended by the pilot decisions below. Section 11 lists what stays open.

## 1.1 Pilot decisions (2026-12-10)

| # | Decision |
|---|---|
| L-1 | Two files. `.law` is written by a human and holds business law only, no machine type. `.spec` is **generated** by the compiler, never maintained by hand or by an agent; it is made for an agent to read and check. |
| L-2 | The full language from the start: the 7 primitives of the brief. Amending a grammar later costs more than specifying it whole now. |
| L-3 | Glossary, simulators and checks live **in the code**: a check is a test tagged with a law id, a simulator is a fake port of the crate, a term resolves to a symbol by name through codegraph. |
| L-4 | Verification: every rule is an obligation covered by tests that can fail, with an activation counter (anti-vacuity). On top, an exhaustive state exploration (model checking, in-house) for `\transition` and `\temporal` over finite domains. |
| L-5 | Syntax: simplified LaTeX, no braces. Closed lexicon. A primitive ends where the next primitive starts; no indentation rule. `%` is a comment only at the start of a line. |
| L-6 | `\property` blocks like every primitive: a counterexample is `FAIL`. |
| L-7 | `.law` in English first; translations later if needed. |
| L-8 | Minimal native sorts (section 4.3): the meaning of a law never depends on the target language. A language backend only resolves names and finds tagged tests. |

## 1.2 Kept from the brief

No loop, no recursion, quantifiers over finite domains, no IEEE float. Admission rule: a primitive exists only if the engine gives it a distinct attack strategy or verdict. Anti-vacuity is mandatory. Canonical AST hash: formatting and comments never drift; a changed rule invalidates its `.spec` entry (`SPEC_DRIFT`).

## 1.3 Out of scope (v1)

WYSIWYG editor, PlantUML projection of a law, LLM-generated documentation, translations, the TypeScript backend (the design allows it, section 7.3; Rust first).

# 2. Files and flow

![Files and flow](flow.png)

| File | Written by | Committed | Holds |
|---|---|---|---|
| `laws/<domain>.law` | human (pilot, PO) | yes | the business law of one domain |
| `laws/<domain>.spec` | compiler only | yes | normalized law, sorts, name resolution, obligations, boundary examples, hashes |
| tests tagged `// CTDD: <id>` | story session (red), coder (green) | yes | the checks |
| `target/law-hits/*.jsonl` | the runtime during tests | no | activation counts of one run |

`arbitre law compile` reads `.law` and the code index, writes `.spec`, reports static diagnostics. `arbitre law verify` runs the tagged tests and gives one verdict per obligation. `arbitre law lock` seals the red tests at the end of the skeleton phase. The `.spec` is committed so that a reviewer, human or agent, reads one stable normalized text and sees a law change in the diff.

# 3. Lexical rules

- A file is a sequence of lines. A line whose first character is `%` is a comment. Elsewhere `%` is the percent sign (`50%`).
- A **keyword** is `\` followed by letters and `_`. The lexicon is closed (section 5): an unknown keyword is a compile error (`unknown_keyword`, with its span).
- A **primitive keyword** opens a block; the block runs until the next primitive keyword at the start of a line, or the end of the file. Line breaks and indentation inside a block are free.
- A **term** is a lowercase word with `_` (`discount`, `cost_price`): a domain notion.
- A **value** is a capitalized word (`Signed`, `Pilot`, `Production`): a member of an enumeration.
- A **literal** is a number with an optional unit: `12`, `1.50`, `50%`, `2h`, `30d`, `500ms`.
- An **id** follows the primitive: `INV-01`, `REF-01`, `POL-01`, `TR-01`, `TMP-01`, `PROP-01`, `DEG-01`. The prefix is fixed by the primitive; ids are unique in a domain.
- A **title** is a double-quoted string after the id, on the id's line, with no `"` inside; it is documentation, outside the hash.
- **Block end, precisely.** The lexer reads line by line. A comment line is dropped before anything else: it never ends a block and never shows in a span. A title is the only string and cannot cross a line, so a `\` inside a title is text, never a keyword. Every token keeps its `(line, column)` span in the source file, comments included in the count, so an error points at the line the human sees.

# 4. Grammar

## 4.1 EBNF

```ebnf
file        = header , { primitive } ;
header      = "\domain" , Name , [ "\rigor" , ( "Full" | "Std" | "Gen" ) ] ;

primitive   = invariant | refusal | policy | transition | temporal | property | degraded ;
invariant   = "\invariant"  , Id , Title , scope , [ except ] , ensure ;
refusal     = "\refusal"    , Id , Title , [ scope ] , when , reject ;
policy      = "\policy"     , Id , Title , { grant | forbid_act } ;
transition  = "\transition" , Id , Title , [ "\initial" , path , "=" , Value ]
                                         , { allow | forbid_tr } ;
temporal    = "\temporal"   , Id , Title , when , deadline , [ unless ] , "\then" , effect ;
property    = "\property"   , Id , Title , scope , given , ensure ;
degraded    = "\degraded"   , Id , Title , "\when" , term , outage , ensure ;

scope       = ( "\forall" | "\exists" | "\unique" ) , term ;
except      = ( "\except" | "\unless" ) , expr ;
when        = "\when" , ( expr | event ) ;
given       = "\given" , ( expr | path , "\was" , Value ) ;
ensure      = "\ensure" , expr ;
reject      = "\reject" , "\with" , term ;
grant       = "\only" , Value , "\may" , call , [ when ] ;
forbid_act  = "\forbid" , Value , "\from" , call ;
allow       = "\allow"  , path , Value , "\becomes" , Value , [ when ] ;
forbid_tr   = "\forbid" , ( path , "\becomes" , Value | path , "\changes" ) ,
              [ "\given" , path , "\was" , Value ] ;
deadline    = ( "\within" | "\expires_in" | "\after" | "\cooldown" ) , Duration ;
unless      = "\unless" , expr ;
effect      = path , "\becomes" , Value ;
event       = path , ( "\created" | "\becomes" , Value ) ;
outage      = "\unavailable" | "\times_out" | "\full" ;

expr        = disj ;
disj        = conj , { "\or" , conj } ;
conj        = unary , { "\and" , unary } ;
unary       = [ "\not" ] , ( cmp | "(" , expr , ")" | call ) ;
cmp         = operand , ( "=" | "!=" | "<" | "<=" | ">" | ">=" | "\in" ) , operand
            | operand , "\implies" , operand ;
operand     = path | Value | Literal | call | set ;
set         = "[" , operand , { "," , operand } , "]" ;
call        = term , "(" , [ operand , { "," , operand } ] , ")" ;
path        = term , { "." , term } ;
```

## 4.2 Example

```text
\domain pricing
\rigor Full

\invariant INV-01 "Margin floor"
\forall quote
\except profile = Employee
\ensure quote.final_price >= quote.cost_price

\refusal REF-01 "No discount above half without management"
\when discount > 50% \and profile != Management
\reject \with authorization_required

\policy POL-01 "Pilot rules production"
\only Pilot \may authorize(go_gesture) \when target = Production
\forbid Agent \from edit(ci_zones)

\transition TR-01 "A signed quote is frozen"
\initial quote.status = Draft
\allow quote.status Draft \becomes Sent
\allow quote.status Sent \becomes Signed
\forbid quote.final_price \changes \given quote.status \was Signed

\temporal TMP-01 "An authorization request expires"
\when go_gesture \created
\expires_in 2h \unless validated_by(Pilot)
\then go_gesture.status \becomes Expired

\property PROP-01 "Scarcity raises the price"
\forall request
\given stock_a < stock_b
\ensure price(request, stock_a) >= price(request, stock_b)

\degraded DEG-01 "Stock service down"
\when stock_service \unavailable
\ensure final_price = catalogue_price \and auto_discount = 0%
```

## 4.3 Sorts

The law knows six sorts; each term gets one by inference, never by declaration.

| Sort | Literals | Inferred from |
|---|---|---|
| `int` | `12` | comparison with an integer literal |
| `decimal` | `1.50` (fixed precision: the most digits seen) | comparison with a decimal literal |
| `percent` | `50%` | comparison with a percent literal |
| `duration` | `500ms`, `2h`, `30d` | deadline clauses |
| `bool` | none | use as a condition |
| `enum` | capitalized values | comparison with, or `\becomes`, a value |

The members of an enumeration are the values the law mentions for that term (closed world). A term whose sort cannot be inferred is an error (`sort_unknown`); a term used with two sorts is an error (`sort_conflict`). Comparisons across sorts are refused, except `int` with `decimal`.

## 4.4 Semantics in one line each

`\except` and `\unless` remove cases from a rule: they are a guard, not an exception to an absolute. `\allow` is closed-world: a transition that no `\allow` names is forbidden; `\forbid` in a transition is a second, explicit statement, checked for contradiction with the `\allow`s. `\only ... \may` is fail-closed: an actor not named may not act. `\was` reads the state before the action, `\becomes` the state after, `\changes` means after differs from before.

**No arithmetic in v1.** An expression compares operands or calls a term; it never adds or multiplies. A computation the law needs is a called term (`price(request, stock_a)`) resolved to code. So `decimal` needs no arithmetic rule: two decimals compare exactly, both scaled to the larger precision. Whether the law should gain `+ - * /` is open (section 11).

# 5. Closed lexicon

| Class | Keywords |
|---|---|
| Header (2) | `\domain`, `\rigor` |
| Primitives (7) | `\invariant`, `\refusal`, `\policy`, `\transition`, `\temporal`, `\property`, `\degraded` |
| Scope (5) | `\forall`, `\exists`, `\unique`, `\except`, `\unless` |
| Conditions (3) | `\given`, `\when`, `\initial` |
| Logic (5) | `\and`, `\or`, `\not`, `\implies`, `\in` |
| Rights (4) | `\only`, `\may`, `\forbid`, `\from` |
| Time (4) | `\within`, `\expires_in`, `\after`, `\cooldown` |
| States and effects (9) | `\allow`, `\was`, `\becomes`, `\changes`, `\created`, `\then`, `\ensure`, `\reject`, `\with` |
| Outages (3) | `\unavailable`, `\times_out`, `\full` |

42 keywords. Against the brief: `\then` and `\created` join the lexicon (they were used, not listed); `\before` leaves it (`\within` covers it); `\allow`, `\initial`, `\times_out`, `\full` are added for closed-world transitions and fault kinds; `\accessible` and `\archived` are not keywords (they are values: `Archived`).

# 6. AST and canonical hash

![AST](ast.png)

The parser yields one `Law` with its `Rule`s; each rule keeps the span of every node for diagnostics. The **canonical form** of a rule is its AST printed in a fixed order: keywords in grammar order, one space between tokens, literals normalized (`2h` and `120min` give `7200000ms`; `0.50` keeps its precision), the title and comments left out. `rule_hash = sha256(canonical form)`; `law_hash = sha256` of the sorted rule hashes. Reformatting, reordering rules or editing a title changes no hash.

# 7. Binding to code

## 7.1 Names

Each term and each called term (`price(...)`, `authorize(...)`) is resolved by name in the codegraph index of the repositories the domain names: `quote` finds a type `Quote`, `final_price` a field or method `final_price`, `price` a function `price`. Matching is the case conversion of the term, nothing fuzzier. Results: `exact` (one symbol), `ambiguous` (several: an error that lists them), `missing` (none: an error; before the skeleton phase it is a warning, since the code does not exist yet). An enumeration's members are checked against the variants of the resolved enum: a member missing on either side is an error (`enum_mismatch`).

## 7.2 Checks and activation

A check is a test whose lead comment carries the id: `// CTDD: INV-01`. codegraph already reads these tags for `RG-` ids (`crates/codegraph/src/rust/symbols.rs`); the prefix list widens to the seven primitives. Inside the test, the runtime marks each case where the rule's guard held:

```rust
// CTDD: REF-01
#[test]
fn discount_above_half_is_refused() {
    for case in cases() {
        if law::when("REF-01", case.discount > pct(50) && case.profile != Management) {
            assert_eq!(price(&case), Err(AuthorizationRequired));
        }
    }
}
```

`law::when(id, guard)` returns `guard` and counts it (calls and activations) into `target/law-hits/`. A simulator is an existing fake port; the runtime adds nothing there.

## 7.3 Another language

A backend is two things: a codegraph extractor (it exists for TypeScript) and a runtime `when(id, guard)` that writes the same JSON lines. The compiler, the sorts, the model checker and the `.spec` are language-free.

# 8. The generated `.spec`

One file per domain, deterministic (sorted, no time stamps), same lexical family as `.law` so one reader reads both:

```text
\spec pricing \law_hash 9f2c...
\rule REF-01 \hash 41aa...
\canonical \when discount > 50% \and profile != Management \reject \with authorization_required
\sort discount percent ; profile enum [Employee, Management, Pilot]
\resolve discount rust:pricing::Quote::discount exact
\resolve authorization_required rust:pricing::Error::AuthorizationRequired exact
\obligation refuse_and_unchanged \min_activations 1
\example accept discount = 50% , profile = Employee
\example reject discount = 51% , profile = Employee
\checks rust:pricing::tests::discount_above_half_is_refused
```

`\example` lines are boundary cases computed from the comparisons (each constant, one step on each side). They are the brief's "examples and counterexamples at lock": a check must be run at least once on each, which catches a check that tests another threshold than the law's.

# 9. Verification

## 9.1 Static, at `compile`

The passes run in a fixed order, each on the output of the one before: (1) lex and parse; (2) sorts, from the law alone; (3) model checking, which needs only sorts; (4) name resolution against the codegraph index; (5) traceability and drift, which need resolution. Passes 1 to 3 need no index: they run on a `.law` with no code yet, and their errors come first. Pass 4 checks the inferred sorts against the resolved symbols (an `enum` term must resolve to an enum, a `percent` or `decimal` to a numeric type).

What is checked: lexicon, grammar, sorts, names (7.1), enum members, unique ids, traceability (every rule has at least one check; every tagged check names an existing rule), drift (a rule whose hash differs from the committed `.spec` is `SPEC_DRIFT` until compiled again), and model checking (9.3).

## 9.2 Dynamic, at `verify`

The verifier runs the tagged tests and reads the hits. One verdict per obligation:

![Verdicts](verdict.png)

| Verdict | When | Blocks |
|---|---|---|
| `PASS` | all checks green, activations at least the minimum, every `\example` hit | no |
| `FAIL` | a check fails | yes |
| `VACUOUS` | activations under the minimum, or an `\example` never hit | yes in `Full`, warning in `Std` and `Gen` |
| `MISSING` | no check | yes |
| `DRIFT` | the law changed since the `.spec` | yes |

Attack strategy by primitive (what the generated obligation demands of the checks):

| Primitive | Obligation |
|---|---|
| `\invariant` | holds on generated inputs, outside the `\except` cases |
| `\refusal` | the named refusal, and state unchanged (store read before and after) |
| `\policy` | the full actor by action matrix: allowed pairs succeed, every other pair is refused with no effect |
| `\transition` | each allowed transition succeeds, a sample of forbidden ones is refused |
| `\temporal` | simulated clock probed at `t - 1ms`, `t`, `t + 1ms` around each deadline |
| `\property` | holds on generated pairs satisfying `\given` |
| `\degraded` | with the port failing in the named way, the fallback holds |

## 9.3 Model checking, at `compile`

For each domain, the state is the product of the enum terms that appear in `\transition` and `\temporal` rules. From the `\initial` states, a breadth-first search follows every `\allow` and every `\then` of a temporal rule. State variables are the full paths: `quote.status` and `go_gesture.status` are two variables, each over the members the law names for it. A guard that is not a comparison of enum paths with values (a call such as `validated_by(Pilot)`, a numeric comparison) is abstracted as unknown: both outcomes are explored. A deadline is an event that may happen in any state where its rule is armed. The exploration thus over-approximates: `unreachable` and `contradiction` are certain; `invariant_broken` comes with its path, which may go through an abstracted guard, and is then reported as a warning that names that guard. Findings: a state never reached (`unreachable`); reached states with no way out, listed in the `.spec` as `\terminal` lines for the reviewer (there is no keyword to declare a final state: a terminal state is a fact to read, not an error); an `\allow` and a `\forbid` on the same move (`contradiction`), an `\invariant` over enum terms false in a reached state (`invariant_broken`, with the path that reaches it). Above 10^6 states the check stops with `state_space_too_large`, never silently. A domain without `\initial` is not explored (warning).

# 10. What the C-TDD chantier gets

- **Traceability matrix**: rules by checks, from 9.1; blocking before the pilot's review.
- **`skeleton_lock`**: at the end of the skeleton phase, `lock` records the `body_hash` (codegraph) of every tagged red test in the story's `state.json`; the coder's diff may not change one (the existing guard `git diff --name-only` becomes a hash check, finer than a file).
- **Compiled contract for Decision-Diff**: for a story, the rules it adds or changes (hash diff of the `.spec`) and the symbols they resolve to; Decision-Diff flags a changed symbol whose rule has no changed check.

Crates: `crates/ctdd` (pure; lexer, parser, AST, hash, sorts, resolution against a symbol table given by the caller, model checker, `.spec` printer, verdicts from hit lines), the runtime `law::when` in the same crate behind a `rt` feature, wiring in `crates/cli` (`arbitre law ...`) and in the agents' submit prechecks. The crate depends on no module; codegraph data comes in through a port. It does no I/O: running the tests and reading `target/law-hits/` are the CLI's (`arbitre law verify`), which hands the crate the hit lines. The `rt` runtime runs inside the test process and is the only code that writes a file.

# 11. Open questions

1. **Law per domain or per story?** This draft puts laws per domain (`laws/<domain>.law`), durable, and a story changes them; the story's plan tasks then cite law ids (`Rules: INV-01`), as `01_story.md` cites `RG-` ids today. The other way: one `.law` per story folder, simpler to start, but the law of a domain ends up scattered across stories.
2. **What becomes of `RG-`, `CASE-`, `US`?** A `RG-` is one of the seven primitives once written in law form; `CASE-` becomes `\example`; `US` stays in `01_story.md` (a need, not a law). Do old stories migrate, or only new ones?
3. **Minimum activations**: 1 by default, set per domain by `\rigor`? (Proposal: `Full` 10, `Std` 3, `Gen` 1.)
4. **`\policy` actors**: the values `Pilot`, `Agent`, ... resolve to the core `Principal` of chantier 1. Fixed list or any enum?
5. **Lock on the law**: once the skeleton is locked, may the coder's session change the `.law`? (Proposal: no; a `.law` change reopens the plan.)
6. **Arithmetic in the law** (4.4): none in v1, computations are called terms. Add `+ - * /` on `int`, `decimal`, `percent`, `duration`, with an exact rounding rule?

Outside review of v0 (2026-12-10): agrees with proposals 1 (per domain), 2 (new stories only, no migration of past ones), 3 (graduated by `\rigor`), 5 (law locked; the coder reports `blocked`), and for 4 prefers names resolved through a registry rather than fixed in the parser.
