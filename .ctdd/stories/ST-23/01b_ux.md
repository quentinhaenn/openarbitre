# UX: ST-23 (command line and file; no screen)

Same surfaces as ST-22 (`docs/diff-check.md`, `arbitre diff check`, `--json`). Only the file keys and the violation entries change.

## The file (add-only keys)

```toml
[[invariant]]
name = "no-process-exit"
description = "The check library returns errors; only the command line decides to exit."
from = "rust:arbitre_diff"
never_calls = ["rust:std::process::exit", "rust:std::dbg"]

[[invariant]]
name = "money-is-never-float"
description = "Amounts are `Money`, never a float: rounding errors become real money."
from = "rust:billing"
values_named = ["amount", "price"]
never_typed_as = ["rust:f32", "rust:f64"]
```

A rule key says what is forbidden, in the order of the sentence: `never_imports` (modules), `never_calls` (functions, macros), `never_typed_as` (types; its subject is `values_named`).

## Refusals (same format `<path>:<line>:<column>: <text>`)

- `invariant "a": more than one rule (never_imports, never_calls)`
- `invariant "a": no rule (expected one of: never_imports, never_calls, never_typed_as)`
- `invariant "a": "never_typed_as" needs "values_named"` and the mirror `"values_named" needs "never_typed_as"`
- `invariant "a": "never_calls" entry "rust:unwrap" must name a function from a crate, like "rust:std::process::exit"`
- `invariant "a": "values_named" entry "total_amount" must be one word (letters and digits)`
- unknown field: `… (rules known to this arbitre: never_imports, never_calls, never_typed_as)`

## Report entry (`--json` fields; the human text is the CLI's generic rendering of the value, as in ST-22)

New fields on each violation: `rule` and `found`; `imports` stays, present only for `never_imports`. The block below is illustrative of the content.

```
crates/billing/src/invoice.rs:14:21  money-is-never-float
  Amounts are `Money`, never a float: rounding errors become real money.
  rule never_typed_as: `amount` is rust:f64
crates/diff/src/lib.rs:88:9  no-process-exit
  The check library returns errors; only the command line decides to exit.
  rule never_calls: calls rust:std::process::exit
```

Headline unchanged (`diff check failed: N violations`).
