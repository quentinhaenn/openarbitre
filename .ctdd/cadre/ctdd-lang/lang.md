---
title: "C-TDD contract language: .law and .spec"
subtitle: "Chantier 4, the C-TDD compiler. v1, after two spikes, 2026-12-10. Nothing implemented."
geometry: "a4paper, margin=18mm"
mainfont: "Helvetica Neue"
monofont: "Menlo"
fontsize: 10pt
---

# 1. Scope

This document fixes the contract language of C-TDD: what a human writes (`.law`), what the compiler writes (`.spec`), how a law is bound to code, and what the compiler and the verifier check. Source: the pilot's brief "Moteur de Contrats C-TDD (Spec-NL / Spec-DSL)" (Gemini, 2026-12-05), amended by the pilot decisions below. Section 11 lists what stays open.

## 1.1 Pilot decisions (2026-12-10; L-9 to L-14 after the outside review, L-15 to L-22 after the spikes)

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
| L-9 | One law per domain (`laws/<domain>.law`), durable; a story changes it and its plan tasks cite law ids. |
| L-10 | Only new stories use `.law`; past stories do not migrate. `US` stays in `01_story.md`; `CASE-` becomes `\example`. |
| L-11 | Minimum activations by `\rigor`: `Full` 10, `Std` 3, `Gen` 1; revisited after the first real domain. |
| L-12 | `\policy` actors are ordinary values resolved by name (for arbitre, the core `Principal`); the parser fixes no actor list. |
| L-13 | The `.law` is locked from the skeleton lock to the end of the coder's run; a coder that finds it wrong reports `blocked`, which reopens the plan. |
| L-14 | No arithmetic in v1: a computation is a called term resolved to code. The one exception is `instant - instant` (L-20). |
| L-15 | Ordered collections: `\forall x \in path`, `\exists x \in path`, position `\precedes`, built-in `count` and `first` (spike F-1). |
| L-16 | Model checking explores lists up to 8 elements by default; a domain sets its own with `\bound <n>`, at least 1. The cap of 10^6 reached states stays. |
| L-17 | No alias between a law word and a code name: when they differ, one is renamed. The `missing` names the compiler lists are the blast radius (spike F-2). Names we do not own (dependencies, stored keys, external APIs) give their name to the law. |
| L-18 | A bare `bool` path is a condition (`\when phase.pilot`) (spike F-3). |
| L-19 | Built-ins known to the compiler, never resolved: `length`, `empty`, `count`, `first` (spikes F-1, F-4). A value resolves to an enum variant only; stringly code becomes an enum in its domain's story (spike F-5). |
| L-20 | A sort `instant`; `instant - instant` gives a `duration` (spike G-3). |
| L-21 | A deadline is a `duration` literal or term after `\within`, `\expires_in`, `\after`, `\cooldown`, or an `instant` term after `\at` (spike G-2; `\at` added 2026-12-10: in this repository durations and instants are both integers of milliseconds, so the code could not tell them apart). `\then` states what holds after the deadline, stored or computed (G-1). |
| L-22 | Deadline boundaries: `\after t` is strictly after `t`; `\within t`, `\expires_in t` and `\cooldown t` include `t` (spike G-4). |
| L-23 | A transition move may change several paths in one step: `\allow` takes several moves joined by `\and`, one of which may be `\forall x \in list \when cond : x.path \becomes Value`. A `\transition` may bind its element (`\forall phase \in work_item.phases`), and `\initial` is a condition on that element (written for the phase cycle, `spike/chantier.law`). |
| L-24 | Boundary examples are handed to the test by the runtime: the test loops over `law::examples(id)`; each example read is counted; an example never read gives `VACUOUS`. |
| L-25 | A rule id is unique in the project, across every law: tags, runtime calls, story tasks and `.spec` use it bare (`REF-04`). The compiler reads every `laws/*.law` and refuses an id defined twice (`duplicate_id`, naming both files). |

## 1.2 Kept from the brief

No loop, no recursion, quantifiers over finite domains, no IEEE float. Admission rule: a primitive exists only if the engine gives it a distinct attack strategy or verdict. Anti-vacuity is mandatory. Canonical AST hash: formatting and comments never drift; a changed rule invalidates its `.spec` entry (`spec_drift`).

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

`arbitre law compile` reads `.law` and the code index, writes `.spec`, reports static diagnostics. `arbitre law verify` runs the tagged tests and gives one verdict per obligation. The skeleton submit seals the red tests and the law (section 10); there is no separate command. The `.spec` is committed so that a reviewer, human or agent, reads one stable normalized text and sees a law change in the diff.

# 3. Lexical rules

- A file is a sequence of lines. A line whose first character is `%` is a comment. Elsewhere `%` is the percent sign (`50%`).
- A **keyword** is `\` followed by letters and `_`. The lexicon is closed (section 5): an unknown keyword is a compile error (`unknown_keyword`, with its span).
- A **primitive keyword** opens a block; the block runs until the next primitive keyword at the start of a line, or the end of the file. Line breaks and indentation inside a block are free.
- A **term** is a lowercase word with `_` (`discount`, `cost_price`): a domain notion.
- A **value** is a capitalized word (`Signed`, `Pilot`, `Production`): a member of an enumeration.
- A **literal** is a number with an optional unit: `12`, `1.50`, `50%`, `500ms`, `5s`, `15min`, `2h`, `30d`.
- An **id** follows the primitive: `INV-01`, `REF-01`, `POL-01`, `TR-01`, `TMP-01`, `PROP-01`, `DEG-01`. The prefix is fixed by the primitive; ids are unique in the project (L-25).
- A **title** is a double-quoted string after the id, on the id's line, with no `"` inside; it is documentation, outside the hash.
- **Block end, precisely.** The lexer reads line by line. A comment line is dropped before anything else: it never ends a block and never shows in a span. A title is the only string and cannot cross a line, so a `\` inside a title is text, never a keyword. Every token keeps its `(line, column)` span in the source file, comments included in the count, so an error points at the line the human sees.

# 4. Grammar

## 4.1 EBNF

The grammar is LL(1), left-factored so that each rule maps to one function of `crates/ctdd/src/parse.rs` (named in the comments) and one token of lookahead picks every branch. One exception, marked `LL(2)`: a term followed by `(` is a call. No rule is left-recursive; `disj` and `conj` are loops.

```ebnf
file        = header , { primitive } ;
header      = "\domain" , Name , [ "\rigor" , ( "Full" | "Std" | "Gen" ) ] , [ "\bound" , Int ] ;

primitive   = invariant | refusal | policy | transition | temporal | property | degraded ;  (* kind *)
invariant   = "\invariant"  , Id , Title , binder , { binder } , [ except ] , ensure ;
refusal     = "\refusal"    , Id , Title , { binder } , when , "\reject" , "\with" , term ;
policy      = "\policy"     , Id , Title , { grant | forbid_act } ;               (* acts *)
transition  = "\transition" , Id , Title , [ binder ] , [ "\initial" , expr ] , { allow | forbid_tr } ;
temporal    = "\temporal"   , Id , Title , when , deadline , [ "\unless" , expr ] , "\then" , path , "\becomes" , Value ;
property    = "\property"   , Id , Title , binder , { binder } , given , ensure ;
degraded    = "\degraded"   , Id , Title , "\when" , term , outage , ensure ;

binder      = ( "\forall" | "\exists" | "\unique" ) , term , [ "\in" , path ] ;  (* binder *)
except      = ( "\except" | "\unless" ) , expr ;
ensure      = "\ensure" , expr ;

(* when, given: read the leading path once, then the next token decides *)
when        = "\when" , ( path , when_tail | cond_start ) ;                         (* when *)
when_tail   = "\created" | "\becomes" , Value | expr_rest ;
given       = "\given" , ( path , given_tail | cond_start ) ;                       (* given *)
given_tail  = "\was" , Value | expr_rest ;

grant       = "\only" , Value , "\may" , term , call_args , [ "\when" , expr ] ;
forbid_act  = "\forbid" , Value , "\from" , term , call_args ;
allow       = "\allow" , path , Value , "\becomes" , Value , { "\and" , move } , [ "\when" , expr ] ;  (* tr_item *)
move        = "\forall" , term , "\in" , path , [ "\when" , expr ] , ":" , path , "\becomes" , Value
            | path , "\becomes" , Value ;                                           (* mv *)
forbid_tr   = "\forbid" , path , forbid_kind , [ "\given" , path , "\was" , Value ] ;
forbid_kind = "\becomes" , Value | "\changes" ;
deadline    = ( "\within" | "\expires_in" | "\after" | "\cooldown" ) , ( Duration | path )
            | "\at" , path ;                                                        (* deadline *)
outage      = "\unavailable" | "\times_out" | "\full" ;

(* expressions *)
expr        = disj , [ "\implies" , disj ] ;                                         (* expr *)
disj        = conj , { "\or" , conj } ;                                             (* disj *)
conj        = unary , { "\and" , unary } ;                                          (* conj *)
unary       = "\not" , atom | atom ;                                                (* unary *)
atom        = "(" , expr , ")"
            | operand , [ cmp_op , operand ] ;          (* atom: with no cmp_op, the operand must be a path or a call *)
cmp_op      = "=" | "!=" | "<" | "<=" | ">" | ">=" | "\in" | "\precedes" ;
operand     = term , term_tail                                                       (* operand *)
            | Value | Literal | set
            | "count" , "(" , term , "\in" , path , [ ":" , expr ] , ")"
            | ( "first" | "length" | "empty" ) , call_args ;
term_tail   = call_args                                                              (* LL(2): term then "(" *)
            | { "." , term } , [ "-" , path ] ;                                      (* a path; "-": instants only *)
call_args   = "(" , [ operand , { "," , operand } ] , ")" ;
set         = "[" , operand , { "," , operand } , "]" ;
path        = term , { "." , term } ;

(* cond_start: an expression that does not start with a bare path; expr_rest: the
   rest of an expression whose first operand, a path, is already read *)
```

`expr_rest` continues `atom` with the path already read as its first operand (an optional `-` path, then an optional `cmp_op` operand), then the `\and`, `\or` and `\implies` loops. Built-in functions are their own tokens (lang 5), so they never clash with a call. In an `\allow`, a `\and` before the final `\when` always starts a move: the guard comes last.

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

The law knows eight value sorts; each term gets one by inference, never by declaration. Three more kinds carry no value: `entity` (a path head that only has fields, `quote`), `text` (an argument of `length` or `empty`, `note`) `numeric` (two paths ordered with no literal, `quote.final_price >= quote.cost_price`: some number) and `from_code` (two paths tested for equality with no other evidence, `final_price = catalogue_price`: one shared sort). The code fixes `numeric` and `from_code` in pass 4, where both sides must resolve to compatible types.

| Sort | Literals | Inferred from |
|---|---|---|
| `int` | `12` | comparison with an integer literal |
| `decimal` | `1.50` (fixed precision: the most digits seen) | comparison with a decimal literal |
| `percent` | `50%` | comparison with a percent literal |
| `duration` | `500ms`, `2h`, `30d` | deadline clauses |
| `bool` | none | use as a condition |
| `enum` | capitalized values | comparison with, or `\becomes`, a value |
| `instant` | none | the path after `\at`, or a difference with another instant |
| `list` of a sort | none | a `\in` binder, `count`, `first` |

The members of an enumeration are the values the law mentions for that term (closed world). No sort is ever declared, so pass 2 raises no `sort_unknown`: what the law alone cannot type is typed by the code; a term used with two sorts is an error (`sort_conflict`). Comparisons across sorts are refused, except `int` with `decimal`.

## 4.4 Semantics in one line each

`\except` and `\unless` remove cases from a rule: they are a guard, not an exception to an absolute. A path through a bound variable names an element of its list: `p.state`, `q.state`, `x.state` with `p, q, x \in work_item.phases`, and `phase.state` under the transition's binder, are all `work_item.phases[].state`, one sort and one variable per element. A compound `\allow` (L-23) is one step; two of its moves writing the same element is an error (`move_collision`): its moves apply together, guards read the state before the step. `\initial` holds for each element bound by the transition's binder; the initial states are every state, within the bound, where it holds. `\allow` is closed-world: a transition that no `\allow` names is forbidden; `\forbid` in a transition is a second, explicit statement, checked for contradiction with the `\allow`s. `\only ... \may` is fail-closed: an actor not named may not act. Deadline boundaries (L-22): `\after t` holds strictly after `t`; `\within t`, `\expires_in t` and `\cooldown t` include `t`. A deadline counts from the `\when` event; an `\at` deadline is absolute. `\then` states what holds once the deadline passed, whether the code stores it or computes it at read time. `x \precedes y` holds when both are in the same list and `x` comes first. `count(x \in list : cond)` is the number of elements meeting `cond`; `first(list)`, `length(text or list)` and `empty(text or list)` are the other built-ins (L-19). `\was` reads the state before the action, `\becomes` the state after, `\changes` means after differs from before.

**No arithmetic in v1.** An expression compares operands or calls a term; it never adds or multiplies. A computation the law needs is a called term (`price(request, stock_a)`) resolved to code. So `decimal` needs no arithmetic rule: two decimals compare exactly, both scaled to the larger precision. Pilot decision L-14.

# 5. Closed lexicon

| Class | Keywords |
|---|---|
| Header (3) | `\domain`, `\rigor`, `\bound` |
| Primitives (7) | `\invariant`, `\refusal`, `\policy`, `\transition`, `\temporal`, `\property`, `\degraded` |
| Scope (5) | `\forall`, `\exists`, `\unique`, `\except`, `\unless` |
| Conditions (3) | `\given`, `\when`, `\initial` |
| Logic (6) | `\and`, `\or`, `\not`, `\implies`, `\in`, `\precedes` |
| Rights (4) | `\only`, `\may`, `\forbid`, `\from` |
| Time (5) | `\within`, `\expires_in`, `\after`, `\cooldown`, `\at` |
| States and effects (9) | `\allow`, `\was`, `\becomes`, `\changes`, `\created`, `\then`, `\ensure`, `\reject`, `\with` |
| Outages (3) | `\unavailable`, `\times_out`, `\full` |

45 keywords, plus four built-in functions (`count`, `first`, `length`, `empty`) that are ordinary words the compiler reserves. Against the brief: `\then` and `\created` join the lexicon (they were used, not listed); `\before` leaves it (`\within` covers it); `\allow`, `\initial`, `\times_out`, `\full`, `\bound`, `\precedes`, `\at` are added for closed-world transitions and fault kinds; `\accessible` and `\archived` are not keywords (they are values: `Archived`).

# 6. AST and canonical hash

![AST](ast.png)

The parser yields one `Law` with its `Rule`s; each rule keeps the span of every node for diagnostics. The **canonical form** of a rule is its AST printed in a fixed order: keywords in grammar order, one space between tokens, literals normalized (`2h` and `120min` give `7200000ms`; `0.50` keeps its precision), the title and comments left out. `rule_hash = sha256(canonical form)`; `law_hash = sha256` of the sorted rule hashes. Reformatting, reordering rules or editing a title changes no hash.

# 7. Binding to code

## 7.1 Names

Each term and each called term (`price(...)`, `authorize(...)`) is resolved by name in the codegraph index of the repositories the domain names: `quote` finds a type `Quote`, `final_price` a field or method `final_price`, `price` a function `price`. Matching is the case conversion of the term, nothing fuzzier, and there is no alias (L-17): a word that does not match is renamed on one side. Built-ins are never resolved (L-19). Results: `exact` (one symbol), `ambiguous` (several: an error that lists them), `missing` (none: an error; before the skeleton phase it is a warning, since the code does not exist yet). An enumeration's members are checked against the variants of the resolved enum: a member missing on either side is an error (`enum_mismatch`).

## 7.2 Checks and activation

A check is a test whose lead comment carries the rule id (L-25): `// CTDD: INV-01`. codegraph already reads these tags for `RG-` ids (`crates/codegraph/src/rust/symbols.rs`); the prefix list widens to the seven primitives. Inside the test, the runtime marks each case where the rule's guard held:

```rust
use anvil_ctdd::rt::{self, when};

// CTDD: REF-01
#[test]
fn discount_above_half_is_refused() {
    for case in cases() {
        let guard = case.discount > pct(50) && case.profile != Management;
        if when("REF-01", rt::case(&case), guard) {
            assert_eq!(price(&case), Err(AuthorizationRequired));
        }
    }
}
```

`rt::examples(id)` hands the test the rule's boundary examples read from the `.spec`; each example the test reads with `get` is counted (L-24). `rt::when(id, case, guard)` returns `guard`; it writes one `call` line, and one `hit` line with the case key when `guard` holds, into `target/law-hits/`. `rt::case(&input)` builds the key from the debug form of the input given to the production code (first 16 hex characters of its sha256), and nothing else builds one: ten runs on the same input are one case (ST-209). The key is stable across processes, not across toolchains. A test can still forge keys through its choice of input: the review checks that the case is the production input and the guard the rule's own. An input that the rule does not read makes no new case: a refusal that ignores the clock is one case at any time of day. For a `\transition`, a case is one state and event, or one pair of states, whether the move is allowed or refused. A simulator is an existing fake port; the runtime adds nothing there.

## 7.3 Another language

A backend is two things: a codegraph extractor (it exists for TypeScript) and a runtime `when(id, case, guard)` that writes the same lines. The compiler, the sorts, the model checker and the `.spec` are language-free.

# 8. The generated `.spec`

One file per domain, deterministic (sorted, no time stamps), same lexical family as `.law` so one reader reads both:

```text
\spec pricing \rigor Full \law_hash 9f2c...
\rule REF-01 \hash 41aa...
\canonical \refusal REF-01 \when discount > 50% \and profile != Management \reject \with authorization_required
\sort discount percent ; profile enum [Employee, Management, Pilot]
\resolve discount rust:pricing::Quote::discount exact
\resolve authorization_required rust:pricing::Error::AuthorizationRequired exact
\obligation refuse_and_unchanged \min_activations 1
\example out discount = 50%
\example in discount = 51%
\checks rust:pricing::tests::discount_above_half_is_refused
```

`\example` lines are boundary cases computed from the comparisons: the constant and one step on each side that changes the outcome, marked `in` when the guard holds and `out` when it does not; a literal deadline gives `t - 1ms`, `t`, `t + 1ms`. A deadline given by a path (`\expires_in run.limit`, `\at window.resets_at`) has no value before run time: the `.spec` lists no probe for it, and its check probes around the value it reads (`ponytail:` runtime probes recorded by `law::when` if an unprobed path deadline ever slips through). The other terms of the guard are the test's to fill. They are the brief's "examples and counterexamples at lock": the runtime hands them to the check (`law::examples`, L-24), and an example never read is `VACUOUS`, which catches a check that tests another threshold than the law's.

# 9. Verification

## 9.1 Static, at `compile`

The passes run in a fixed order, each on the output of the one before: (1) lex and parse; (2) sorts, from the law alone; (3) model checking, which needs only sorts; (4) name resolution against the codegraph index; (5) traceability and drift, which need resolution. Passes 1 to 3 need no index: they run on a `.law` with no code yet, and their errors come first. Pass 4 checks the inferred sorts against the resolved symbols (an `enum` term must resolve to an enum, a `percent` or `decimal` to a numeric type).

What is checked: lexicon, grammar, sorts, names (7.1), enum members, unique ids, traceability (every rule has at least one check; every tagged check names an existing rule), drift (a rule whose hash differs from the committed `.spec` is `spec_drift` until compiled again), and model checking (9.3).

## 9.2 Dynamic, at `verify`

The verifier runs the tagged tests and reads the hits. One verdict per obligation:

![Verdicts](verdict.png)

| Verdict | When | Blocks |
|---|---|---|
| `PASS` | all checks ran and are green, distinct cases at least the minimum, every `\example` read | no |
| `FAIL` | a check fails | yes |
| `VACUOUS` | distinct cases under the minimum, or an `\example` never read | yes in `Full`, warning in `Std` and `Gen` |
| `MISSING` | no check, or a check that did not run (ignored, renamed, behind a feature that is off) | yes |
| `DRIFT` | the rule, its checks, its examples, its minimum or the law's `\rigor` are not those of the committed `.spec`; the tests still run | yes |

When several apply, the first of `FAIL`, `MISSING`, `DRIFT`, `VACUOUS` is given. A verdict is served as four separate words (test passed, rule exercised, model checked, proof: none) with the revision it was computed on (commit, clean tree, file hashes of the law and the spec); once that revision is no longer the current one it is `stale`. A package whose checks sit behind a cargo feature lists it under `[package.metadata.law] features`, and `verify` enables it.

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

For each domain, the state is the product of the enum terms that appear in `\transition` and `\temporal` rules; a term reached through `\in` a list is one variable per element, the list having from 0 to `\bound` elements (8 by default, L-16). Only reached states count against the cap: the phase cycle reaches 2n + 1 states for n phases, so 12 phases stay small. A temporal rule adds one boolean variable, *armed*: its `\when` event (`\created`, or a `\becomes` step) arms it; a firing step, possible in any state where it is armed and its `\unless` does not hold, applies the `\then` effect and disarms it; any other step leaves it as it is. Time itself is not modelled: the firing may happen at any point. From the `\initial` states, a breadth-first search follows every `\allow` and every `\then` of a temporal rule. State variables are the full paths: `quote.status` and `go_gesture.status` are two variables, each over the members the law names for it. A guard that is not a comparison of enum paths with values (a call such as `validated_by(Pilot)`, a numeric comparison) is abstracted as unknown: both outcomes are explored. A deadline is an event that may happen in any state where its rule is armed. The exploration thus over-approximates: `unreachable` and `contradiction` are certain; `invariant_broken` comes with its path, which may go through an abstracted guard, and is then reported as a warning that names that guard. Findings: a state never reached (`unreachable`); reached states with no way out, listed in the `.spec` as `\terminal` lines for the reviewer (there is no keyword to declare a final state: a terminal state is a fact to read, not an error); an `\allow` and a `\forbid` on the same move (`contradiction`), an `\invariant` over enum terms false in a reached state (`invariant_broken`, with the path that reaches it). Above 10^6 states the check stops with `state_space_too_large`, never silently. A domain without `\initial` is not explored (warning).

## 9.4 Diagnostics

Every finding has one shape: `{file, range, code, severity, source, message}`. `source` says which pass speaks: `parse`, `sort`, `model`, `resolve`, `trace`, `verdict`, and `precheck` and `lock` for the submit checks. `range` is `{start, end}` in lines and characters, 1-based, `end` included; a point has `end` equal to `start`, a whole-file finding has no range. A name that resolves to nothing has the code `missing`, reads "unresolved name `t`: not in the code", and its range covers exactly the term as written, at its first occurrence in the rule.

`anvil law check` gives the diagnostics and facts of a draft text without writing it anywhere; it evaluates no rule.

# 10. What the C-TDD chantier gets

- **Traceability matrix**: rules by checks, from 9.1; blocking before the pilot's review.
- **`skeleton_lock`**: at the end of the skeleton phase, `lock` records the `body_hash` (codegraph) of every tagged red test in the story's `state.json`; the coder's diff may not change one (the existing guard `git diff --name-only` becomes a hash check, finer than a file).
- **Compiled contract for Decision-Diff**: for a story, the rules it adds or changes (hash diff of the `.spec`) and the symbols they resolve to; Decision-Diff flags a changed symbol whose rule has no changed check.

Crates: `crates/ctdd` (pure; lexer, parser, AST, hash, sorts, resolution against a symbol table given by the caller, model checker, `.spec` printer, verdicts from hit lines), the runtime `law::when` in the same crate behind a `rt` feature, wiring in `crates/cli` (`arbitre law ...`) and in the agents' submit prechecks. The crate depends on no module; codegraph data comes in through a port. It does no I/O: running the tests and reading `target/law-hits/` are the CLI's (`arbitre law verify`), which hands the crate the hit lines. The `rt` runtime runs inside the test process and is the only code that writes a file.

# 11. Open questions

None left from v0: questions 1 to 6 became L-9 to L-14 (section 1.1). Whether the law gains arithmetic is reconsidered after the first real domain.
