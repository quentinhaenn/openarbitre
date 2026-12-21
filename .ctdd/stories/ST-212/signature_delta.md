# ST-212 — Amendment lines changed since 1a05a0ec (for signature)

Double condition (pilot, after Codex read 1c6c5c96). Only these lines changed; everything else is as signed in principle.

## 1. `CONTRIBUTING.md` line 105 (frozen API list), mirrored in `amendment.md` line 3

BEFORE:
```
the observer API (`Observer::start(Mode::{Open, Cut})`, `env()`, `take()` returning the `Attempt { host, port }` seen since the last call)
```
AFTER:
```
the observer API (`Observer::start(Mode::{Open, Cut})`, `Observer::start_live()`, `env()`, `take()` returning the `Attempt { host, port }` seen since the last call)
```

## 2. `CONTRIBUTING.md` line 173 ("Network clients", live bullet), mirrored in `amendment.md` line 20

BEFORE:
```
- A test that truly needs an outside host sits behind `ANVIL_LIVE_NETWORK=1` (set by the person running it in the shell, read by the observer from the test process environment and nowhere else, only the exact value `1`; no test sets it to `1`) and carries `#[ignore = "<reason>"]` and a story id; it runs by hand, in no pipeline.
```
AFTER:
```
- A test that truly needs an outside host builds its observer with `Observer::start_live()` and carries `#[ignore = "<reason>"]` and a story id; it runs by hand, in no pipeline. Live forwarding needs both conditions: that explicit constructor in the test code **and** `ANVIL_LIVE_NETWORK=1` (set by the person running it in the shell, read by `start_live()` alone from the test process environment and nowhere else, only the exact value `1`; no test sets it to `1`). Without the variable `start_live()` stubs like open mode; `Observer::start(Mode::Open)` never reads it and stubs even when it is set.
```

## 3. `crates/cli/tests/support/network.rs` line 4 (header), mirrored in `amendment.md` line 37

BEFORE:
```
//! unless `ANVIL_LIVE_NETWORK=1` is set in the test process (hand runs only, ST-212).
```
AFTER:
```
//! unless built by `Observer::start_live()` with `ANVIL_LIVE_NETWORK=1` set (hand runs only, ST-212).
```

## 4. `crates/cli/tests/support/network.rs` line 17 (`Mode::Open` doc), mirrored in `amendment.md` line 42

BEFORE:
```
    /// Record every attempt; forward loopback targets, stub the others (live switch: `ANVIL_LIVE_NETWORK=1`).
```
AFTER:
```
    /// Record every attempt; forward loopback targets, stub the others (never reads `ANVIL_LIVE_NETWORK`).
```

## 5. `crates/cli/tests/support/network.rs` line 43 (new constructor doc), mirrored in `amendment.md` line 46

BEFORE: none.
AFTER:
```
    /// Open mode that also forwards outside targets iff `ANVIL_LIVE_NETWORK` is exactly `1` (hand-run live tests).
```

## 6. `amendment.md` lines 50 and 61 (PR note, caller table)

BEFORE: `... the observer API is unchanged".` / `new tests added (rules 1 to 3, 5, 7, 9, 14)`
AFTER: `... the observer API keeps its signatures and gains `Observer::start_live()`".` / `new tests added (rules 1 to 3, 5, 7, 9, 14, 16, 18); the live self-test uses `start_live()``
