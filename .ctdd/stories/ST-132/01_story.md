# ST-132: ctdd, binding to code, `.spec` and `arbitre law compile`

Specs: `.ctdd/cadre/ctdd-lang/lang.md` 7.1, 8, 9.1 (passes 4 and 5), 10 (traceability); decisions L-3, L-9, L-10, L-17, L-19, L-25. Epic: `.ctdd/cadre/refonte-4-epics.md` E4.1. Needs ST-130 and ST-131.

## Need
The compiler links each word of a law to the code by name, lists what does not link, checks that every rule has its tests and every story task its rules, and writes the `.spec` a reviewer reads.

## Acceptance criteria
- AC-1 codegraph: a struct symbol carries its field names and an enum its variant names (`members`); `// CTDD:` tags accept the seven law prefixes and the domain-qualified form `<domain>/<id>` (L-25), besides `RG-`. The extractor version is bumped (the cache rebuilds).
- AC-2 Port: `ctdd` reads code through a trait `Symbols` (lookup by name, members of a type, tagged tests); the CLI implements it over the codegraph `Project`; tests use an in-memory fake.
- AC-3 Resolution (7.1, L-17, L-19): by case conversion only. A path head resolves to a type (`quote` to `Quote`); a path tail to a field or a method of that type; a called term to a function or method; a `\reject \with` term to a constant (`AUTHORIZATION_REQUIRED`) or an enum variant (`AuthorizationRequired`); a value to a variant of the enum its path resolved to. Results `exact`, `ambiguous` (an error listing every candidate) or `missing` (an error; a warning when the caller says the code is not written yet). Built-ins are never resolved. Sort check against code: an `enum` path must resolve to an enum and its members to its variants both ways (`enum_mismatch`); a `bool` path to `bool`; a numeric sort to a number type.
- AC-4 Traceability (9.1): every rule has at least one tagged test (`no_check`, an error from the skeleton phase on, a warning before); every tag names a rule of its domain (`unknown_rule_tag`). The story sheet's tasks cite law ids (`- Rules: chantier/REF-04`); every rule new or changed against the base `.spec` is cited by a task (`rule_not_planned`); every cited id exists (`unknown_rule`). Task parsing moves from `crates/agents/src/sheet.rs` into `ctdd` (moved, not copied).
- AC-5 Drift: a rule whose hash differs from the committed `.spec` is `spec_drift` until compiled again.
- AC-6 `.spec` printer (8): deterministic, sorted, no time stamp; per rule its canonical text, sorts, resolutions, obligation and minimum activations (`Full` 10, `Std` 3, `Gen` 1), boundary examples, checks; per domain the exploration (`\explored`, `\terminal`). Boundary examples: each comparison of a path with a literal gives the literal and one step on each side that changes the outcome (int 1, decimal one unit of its scale, percent 1%, duration 1 ms), marked `in` (the guard holds) or `out`.
- AC-7 `arbitre law compile` reads every `laws/*.law` of the repository, prints diagnostics, writes `laws/<domain>.spec`; `--check` writes nothing and fails on any error or drift. The agents `sheet` precheck uses the moved task parser with law ids.

## Out of scope
Running tests and verdicts (ST-133); lock and contract (ST-163). Several repositories per domain: one repository (the one holding `laws/`), `ponytail:` until a domain spans two.
