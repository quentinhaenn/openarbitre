# The conformance test has two modes: cold, and prepared index

- Status: accepted (pilot, 2026-12-22), on the condition stated in the decision
- Read with: `crates/cli/tests/conformance.rs` (frozen, this change authorised), the 10 s limit per call in `crates/cli/tests/support/`

## Problem

Checks 5 and 7 give each call a fresh copy of the store, so most actions that read code build the whole code index again: 3.5 to 5.5 s, against about 0.85 s with an index (measured 2026-12-22). On a busy machine a call can reach the 10 s limit, and the test fails without a fault in the product. But building from nothing is also what lets these checks see two real faults: a module that needs another one while the index is built (check 5), and a surface that answers differently when there is no index (check 7).

## Decision

One variable, `ANVIL_CONFORMANCE_INDEX`, selects what checks 5 and 7 start from. The tests are the same in both modes.

| Mode | Checks 5 and 7 | When |
|---|---|---|
| `cold`, **the default** | every call builds the index from nothing, as before this change | at a relevant integration validation, and whenever a change can affect how the index is built, the independence of modules or the parity of surfaces |
| `prepared` | the index is built once, then each call gets its own copy of it, except `code.map` in check 7 | routine iterations on anything else |

```
cargo nextest run -p anvil --all-features -E 'binary(conformance)'
ANVIL_CONFORMANCE_INDEX=prepared cargo nextest run -p anvil --all-features -E 'binary(conformance)'
```

**Cold is the default** because the two mistakes do not cost the same: a forgotten variable then costs minutes, never a check that silently saw less. An unknown value fails the test, and each check proves the state it starts from: no index before the start, one after it in prepared mode only.

**Condition of the pilot: only the complete (`cold`) mode is evidence of full conformance.** A prepared run never is, and a report must not present it as such.

**A report names the mode.** Each of the two checks prints it with what it is worth (`conformance check 5: cold index, complete`; `conformance check 5: prepared index, NOT evidence of full conformance`); `.config/nextest.toml` shows it on a pass too. A report that says only "conformance passed" is incomplete.

## What the prepared mode does not see

- Check 5: a module that needs another one only while the index is built.
- Check 7: how the readers of the index other than `code.map` (`code.impact`, `code.symbol`, `law.compile`, `law.status`, `diff.summarize`) differ across surfaces without one. `code.map` is compared without an index in both modes.

Checks 1 to 4 and 6 do not depend on the mode. In 3, 4 and 6, only the first reader of the index, `code.impact`, runs without one, as before.

## Limits

- The cold mode keeps the risk above: a call that reaches 10 s on a busy machine. The answer stays policy C of `AGENTS.md`: diagnose, then run that check again alone. The prepared mode keeps the risk on the few calls that still build the index.
- `code.*` answers count the files read and those found in the index. Compared copies must start equally warm, which copying the same file guarantees.

## Rejected

- Raising the limit: it hides a real slowdown.
- One index shared by all copies: the calls would no longer be independent.
- The prepared index only (the first version of this change): it gave up the two coverages above for good.
- The prepared mode as the default: a run that forgot the variable would look like a full one.
- Two copies of the checks, one per mode: the same code would be kept twice.
