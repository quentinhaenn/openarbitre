# UX — ST-22: `arbitre diff check`, import boundaries

Input: `01_story.md` and its arbitrations of 2026-11-06. Constraints taken as given: the ST-03 exit-code table and result document (RG-ST03-2.1, 2.2, 3.1), the generic human rendering (RG-ST03-2.3), ST-04's "module not enabled" message, the frozen contract of `CONTRIBUTING.md`.

## 1. The constraint that shapes everything

The CLI has **one** human renderer, `arbitre_core::render`, fed by the action's `Value` and nothing else (RG-ST03-2.3). It prints one `path: leaf` line per leaf, keys in **alphabetical** order, list items repeating the path with **no separator**, and an empty list prints **nothing**. A failure goes to standard error as `error: <message>` followed by the rendering of its `data`. Seen live today:

```
$ arbitre module list
modules.enabled: false
modules.id: fake-a
modules.enabled: false
modules.id: fake-b
```

ST-22 owns `arbitre-diff` and `wiring/diff.rs` only, so it cannot change the renderer. **The human output of `diff check` is designed through key names**: they decide the order of the lines, and they are the only labels the reader sees. Rules used below:

- each list item starts with a key that sorts first in it (`at`), so a repeated `violations.at:` marks a new item;
- a location is one `file:line:column` string: the form compilers print, that terminals and editors open on a click (Q1);
- a key reads as English where it can (`no_code_matches`), so "suspect" needs no docs;
- the top-level keys sort so that counts come first and violations last, at the bottom of the screen, next to the prompt.

## 2. Context of use

| Who | Where | Attention |
|---|---|---|
| Developer who has agents write code | editor's integrated terminal, right after an agent's run, before reading the diff | low: wants a yes/no and, on no, a place to click |
| Maintainer writing `.arbitre/invariants.toml` | editor + terminal, a few runs in a row until the file is accepted | medium, fix-rerun loop |
| CI job (ST-24, OpenArbitre's `judge.yml`) | log, `--json` piped to a script | none: exit code and JSON |
| Interviewee in a demo (Q1 (b), Rust OSS trials) | screen share, first contact, no docs | high but short: must get "3 violations, here, because" in one look |

## 3. Journeys

**J1. First run on a repository (demo, OSS trial).**
1. `arbitre module enable --module diff` (once per device, ST-04).
2. Without a file: `arbitre diff check` → exit 0, `note:` says nothing is declared and where to write it.
3. Write `.arbitre/invariants.toml` (from the example below). ⇄ *context switch: editor.*
4. `arbitre diff check` → `error: diff check failed: 3 violations`, then the three items at the bottom.
The reader must not need to remember anything between 2 and 4: the note names the file path.

**J2. An agent broke a boundary.** Run → headline on line 1 → last lines give `at: crates/core/src/store.rs:9:5` → click (or copy) → the line. ⇄ *one context switch, kept to a click.* `description` says why the rule exists, verbatim from the file, so the fix needs no lookup.

**J3. Write or fix the invariants file.** Run → exit 3, `error: invariants file refused, no invariant applied (2 problems)`, each problem a clickable `file:line:column: reason`. All problems at once, so one edit pass, not one run per typo (Q5).

**J4. A file the reader cannot read.** Run → exit 1, `unreadable.at` / `unreadable.invariant` / `unreadable.problem`. The maintainer checks the file by hand, adds one `[[bypass]]` table (file, invariant, reason). Rerun → exit 0, the pair listed under `bypassed` with its reason, on every run after.

**J5. CI.** `arbitre --json diff check` → one document on stdout, exit code 0/1/3/4. Nothing to parse in the human text.

## 4. The invariants file

Fixed place: `.arbitre/invariants.toml` at the repository root (Q3 (a)). TOML. OpenArbitre's own file, as shipped in ST-22:

```toml
# Import boundaries of this repository, checked by `arbitre diff check`
# (no network, no AI). The whole file is refused if any part of it is wrong.
format = 1

# Each [[invariant]] has:
#   name           short id, unique, shown in reports
#   description    why the rule exists, in plain words; shown verbatim
#                  next to every violation
#   from           the code the rule applies to
#   never_imports  what that code must not import, directly
# Code is named as its language names it, tagged with the language:
# "rust:arbitre_core" is the crate arbitre_core and all its modules
# (not its integration tests, benches or examples); "rust:std" also
# covers "std::collections", but not "stdx".

[[invariant]]
name = "core-stays-alone"
description = "The core is what every other OpenArbitre crate builds on. It never reaches into one of them, so it can be used and tested on its own."
from = "rust:arbitre_core"
never_imports = [
  "rust:arbitre",          # the command line
  "rust:arbitre_ai",
  "rust:arbitre_calendar",
  "rust:arbitre_diff",
  "rust:arbitre_plan",
  "rust:arbitre_relay",
  "rust:arbitre_sqlite",
  "rust:arbitre_web",
]

[[invariant]]
name = "core-no-std"
description = "The core runs in the browser and on any device, so it uses only `core` and `alloc`, never the standard library."
from = "rust:arbitre_core"
never_imports = ["rust:std"]

# A file the reader cannot fully read fails the check when it is in an
# invariant's scope. If you have checked it by hand, accept it for one
# invariant at a time; it stays listed under "bypassed" in every report.
# Violations found in the rest of the file still count.
#
# [[bypass]]
# file = "crates/core/src/odd.rs"
# invariant = "core-no-std"
# reason = "valid Rust the reader misreads (nested macro); checked by hand on 2026-11-06"
```

Format rules, as the user meets them:

- `format` is required, first, and `1` in ST-22 (Q8 (b)).
- `[[invariant]]` fields: `name`, `description`, `from`, and exactly one rule key. In ST-22 the only rule key is `never_imports`; ST-23 adds its own (`never_calls`, …). The rule key names the family (Q3).
- `from` is one module; `never_imports` a non-empty list. Both sides use the same language tag.
- `[[bypass]]` fields: `file` (repository-relative, `/`), `invariant` (a declared name), `reason` (non-empty). One file, one invariant per table, no globs.
- Crates that do not exist yet (`arbitre_web`, …) are allowed in `never_imports`: listing the planned crates means a new crate is covered the day it appears (minor point m-6).

## 5. Report shape (human and JSON carry the same value)

Top-level keys of `data`, in rendering order:

| Key | Content | Empty when |
|---|---|---|
| `bypassed` | `{file, invariant, problem, reason}` per bypass in the file | no `[[bypass]]` |
| `counts` | `bypassed, checked_files, invariants, not_checked, suspect, unreadable, violations` (integers) | never |
| `note` | only when no invariant is declared | absent otherwise |
| `not_checked` | repository-relative paths of source files in a language the tool does not read | all code read |
| `suspect` | `{invariant, no_code_matches}` | every scope matches code |
| `unreadable` | `{at, invariant, problem}`, one per (file, invariant) pair not bypassed | none |
| `verdict` | `"pass"` or `"fail"` | never |
| `violations` | `{at, description, from, imports, invariant}`, one per imported item and invariant | none |

`at` is `path:line:column`, repository-relative, `/` separators, line and column from 1. `from` is the importing module, `imports` the imported item, both tagged (`rust:arbitre_core::store`), so either can be pasted into a rule. Every list is sorted (violations by file, line, column, invariant name; others by path then name). No absolute path, time or machine-dependent value appears, so two runs give the same bytes (AC-2.7).

Error ids (exit code): `check_failed` (1), `invariants_refused` (3), `not_a_repository` (3), plus the foundation's `module_not_enabled` (4) and usage errors (2).

## 6. Exact output, case by case

Repository: OpenArbitre (58 Rust files, 4 Python files, shell scripts not listed — m-4). Human mode, then JSON where the shape differs.

### 6.1 Green — exit 0, stdout

```
$ arbitre diff check
counts.bypassed: 0
counts.checked_files: 58
counts.invariants: 2
counts.not_checked: 4
counts.suspect: 0
counts.unreadable: 0
counts.violations: 0
not_checked: scripts/lib/graph.py
not_checked: scripts/lib/judge.py
not_checked: scripts/lib/mutation.py
not_checked: scripts/lib/test_ci.py
verdict: pass
```

```json
{"data":{"bypassed":[],"counts":{"bypassed":0,"checked_files":58,"invariants":2,"not_checked":4,"suspect":0,"unreadable":0,"violations":0},"not_checked":["scripts/lib/graph.py","scripts/lib/judge.py","scripts/lib/mutation.py","scripts/lib/test_ci.py"],"suspect":[],"unreadable":[],"verdict":"pass","violations":[]},"format":1,"ok":true}
```

### 6.2 No invariant declared (file missing or empty) — exit 0, stdout

```
$ arbitre diff check
counts.bypassed: 0
counts.checked_files: 0
counts.invariants: 0
counts.not_checked: 0
counts.suspect: 0
counts.unreadable: 0
counts.violations: 0
note: no invariant declared; write them in .arbitre/invariants.toml
verdict: pass
```

Nothing is read when nothing is declared, hence `checked_files: 0` and an empty `not_checked`.

### 6.3 Violations — exit 1, stderr

```
$ arbitre diff check
error: diff check failed: 3 violations
counts.bypassed: 0
counts.checked_files: 58
counts.invariants: 2
counts.not_checked: 4
counts.suspect: 0
counts.unreadable: 0
counts.violations: 3
not_checked: scripts/lib/graph.py
not_checked: scripts/lib/judge.py
not_checked: scripts/lib/mutation.py
not_checked: scripts/lib/test_ci.py
verdict: fail
violations.at: crates/core/src/store.rs:9:5
violations.description: The core runs in the browser and on any device, so it uses only `core` and `alloc`, never the standard library.
violations.from: rust:arbitre_core::store
violations.imports: rust:std::collections::HashMap
violations.invariant: core-no-std
violations.at: crates/core/src/store.rs:12:23
violations.description: The core is what every other OpenArbitre crate builds on. It never reaches into one of them, so it can be used and tested on its own.
violations.from: rust:arbitre_core::store
violations.imports: rust:arbitre_sqlite::SqliteStore
violations.invariant: core-stays-alone
violations.at: crates/core/src/store.rs:12:36
violations.description: The core is what every other OpenArbitre crate builds on. It never reaches into one of them, so it can be used and tested on its own.
violations.from: rust:arbitre_core::store
violations.imports: rust:arbitre_sqlite::open
violations.invariant: core-stays-alone
```

(Line 12 is `use arbitre_sqlite::{SqliteStore, open};`: one item per imported name, each with its column.)

```json
{"data":{"bypassed":[],"counts":{…,"violations":3},"not_checked":[…],"suspect":[],"unreadable":[],"verdict":"fail","violations":[{"at":"crates/core/src/store.rs:9:5","description":"The core runs…","from":"rust:arbitre_core::store","imports":"rust:std::collections::HashMap","invariant":"core-no-std"},…]},"error":{"category":"refusal","code":1,"id":"check_failed","message":"diff check failed: 3 violations"},"format":1,"ok":false}
```

Headline grammar: `diff check failed: ` + the non-zero parts of `N violation(s)`, `N unreadable file(s)`, joined by `, `. Example with both: `error: diff check failed: 1 violation, 2 unreadable files`.

### 6.4 Malformed invariants file — exit 3, stderr

```
$ arbitre diff check
error: invariants file refused, no invariant applied (2 problems)
problems: .arbitre/invariants.toml:21:1: invariant "core-no-std": missing field "description"
problems: .arbitre/invariants.toml:27:1: invariant "core-no-std" is declared twice (first at line 21)
```

Data: `{"problems": [<string>, …]}`, sorted by position. No `verdict`, no `violations`: no partial verdict (AC-1.4). Each `problems` line starts with a clickable position; when the file is not valid TOML, the parser stops at the first error and there is one problem. Problem texts, one per reason of AC-1.5:

| Reason | Text after `path:line:column: ` |
|---|---|
| syntax | `invalid TOML: <parser message>` |
| format | `missing field "format"` / `format 2 is not supported by this arbitre (supported: 1)` |
| missing field | `invariant "<name>": missing field "<field>"` (no name: `invariant #3: missing field "name"`) |
| empty | `invariant "<name>": "description" is empty` |
| unknown family | `invariant "<name>": unknown field "never_calls" (rules known to this arbitre: never_imports)` |
| no / two rules | `invariant "<name>": no rule (expected one of: never_imports)` / `invariant "<name>": more than one rule` |
| invalid parameter | `invariant "<name>": "from" must look like "rust:crate::module", got "arbitre_core"` |
| unsupported language | `invariant "<name>": language "python" is not read by this arbitre (supported: rust)` |
| duplicate | `invariant "<name>" is declared twice (first at line <n>)` |
| bypass | `bypass of "<file>": invariant "<name>" is not declared` / `bypass of "<file>": "reason" is empty` |

### 6.5 Suspect invariant — exit 0 (if nothing else fails), stdout

```
counts.suspect: 1
…
suspect.invariant: billing-no-mail
suspect.no_code_matches: rust:arbitre_billing
verdict: pass
```

### 6.6 Not checked

Shown in 6.1: `not_checked: <path>` lines, never a change to the verdict. A repository with no Rust and Rust rules: every invariant under `suspect`, every source file under `not_checked`, `verdict: pass`.

### 6.7 Unreadable file, failing — exit 1, stderr

```
error: diff check failed: 1 unreadable file
…
counts.unreadable: 1
…
unreadable.at: crates/core/src/odd.rs:41:17
unreadable.invariant: core-no-std
unreadable.problem: the reader could not parse this part (expected `;`); check the file by hand, then add a [[bypass]] for this file and invariant in .arbitre/invariants.toml
verdict: fail
```

One entry per (file, invariant) whose scope holds the file: exactly the pairs a bypass can name. The `problem` text carries the next step, so the user does not need the docs.

### 6.8 Bypassed file — exit 0 (if nothing else fails), stdout

```
bypassed.file: crates/core/src/odd.rs
bypassed.invariant: core-no-std
bypassed.problem: crates/core/src/odd.rs:41:17: the reader could not parse this part (expected `;`)
bypassed.reason: valid Rust the reader misreads (nested macro); checked by hand on 2026-11-06
counts.bypassed: 1
…
counts.unreadable: 0
…
verdict: pass
```

`bypassed` sorts first, so an accepted risk is the first thing on the screen. A bypass that is no longer needed stays listed, never fails (Q2):
`bypassed.problem: none: the file now reads fully; this bypass can be removed` (likewise `none: file not found` and `none: file is not in this invariant's scope`).

### 6.9 Module off — exit 4, stderr (ST-04, unchanged)

```
$ arbitre diff check
error: module diff is not enabled; run: arbitre module enable --module diff
```

JSON: `{"error":{"category":"module_not_enabled","code":4,"id":"module_not_enabled","message":"module diff is not enabled; run: arbitre module enable --module diff"},"format":1,"ok":false}`.

### 6.10 Outside a repository — exit 3, stderr

```
error: not inside a git repository: /Users/me/tmp; run arbitre diff check from your repository
```

Run from a subdirectory, the check covers the whole repository and paths stay relative to its root.

## 7. States

| State | What the user sees | What they can do |
|---|---|---|
| Empty (no file) | 6.2, `note:` with the path | write the file |
| Loading | nothing; the check is local and short (S4-R: corpora parsed in seconds) | — |
| Error (file, repository) | 6.4, 6.10: exit 3, one actionable line each | fix and rerun |
| Many violations (OSS trials: hundreds) | all listed, headline count on line 1, the last items at the bottom; no cap, so no hidden violation | `--json` + `jq`; note: failure output is on **stderr** (RG-ST03-2.2), so `| less` needs `2>&1` |
| Stale data | does not exist: the check reads disk on each run, nothing is cached | — |
| Stale bypass | 6.8, `none: …` | delete the table |

## 8. Design options for the human output

**A. Shape the value for the renderer (recommended).** What sections 5 and 6 show: `at` string first in each item, self-explaining keys, counts first, violations last. Cost: zero code outside `arbitre-diff`; key names become part of the JSON contract. Sacrifices: no blank line between items (the repeated `at` marks them), location as one string in JSON (Q1).

**B. Pure structured fields.** `file`, `line`, `column` as separate keys. Cost: none. Sacrifices the human view: alphabetical order prints `column`, `description`, `file`, `from`, `imports`, `invariant`, `line` — the place is split over three non-adjacent lines and no longer clickable:
```
violations.column: 5
violations.description: The core runs in the browser…
violations.file: crates/core/src/store.rs
violations.from: rust:arbitre_core::store
violations.imports: rust:std::collections::HashMap
violations.invariant: core-no-std
violations.line: 9
```

**C. Amend the core renderer** (its layout is not frozen, RG-ST03-2.3): e.g. a list of objects rendered as blocks separated by a blank line, or one line per item. Cost: ~20 lines in `arbitre-core` plus every existing output test (`module list` changes too); outside lane D's ownership, so a separate PR and Quentin's go. Gains a blank line between items; does not fix the field order by itself.

## 9. Verifiable criteria (for the specifier)

- UX-1: In every outcome of `diff check`, the first line of output names the outcome: exit 1 → `error: diff check failed: …` with the counts; exit 3 → `error: invariants file refused, no invariant applied (N problems)` or `error: not inside a git repository: …`; exit 0 → the human output ends with `verdict: pass`.
- UX-2: Each violation, unreadable entry and file problem carries a location of the exact form `path:line:column`, repository-relative with `/`, that `$EDITOR`-style "file:line:col" openers accept.
- UX-3: In the human output, the `violations` items are the last lines, and each item's first line is its `violations.at:` line.
- UX-4: Each violation line set contains the invariant's `description` byte for byte as written in the file.
- UX-5: A malformed file reports all its semantic problems in one run (a TOML syntax error stops at the first).
- UX-6: Each refusal reason of AC-1.5 has a test asserting its problem text (table 6.4), including the unknown family name and the duplicated name.
- UX-7: An unreadable entry exists per (file, invariant) pair, and its `problem` text names `[[bypass]]` and `.arbitre/invariants.toml`.
- UX-8: A bypassed pair appears under `bypassed` with its `reason` in every run, whether or not the file still needs it, and `counts.bypassed` equals the number of `[[bypass]]` tables.
- UX-9: With no invariants file, output contains `note: no invariant declared; write them in .arbitre/invariants.toml` and exit 0.
- UX-10: OpenArbitre's shipped `.arbitre/invariants.toml` is the file of section 4 (descriptions validated by Quentin, AC-1.8), and `arbitre diff check` on `main` prints exactly the output of 6.1 apart from counts.
- UX-11: Human and JSON outputs of the same run carry the same leaves (generic RG-ST03-2.3 property, applied to every case of section 6).

## Questions for Quentin

**Q1. How is a location carried: one `at` string or three fields?** The renderer sorts keys alphabetically and cannot be changed in ST-22 (section 8).
- (a) One `at` string `path:line:column`, first in each item: readable, clickable, items visibly separated. JSON consumers (ST-24's annotations) split it from the right (line and column are digits, so a `:` in a path is not ambiguous).
- (b) Separate `file`, `line`, `column`: clean JSON, human view split over non-adjacent lines (option B sketch).
- (c) (b), plus a core renderer amendment in its own PR before ST-22's code (option C).
- **Recommendation: (a).** It is the demo's main line, costs nothing, and ST-24 runs in the same binary and can read the internal fields directly anyway.

**Q2. What exactly does a bypass lift, and what happens when it is stale?**
- (a) It lifts only the "unreadable" failure for that (file, invariant); violations found in the readable part of the file still fail. A stale bypass (file reads fine, missing, or out of scope) stays listed with `none: …` and never changes the verdict. Unknown invariant name in a bypass → file refused (exit 3).
- (b) As (a), but a stale bypass fails the check (forces cleanup).
- (c) It excludes the file from that invariant entirely, violations included.
- **Recommendation: (a).** (c) would turn a reader limitation into a way to silence a real violation; (b) makes the check fail on a reader improvement, which is the false-alarm cost Q6 tried to avoid.

**Q3. How a rule is written: family as key, or a `rule` field?**
- (a) `never_imports = [...]` next to `from`: reads as a sentence, no docs needed; an unknown family is reported as an unknown field ("rules known to this arbitre: never_imports"), which also catches typos.
- (b) `rule = "import-boundary"` plus parameters: an unknown family is told apart from a typo, at the price of one more line per invariant and a family name the user has to look up.
- **Recommendation: (a).** ST-23's families become `never_calls`-style keys; the message still names the unknown family (AC-1.6).

**Q4. `not_checked` on polyglot repositories.** On a Rust repository with a large TypeScript front, the human output lists hundreds of `not_checked:` lines (above the violations, which stay at the bottom). AC-2.8 asks for the list in both modes.
- (a) Full list, as designed; revisit after the OSS trials.
- (b) Counts per language only (`not_checked.typescript: 412`), list dropped in both modes: shorter, but a file-level audit is lost.
- **Recommendation: (a).** It honours US-3 ("a green verdict never hides code"); the trials (Q1 (b) of the story) will show whether it hurts.

**Minor points (defaults applied unless you object):**
- m-1. Error ids: `check_failed` (1), `invariants_refused` (3), `not_a_repository` (3). Ids can only be added, never removed.
- m-2. `verdict: pass|fail` is kept although redundant with the exit code: it is the last line of a green run, and an empty `violations` list renders nothing.
- m-3. Module names in reports carry the language tag (`rust:arbitre_core::store`), so they can be pasted into a rule.
- m-4. Shell scripts (`.sh`) are not listed as "not checked" (no import notion); M-4's list stays programming languages with an import system.
- m-5. `format` is required (no default), so a file written for a later format is refused, not misread.
- m-6. No wildcard in rules (`rust:arbitre*`): OpenArbitre lists its planned crates, and `graph.py`'s Cargo rule already forbids any dependency of `arbitre-core`, so an unlisted new crate cannot be imported anyway.
- m-7. All semantic problems of a malformed file are reported in one run (UX-5).
- m-8. No starter command (`arbitre diff init`): the note gives the path, the docs give the example. Add it if the demo shows people stuck at J1 step 3.

## Arbitrations (Quentin, 2026-11-10)
Q1 to Q4: (a), as recommended. Minor points m-1 to m-8: defaults.
