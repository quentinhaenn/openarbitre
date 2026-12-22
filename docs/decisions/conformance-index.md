# The conformance test builds the code index once

- Status: proposed, awaiting the pilot's validation of the revised version
- Read with: `crates/cli/tests/conformance.rs` (frozen, this change authorised), the 10 s limit per call in `crates/cli/tests/support/`

## Problem

Checks 5 and 7 give each call a fresh copy of the store, so most actions that read code built the whole index again: 3.5 to 5.5 s cold, about 0.85 s with an index (measured 2026-12-22). On a busy machine a cold call can reach the 10 s limit, and the test fails without a fault in the product.

## Decision

Checks 5 and 7 build the index once on their base environment. Every copy then takes **its own copy** of that file: no call reads or writes the index of another.

Built from nothing, as before:

| Check | What stays cold | What it can still catch |
|---|---|---|
| 3 and 4 | the first action that reads code | a module that writes outside its own data while the index is built |
| 6, network cut and open | the first action that reads code | a network call while the index is built |
| 7 | `code.map`, on every surface | two surfaces that build the index differently |

The 10 s limit is unchanged.

## Limits

- Check 5 no longer sees a module that needs another one *only while the index is built*.
- Check 7 no longer compares across surfaces how the other readers of the index (`code.impact`, `code.symbol`, `law.compile`, `law.status`, `diff.summarize`) behave without one. In checks 3, 4 and 6 only the first reader, `code.impact`, runs without one, as before.
- `code.*` answers count the files read and those found in the index. Compared copies must therefore start equally warm, which copying the same file guarantees.
- Each call that still builds the index has 10 s: the first one of checks 3 to 6, the one that warms checks 5 and 7, and `code.map` in check 7. The first run after every source file had been touched failed there: the call waited 24 s on the disk for 3 s of work, and passed when run again. There are now a few such calls instead of one for each action that reads code.

## Measured

2026-12-22, machine load 10 to 21: check 5 in 67.0 s, check 7 in 51.9 s, both passed. No run of the old form was made that day in the same conditions, so no gain is claimed.

## Rejected

- Raising the limit: it hides a real slowdown.
- One index shared by all copies: the calls would no longer be independent.
