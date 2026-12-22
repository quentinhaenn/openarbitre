# Functional specifications — ST-33: Gesture deposit (forms, categories, typed objects)

## Traceability
- Source: `01_story.md` (US-1 to US-6), `01b_ux.md` (UX-1 to UX-6); frame `.ctdd/cadre/02_specs.md` SPEC-US-21 (RG-21.1 to 21.7, 21.9, 21.10 unverified path), SPEC-US-22 (RG-22.1 to 22.7), SPEC-US-24 (RG-24.1 to 24.5), RG-25.2 deposit side, every "Arbitrages" section; frame archi `.ctdd/cadre/03_archi.md` (data layout `agents/gesture`, Repo port); plan `.ctdd/cadre/04_plan.md` v4.1 § ST-33 and F-8.
- Codebase read at `cedf4dc`: `crates/core/src/{item,graph,module,ports,sim_ports,signal}.rs`, `crates/cli/src/{modules,signals}.rs`, `crates/cli/src/wiring/`.
- Date: 2026-12-05. Status: v2 + arbitrations of 2026-12-05 (Q-ST33-1 to Q-ST33-5 closed, see `04_plan.md`; changed rules carry a note `[Arb Q-ST33-n]`).
- Rule ids: `RG-ST33-n.m` (n = US). Frame rule in brackets. Mutation: suspended this sprint, no rule depends on it.

## Domain glossary

| Term | Definition |
|---|---|
| gesture | An item of type `gesture` (forms "to authorize", "by hand") or `pending_decision` (form "decision") created by module `agents` [AMB-26]; extension record `agents/gesture/<item id>`. |
| form | `authorize`, `by_hand`, `decision`. A fourth stored value, `point`, marks a report point (not a gesture form, RG-ST33-2.1). |
| depositor | Who calls the deposit: declared `tool`, `Context.caller` (opaque session id, may be none), optional declared `chantier`, and `repo` + `copy`. |
| copy | Absolute path of the depositor's working copy (a git worktree or clone). |
| revision | Commit id: head of the copy, frozen at deposit. |
| unverified depositor | Every depositor in this story: no registry of launched sessions exists before ST-38a, so none is verified (RG-21.10). Stored `verified = 0`, shown as such. |
| scope | `draft`, `preprod`, `merge`, `production` (RG-22.1). |
| category | `console`, `strong_auth`, `secret`, `approval`, `decision` (RG-24.1). |
| object | `(kind, locator, version_seen?)`; kinds `code_review`, `ci_run`, `other`; the first is the main object. Readable kinds: `code_review`, `ci_run`. |
| refusal | Deposit rejected by a rule: error category `Refusal`, error id below, plus a durable record (RG-ST33-1.6). |
| agents settings | Record `agents/settings/pilot` (own namespace): `critical_targets`, a canonical-JSON list of strings. Absent: empty list. [Arb Q-ST33-3: `engaging_operations` is no longer read here; ST-44 adds it if it needs it.] |
| deposit key | The value that makes a deposit idempotent: RG-ST33-1.7. |

## Decided inputs

| # | Decision | Rule |
|---|---|---|
| D-1 | **No dependency on ST-A1 PR 2.** `arbitre/settings` (PR 2) is not used: agents settings live in the module's own namespace, read-only in this story. Tests write them through the module's store view. The writer is a `pilot_only` action in ST-44 (agents settings), the only story that has `pilot_only`. Consequence until then: no critical target. Draft and preprod gestures are accepted [Arb Q-ST33-3]. | 3.1 |
| D-2 | `--copy` is always required (no session registry yet to derive it from a chantier); `--repo` is a declared name; `--chantier` is a free declared string. Amends UX "common flags". | 5.1 |
| D-3 | Fingerprint inputs are stored on the gesture; the fingerprint hash and its display are ST-36/37 (no hashing dependency before PR 2). ST-33 stores `fingerprint` = canonical encoding of `[command, scope, target, repo, copy, revision, rel_dir, version_seen of the main object]`, byte-comparable, no hash. | 5.3 |
| D-4 | Refusals are kept as `agents/refusal/<key>` records (durable list for the pilot, read by ST-06/44, `arbitre agents refusal list`). No signal (03_archi decision 2): a module cannot deposit one, and the next command of any caller, the agent's retry included, would consume it. | 1.6 |
| D-5 | Plain-title test, locator forms, category map: confirmed [Arb Q-ST33-2]; the command limit changed (RG-ST33-3.1). | 1.3, 3.1, 3.5 |

## Specifications per user story

### SPEC-US-1 : Deposit a gesture from any agent tool
**Réf :** US-1 ; [US-21].

**RG-ST33-1.1 : A gesture is an item** `@Invariant` [RG-21.1]
- **Réf AC :** [US-1/AC-1.1]
- **Expression formelle :** a successful deposit writes in one atomic apply (`apply_items`): item `Create{id, kind ∈ {gesture, pending_decision}, title, recipient, origin_object?, parent?}` (creator = `agents`), the extension record, and `AddEdge(blocks, gesture, target)` per `--unblocks`. `kind = pending_decision ⇔ form = decision`. Extension fields: `form`, `tool`, `session` (caller or empty), `chantier`, `repo`, `copy`, `revision`, `rel_dir`, `verified`, `category`, `command`, `scope`, `target`, `objects`, `steps`, `address`, `question`, `fingerprint`, `deposited_at`.
- **Cas d'erreur :** foundation refusals (`edge_loop`, `item_invalid`, `edge_invalid` on an unknown `--unblocks` target) → deposit refused, nothing written (also not the extension).

**RG-ST33-1.2 : No dependency on an agent tool** `@Invariant` [RG-21.2]
- **Réf AC :** [US-1/AC-1.2]
- **Expression formelle :** the deposit needs only `tool` (declared string, non-empty, no control character) and the copy; no launcher, no `claude` binary, no network. Empty `tool` → usage error.

**RG-ST33-1.3 : Plain title** `@Invariant` [RG-21.3]
- **Réf AC :** [US-1/AC-1.3]
- **Expression formelle :** one line, trimmed non-empty, after control-character stripping; refused when stripping from it every digit, `#`, `/`, `-`, `_`, `.`, `:` and whitespace leaves fewer than 3 letters (`is_alphabetic`), or when it is one token (no whitespace) of 20+ characters. "PR #33" and "#1094" refused; "Merge PR #33 of arbitre" accepted. Veracity of repo/object is not checked [AMB-30].
- **Cas d'erreur :** `gesture_title_unclear`.

**RG-ST33-1.4 : What it unblocks, who waits** `@Invariant` [RG-21.4]
- **Réf AC :** [US-1/AC-1.4]
- **Expression formelle :** `unblocks` and `unblocks_direct` of the foundation (`graph.rs`) are shown by `arbitre item list`; the waiting session is the extension's `session`, else `tool` + `chantier`, else `copy`. No new computation in this story.

**RG-ST33-1.5 : Unknown form** `@Invariant` [RG-21.9]
- **Réf AC :** [US-1/AC-1.5]
- **Expression formelle :** the form is carried by the action name (three actions); an absent or unknown form cannot be expressed on the CLI (usage error, exit 2). A deposit through a path that names a form (MCP, later) `∉ {authorize, by_hand, decision}` → `gesture_form_invalid`, recorded like any refusal.

**RG-ST33-1.6 : Refusal is visible, durable, never silent** `@Property` [RG-21.9, AC-5.3]
- **Réf AC :** [US-1/AC-1.5], [US-5/AC-5.3]
- **État externe requis :** the signal record store of the device; clock.
- **Simulateur nécessaire :** `SimStore` + `SimClock`; a recording `Repo`.
- **Expression formelle :** `refused(deposit) ⇒ exit category Refusal ∧ ∃ record agents/refusal/<key>` with `at`, `depositor`, `title`, `error_id`, `reason` (no signal, D-4, Q-ST33-5). `<key>` = canonical encoding of the call's raw inputs (after control stripping), always computable even when the title or an object is malformed, plus `error_id`; an identical retry refreshes one record (DA F-8). Nothing else is written: no item, no extension, no edge. A tool error (git unreachable) is not a refusal and writes no refusal record.
- **Cas d'erreur :** refusal record write fails (store full/busy) → the store error is returned instead (tool error), never a silent success.

**RG-ST33-1.7 : Idempotent deposit** `@Invariant` [RG-21.5 by analogy, story edge; DA F-2, F-3, F-7, F-9]
- **Réf AC :** [US-1 edge "twice"]
- **Expression formelle :** deposit key = canonical encoding of `(tool, chantier or copy, form, title (after stripping), form content, category, recipient, scope, target, objects, rel_dir)`, plus the key of the work item it comes from when known (RG-ST37-1.2, 2026-12-22: two projects that hold the same name never share a gesture): not the session (stored only, so a resumed session redeposits idempotently, as RG-ST33-2.2), not the revision, not `--unblocks`, not time. Item id = `g-` + 16 hex FNV-1a-64 of `key ∥ generation` (03_archi decision 1; the key is stored; a hit whose stored key differs → refusal `gesture_key_collision`). `generation` starts at 0. The module reads the items of this key by generation upward: the first generation absent is the one to create; **found active** at the highest generation → success `already deposited <id>`, no gesture write, but each `--unblocks` target not yet blocked gets its `AddEdge` in one apply (idempotent: `added N edges` in the output); **highest generation closed (`done` or `deleted`)** → a new item at generation + 1. Any other difference (another form content, category...) is another key, hence another gesture.
- **Concurrency :** two simultaneous identical deposits end with exactly one item and one extension; **both** processes exit 0 (`deposited` or `already deposited`): when `Create` is refused as taken (`item_invalid`) the module re-reads and, finding the same key active, reports `already deposited`. Stamps and `deposited_at` of the winner are not asserted.
- **Cas d'erreur :** ids of two keys equal while the stored keys differ → `gesture_key_collision`.

**RG-ST33-1.8 : Listing before the stack exists** `@Invariant`
- **Réf AC :** [US-1/AC-1.6], [UX-5]
- **Expression formelle :** `arbitre item list` already shows gestures as items; the rows with `form`, `category` and `unverified depositor` come from an agents-owned listing action `arbitre agents gesture list` (lines per UX), because `item list` is the foundation's and does not read module extensions. `[CONFLIT-ST33-2]`.

#### Matrice de cas — US-1

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Nominal authorize | Nominal | valid authorize, tool "claude", copy clean | repo head h | item active + extension, `deposited <id>`, exit 0 | 1.1 |
| 2 | Two sessions, two gestures | Nominal | two keys | — | two items, each with `unblocks` | 1.1, 1.4 |
| 3 | No Claude Code | Nominal | tool "other-agent" | no `claude` on PATH | accepted | 1.2 |
| 4 | Title "PR #33" | Erreur | — | — | refused `gesture_title_unclear`, refusal record, no item | 1.3, 1.6 |
| 5 | Same deposit twice | Edge | same key | first active | one item, second prints `already deposited`, no write | 1.7 |
| 6 | Redeposit after close, three times | Edge | same key, head unchanged | each previous item done | generations 1, 2, 3, each a new item | 1.7 |
| 6b | Replay with a new `--unblocks` | Edge | same key + extra target | item active | no new item, edge added, `added 1 edge` | 1.7 |
| 6c | Two identical processes | Edge | same key at once | empty | one item, both exit 0 | 1.7 |
| 6d | Resumed session, new `ARBITRE_SESSION` | Edge | same key | item active | `already deposited` | 1.7 |
| 6e | Invisible character | Erreur | U+202E in a command; in a title | — | command refused; title stripped | 3.4 |
| 7 | `--unblocks` unknown id | Erreur | — | — | refused, nothing written | 1.1 |
| 8 | Self-loop via `--unblocks` | Erreur | target = a gesture that blocks this one | — | `edge_loop`, nothing written | 1.1 |
| 9 | Git unreachable | Erreur | — | Repo returns Unreachable | tool error, no refusal record | 1.6 |
| 10 | Refusal then retry fixed | Nominal | fixed title | one refusal record | item created; the refusal record stays | 1.6 |

### SPEC-US-2 : Reports and framing batches
**Réf :** US-2 ; [RG-21.5, RG-21.6].

**RG-ST33-2.1 : Report adds one item per remaining point** `@Invariant` [RG-21.5]
- **Réf AC :** [US-2/AC-2.1]
- **Expression formelle :** `report(chantier, points)` where each point is `(key?, title, status ∈ {remaining, blocking, done})`: items created = `|{p : status ∈ {remaining, blocking}}|` minus those already known; `done` points add nothing; empty or all-done → `+0`, exit 0. Item: type `gesture`, extension `form = point`, no command, no category; `point` is exempt from RG-ST33-3.x and 4.x and has no `copy` check (no execution is possible). Recipient [Arb Q-ST33-1]: `remaining` → `agent` (listed by `arbitre item list`, picked up by the next session); `blocking` → `pilot` (his stack, a block may need him; exempt from the category rule).
- **Cas d'erreur :** a point with neither key nor title → refused `gesture_form_invalid` (whole report refused, atomic); chantier empty → usage error.

**RG-ST33-2.2 : Deterministic point identity** `@Invariant` [RG-21.5]
- **Réf AC :** [US-2/AC-2.2], [AC-2.3]
- **Expression formelle :** item id = `f(chantier, point identity)` with point identity = key if given, else the normalized title (trim, lowercase, collapsed whitespace, control characters removed). Independent of session, tool, copy and time: replay (same or new session id) and two sessions without key on the same normalized title give one item. A point already present as `done` or `deleted` is not recreated (`already known`).

**RG-ST33-2.3 : Framing batch** `@Invariant` [RG-21.6]
- **Réf AC :** [US-2/AC-2.4]
- **Expression formelle :** `--framing-question Q` (1 or more) creates, per `(chantier, phase)`, one parent item (type `pending_decision`, recipient pilot, title `Framing questions: <chantier> <phase>`, deterministic id) and each question as a `decision` gesture child (`parent` = batch, depth 1 per RG-19.7). A question deposited directly with `gesture decide` has no parent. Each framing question obeys RG-ST33-3.3 and 4.2. `--phase` required with `--framing-question`.
- **Cas d'erreur :** one invalid question → whole report refused (atomic); batch with 0 questions → no parent created.

#### Matrice de cas — US-2

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Nothing remains | Nominal | 3 done points | — | `reported 0 new, 0 already known` | 2.1 |
| 2 | Two remaining, one blocking | Nominal | 3 points | — | 3 items: two to agent, one to pilot | 2.1 |
| 3 | Replay same report, new session id | Edge | same | items exist | 0 new, 3 already known | 2.2 |
| 4 | Two sessions, same title, no key | Edge | — | — | one item | 2.2 |
| 5 | Different case/spacing in title | Edge | "Fix  X" vs "fix x" | — | one item | 2.2 |
| 6 | Four framing questions | Nominal | phase end | — | 1 parent + 4 children | 2.3 |
| 7 | One invalid framing question | Erreur | 1 option only | — | whole report refused, nothing written | 2.3 |
| 8 | Point without key or title | Erreur | — | — | refused | 2.1 |
| 9 | Replayed point closed since | Edge | status done | — | not recreated | 2.2 |

### SPEC-US-3 : Forms
**Réf :** US-3 ; [RG-22.1 to 22.7].

**RG-ST33-3.1 : Form "authorize"** `@Invariant` [RG-22.1, 22.5, CONFLIT-20]
- **Réf AC :** [US-3/AC-3.1]
- **Expression formelle :** `command` non-empty after trim of the ends only, may span several lines (`\n`, `\t`, and `\r` only before `\n`, allowed), `|command| ≤ 4096` characters, no other control or invisible character [Arb Q-ST33-2: the 200-character one-line rule came from pasting into a terminal, now moot] (never rewritten; `invisible` defined in RG-ST33-3.4); `scope ∈ {draft, preprod, merge, production}`, absent → `production`; unknown → refusal, never downgraded; `target` absent → `repo`. `draft` and `preprod` are accepted without declaration [Arb Q-ST33-3]; `target ∈ critical_targets ⇒ scope = production`; `critical` also when the command contains a critical target string as a whole word (AMB-38 pure check). `scope = merge ⇒ kind(main object) = code_review`. An explicit path to an executable outside the copy (first word of the command contains `/` and is not under `copy` after normalization, or begins with `~`/`..`) → refusal; a PATH-resolved word is allowed.
- **Cas d'erreur :** each condition → `gesture_form_invalid` (command), `gesture_scope_invalid` (scope).

**RG-ST33-3.2 : Form "by hand"** `@Invariant` [RG-22.2, 22.6]
- **Réf AC :** [US-3/AC-3.2]
- **Expression formelle :** `2 ≤ |steps| ≤ 4`, each step one non-empty line. `address` valid ⇔ scheme `https`, host a domain name (labels of letters, digits, hyphen; at least one dot; not an IP), no user info, no port other than 443, no control character or space. Invalid or absent address → accepted without address, success output carries `warning: address dropped (<reason>)`, field `address` empty, field `address_dropped` holds the reason.
- **Cas d'erreur :** steps outside 2..4 → `gesture_form_invalid`.

**RG-ST33-3.3 : Form "decision"** `@Invariant` [RG-22.3]
- **Réf AC :** [US-3/AC-3.3]
- **Expression formelle :** `question` non-empty; options given as `letter=text`; `|options| ≥ 2`, letters single lowercase `a..z`, distinct, consecutive from `a` (order of input irrelevant, stored sorted); option text non-empty. Item `options` = the foundation's `(key, label)` list.
- **Cas d'erreur :** `gesture_form_invalid`.

**RG-ST33-3.4 : Nothing but what serves action** `@Invariant` [RG-22.4, 22.6; DA F-5]
- **Réf AC :** [US-3/AC-3.4]
- **Expression formelle :** the stored shape has no free-text field beyond `title`, `command`, `steps`, `question`, `options`, `address`, `objects`. Every displayed text is passed through `strip_control`: characters `char::is_control`, ANSI escape sequences and the **invisible set** (U+00AD, U+200B to U+200F, U+2028 to U+202E, U+2060 to U+2064, U+2066 to U+2069, U+FEFF) removed, except `command`, in which any such character refuses (U+2028 and U+2029 included). `ponytail:` a fixed list, not the Unicode `Cf` category (no dependency); extend by adding code points. A control character in `title`, `steps` or `question` input is stripped at storage (not refused); in `command` it refuses.

**RG-ST33-3.5 : Typed objects** `@Invariant` [RG-22.7]
- **Réf AC :** [US-3/AC-3.5]
- **Expression formelle :** `--object kind:locator[@version]`, repeatable, the first is the main object. Locator forms: `code_review` = `<owner>/<repo>#<n>` (n positive integer), `ci_run` = `<owner>/<repo>/runs/<n>`, `other` = non-empty, no control character, ≤ 200 characters. `authorize ∧ scope ∈ {merge, production} ⇒ |objects| ≥ 1`. Other forms and scopes: objects optional, checked when given. `verifiable(g) ⇔ kind(main) ∈ {code_review, ci_run}` is computed on read, not stored.
- **Cas d'erreur :** `gesture_object_invalid` (malformed locator; required object missing).

#### Matrice de cas — US-3

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Secret in a console | Nominal | by-hand, https url, 3 steps | — | accepted | 3.2 |
| 2 | Authorize without command | Erreur | `--command ""` | — | refused | 3.1 |
| 3 | No scope given | Edge | command, object | — | scope production, requires object | 3.1, 3.5 |
| 4 | One step | Erreur | 1 step | — | refused | 3.2 |
| 5 | Five steps | Erreur | 5 steps | — | refused | 3.2 |
| 6 | http address | Edge | `http://x.io` | — | accepted, address dropped, warning | 3.2 |
| 7 | One option | Erreur | `a=x` | — | refused | 3.3 |
| 8 | Options a, c | Erreur | letters not consecutive | — | refused | 3.3 |
| 9 | Command of 4097 characters | Erreur | — | — | refused (4096 passes) | 3.1 |
| 10 | Two-line command | Nominal | newline | — | accepted, stored unchanged [Arb Q-ST33-2] | 3.1 |
| 11 | ESC in title | Edge | — | — | stripped at storage | 3.4 |
| 12 | ESC in command | Erreur | — | — | refused | 3.1 |
| 13 | Draft scope, settings absent | Nominal | `gh pr close 36`, draft | settings absent | accepted [Arb Q-ST33-3] | 3.1 |
| 14 | Preprod scope, settings absent | Nominal | `deploy preprod`, preprod | settings absent | accepted [Arb Q-ST33-3] | 3.1 |
| 15 | Critical target in preprod | Erreur | — | target critical | refused | 3.1 |
| 16 | Merge without object | Erreur | `gh pr merge 36` | — | refused | 3.5 |
| 17 | `gh pr close 36` scope merge, main = ci_run | Erreur | — | — | refused (main of a merge is a review) | 3.1 |
| 18 | Scope unknown | Erreur | `--scope staging` | — | refused, not downgraded | 3.1 |
| 19 | Executable by path outside copy | Erreur | `/tmp/x.sh` | — | refused | 3.1 |
| 20 | Executable by PATH | Nominal | `gh pr merge 36` | — | accepted | 3.1 |
| 21 | Malformed locator | Erreur | `code_review:36` | — | refused | 3.5 |

### SPEC-US-4 : Categories and recipient
**Réf :** US-4 ; [RG-24.1 to 24.5].

**RG-ST33-4.1 : Category of a pilot gesture** `@Invariant` [RG-24.1]
- **Réf AC :** [US-4/AC-4.1], [AC-4.3]
- **Expression formelle :** `recipient = pilot ⇒ category ∈ {console, strong_auth, secret, approval, decision}`; default recipient `pilot`. Category defaulting by form (UX): `authorize → approval`, `decision → decision`; `by_hand` has no default. A category given then wins over the default and is checked by 4.2. Gestures with `recipient = agent` carry no category (given one → refused). The tool checks presence and coherence, not truth [AMB-30].
- **Cas d'erreur :** missing or unknown → `gesture_category_invalid` with the reason, plus `gesture_route_invalid` text "returned to an agent": one error id (`gesture_category_invalid`) with a returned-to-agent note, one record.

**RG-ST33-4.2 : Form and category agree** `@Invariant` [RG-24.2]
- **Réf AC :** [US-4/AC-4.2]
- **Expression formelle :** `authorize ⇒ approval`; `decision ⇒ decision`; `by_hand ⇒ category ∈ {console, strong_auth, secret, approval}`. Any other pair → `gesture_category_invalid`. Resolves the story's Q2: `by_hand` with `decision` refused.

**RG-ST33-4.3 : Mixed gesture is two deposits** `@Invariant` [RG-24.5]
- **Réf AC :** [US-4/AC-4.4]
- **Expression formelle :** the tool cannot detect a mixed gesture (truth unchecked); the session deposits the agent part (`--recipient agent`) and the pilot part with `--unblocks <agent part id>`; only the pilot part has `recipient = pilot` and category. `--unblocks` accepts one or more ids, creates `blocks` edges (RG-19.3).

**RG-ST33-4.4 : Agent-addressed gesture is active, not in the pilot's stack** `@Invariant` [RG-24.4, CONFLIT-22]
- **Réf AC :** [US-4/AC-4.5]
- **Expression formelle :** `recipient = agent ⇒` the item is active and `∉` pilot stack (`recipient = pilot` filter of ST-06); it still blocks its targets. The pilot's "send back" action (SetRecipient) is ST-44.

#### Matrice de cas — US-4

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Password in a console | Nominal | by-hand, `secret` | — | pilot, category shown | 4.1 |
| 2 | Obsolete change closure | Erreur | by-hand, no category | — | refused, returned to agent | 4.1 |
| 3 | Decision as `console` | Erreur | — | — | refused | 4.2 |
| 4 | By-hand as `decision` | Erreur | — | — | refused | 4.2 |
| 5 | Authorize without category | Nominal | — | — | category `approval` by default | 4.1 |
| 6 | Mixed: two deposits | Edge | agent part + pilot part `--unblocks` | — | two items, edge, pilot part only for pilot | 4.3 |
| 7 | Agent-addressed with category | Erreur | `--recipient agent --category secret` | — | refused | 4.1 |
| 8 | Agent-addressed gesture | Nominal | `--recipient agent` | — | active, not in pilot filter, blocks target | 4.4 |

### SPEC-US-5 : Copy checks at the door
**Réf :** US-5 ; [RG-25.2 deposit, N3-3, N3-7].

**RG-ST33-5.1 : Doomed gesture refused** `@Property` [RG-25.2]
- **Réf AC :** [US-5/AC-5.1]
- **État externe requis :** git state of `copy`.
- **Simulateur nécessaire :** `SimRepo` (head, clean flag), a real temporary git repository for the adapter contract.
- **Expression formelle :** form `authorize`: refused ⇐ `copy` absent (`Repo::head` → `NotFound`) ∨ `¬tracked_clean(copy)` ∨ (`--revision` given ∧ ≠ `head(copy)`). Forms `by_hand` and `decision` require the same absolute, existing, readable git copy (so `revision` is frozen and the depositor is named, AC-6.2) but skip the dirty-files and declared-revision checks (nothing executes); an absent or non-git copy refuses them too. Form `point` carries no copy (DA F-4). `copy` must be an absolute path, no control character, else `gesture_copy_invalid`. Ignored and untracked files do not count. Repo errors `Unreachable`/`Failed` → tool error, not refusal.
- **Cas d'erreur :** `gesture_copy_invalid` with reason `absent`, `tracked files modified`, `revision <declared> is not the head <head>`.

**RG-ST33-5.2 : Revision frozen at deposit** `@Invariant` [RG-25.2]
- **Réf AC :** [US-5/AC-5.2]
- **Expression formelle :** `revision = head(copy)` read once, in the same call as the checks; stored, never updated by this story. Between check and write the head may move: accepted (a later go detects it). The check and read are done before the write transaction, never inside it (no external I/O in a transaction).

**RG-ST33-5.3 : Directory and fingerprint inputs** `@Invariant` [RG-25.2, D-3]
- **Réf AC :** [US-5/AC-5.1]
- **Expression formelle :** `rel_dir` = relative path inside the copy (default `.`), normalized, no `..` segment, not absolute, else `gesture_copy_invalid`. `fingerprint` = canonical encoding of `[command, scope, target, repo, copy, revision, rel_dir, work item, project, version_seen(main object)]` (work item and project: RG-ST37-1.2, added 2026-12-22), stored for `authorize` only; deterministic and independent of key order.

**RG-ST33-5.4 : Adapter contract** `@Invariant`
- **Expression formelle :** `arbitre-sources::git` implements the `Repo` operations used here (`head`, `tracked_clean`) by the git CLI on a real temporary repository: head after commits, clean/dirty tracked file, untracked file ignored, absent path `NotFound`, non-repository `Failed`; remaining `Repo` operations may return `Failed("not implemented")` until ST-38a/ST-42 only if the trait demands them: **decision left to the architect** (every method contract-tested is preferred). Git is called with fixed argument vectors, never through a shell; `copy` is passed after `-C`, never interpolated.

#### Matrice de cas — US-5

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Clean copy | Nominal | authorize | head h, clean | revision h stored | 5.1, 5.2 |
| 2 | Copy missing | Erreur | — | path absent | refused `absent` | 5.1 |
| 3 | Tracked file modified | Erreur | — | dirty | refused | 5.1 |
| 4 | Untracked file present | Nominal | — | untracked only | accepted | 5.1 |
| 5 | Declared revision stale | Erreur | `--revision old` | head moved | refused, both ids named | 5.1 |
| 6 | By-hand with dirty copy | Edge | by-hand | dirty | accepted (no execution) | 5.1 |
| 6b | By-hand with absent copy | Erreur | by-hand | path absent | refused `copy: absent` | 5.1 |
| 7 | Relative copy path | Erreur | `--copy ../x` | — | refused | 5.1 |
| 8 | `--dir ../x` | Erreur | — | — | refused | 5.3 |
| 9 | git not installed | Erreur | — | spawn fails | tool error, not refusal | 5.1 |
| 10 | Copy path with spaces/`;` | Edge | `/tmp/a b;c` | real repo | head read correctly, no shell effect | 5.4 |

### SPEC-US-6 : Unverified depositor
**Réf :** US-6 ; [RG-21.10].

**RG-ST33-6.1 : Accepted and marked** `@Invariant` [RG-21.10]
- **Réf AC :** [US-6/AC-6.1], [AC-6.3]
- **Expression formelle :** every deposit stores `verified = 0`; `session` = `Context.caller` if any (opaque, any value, including one that looks like a launched session) else empty; `tool` declared. The marker `unverified depositor` shows in every listing line. No deposit is refused for lack of verification, for any form.

**RG-ST33-6.2 : Depositor names its copy** `@Invariant` [RG-21.10]
- **Réf AC :** [US-6/AC-6.2]
- **Expression formelle :** with no `chantier`, `repo` and `copy` are required (`copy` absolute); with a `chantier`, the same are still required (D-2). `copy` is subject to RG-ST33-5.1.
- **Cas d'erreur :** missing → usage error naming the flag.

**RG-ST33-6.3 : Identity for later reading** `@Invariant`
- **Expression formelle :** `(tool, session)` and `copy` are stored as a gesture's declared identity, readable by ST-44 for its same-identity rule (PL-14). No rule here reads them back beyond the key of RG-ST33-1.7.

#### Matrice de cas — US-6

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | No caller | Nominal | no `ARBITRE_SESSION` | — | accepted, `verified=0`, session empty | 6.1 |
| 2 | Caller set | Nominal | `ARBITRE_SESSION=s1` | no registry | accepted, session `s1`, still unverified | 6.1 |
| 3 | No chantier, no repo | Erreur | — | — | usage error | 6.2 |
| 4 | Unknown caller identity | Edge | `ARBITRE_SESSION=zzz` | — | accepted, unverified | 6.1 |
| 5 | Dirty copy of unverified depositor | Erreur | authorize | dirty | refused | 6.2, 5.1 |

## Dependencies

| Dépendance | Type | Description | Impact |
|---|---|---|---|
| ST-A1 PR 1 (`item`, `graph`, `Context.caller`, `Repo`, `SimRepo`) | Interne, mergée | `apply_items`, `Create` with explicit id, `AddEdge`, `parent`, options | Bloquant, satisfait |
| `signals` (cli, `signals::deposit`) | Interne | modules cannot write `arbitre/signal`; the CLI wiring does | Non utilisé (03_archi decision 2) |
| New crates `arbitre-agents`, `arbitre-sources` | Interne | Cargo.toml lines, `modules.rs` line, `wiring/agents.rs`, boundary CI edges (existing `graph.py` rules must accept them) | Bloquant pour le plan |
| git CLI | Externe | read by `arbitre-sources::git` | Faible |
| ST-A1 PR 2 | Non utilisée | settings writer, `pilot_only`, `Forge` | Aucun |

## Conflits et ambiguïtés

| # | Règles | Description | Résolution proposée |
|---|---|---|---|
| CONFLIT-ST33-1 | RG-21.9 vs `signals` | A signal is shown by the next command of any caller and marked read; the agent's retry would consume it before the pilot sees it. A module also cannot write the `arbitre` namespace. | D-4: durable `agents/refusal` records (module namespace); no signal. |
| CONFLIT-ST33-2 | RG-ST33-1.8 vs UX-5 | `item list` is the foundation's and cannot show module extension fields (form, category). | Module action `arbitre agents gesture list` shows them; `item list` keeps showing the item. UX-5 holds for that action. |
| AMB-ST33-1 | RG-21.5 | Whether a report point is addressed to the pilot or an agent is unstated (AC-21.5 says "added to the stack"; US-24 says only pilot-only things reach the pilot). | Q-ST33-1. |
| AMB-ST33-2 | RG-22.7 | "Mandatory for any approval": every `authorize` has category `approval`. | Read as the RG-22.7 case list: object required for scope merge or production only. |
| AMB-ST33-3 | RG-21.10 | A caller value that matches a session launched later cannot be distinguished at deposit. | Verified status computed at read by ST-38a from the registry, not stored as true here; `verified` stays 0 in ST-33. |
| AMB-ST33-4 | RG-ST33-1.7 | Redeposit of a caduque (still active) gesture from a new head is ST-44's case. | Same key and an active item → `already deposited` with the old revision named, never silently refrozen (RG-25.2); ST-44 owns closing it, after which generation + 1 is created. |
| AMB-ST33-5 | RG-21.9 | The cadre completion criterion says "refusal as a signal". | Q-ST33-5. |

## Invariants candidats (synthèse C-TDD)

### @Invariant
- `INV-ST33-1` : deposit success writes item + extension + edges in one apply; any refusal writes no item, extension or edge — RG-1.1
- `INV-ST33-2` : plain-title predicate — RG-1.3
- `INV-ST33-3` : same deposit key ⇒ one item (replay writes nothing) — RG-1.7
- `INV-ST33-4` : report point identity independent of session, tool, copy, time, title case and whitespace — RG-2.2
- `INV-ST33-5` : report adds `|remaining ∪ blocking|` minus known items — RG-2.1
- `INV-ST33-6` : authorize predicate (command, scope, target, executable path) — RG-3.1
- `INV-ST33-7` : by-hand predicate (2..4 steps, strict https address) — RG-3.2
- `INV-ST33-8` : decision predicate (≥2 options, consecutive letters from `a`) — RG-3.3
- `INV-ST33-9` : `strip_control` removes control characters and ANSI sequences; `command` never altered — RG-3.4
- `INV-ST33-10` : locator forms per object kind; merge/production authorization requires a main object — RG-3.5
- `INV-ST33-11` : form × category matrix; no category on agent-addressed gestures — RG-4.1, 4.2
- `INV-ST33-12` : every deposit stores `verified = 0` and the declared identity — RG-6.1
- `INV-ST33-13` : `rel_dir` normalization (no `..`, relative) and fingerprint canonical, key-order independent — RG-5.3

### @Property
- `PROP-ST33-1` : every refused deposit leaves a refusal record; a tool error leaves none — simulateur: `SimStore`, `SimClock` — RG-1.6
- `PROP-ST33-2` : copy checks (absent, dirty tracked, stale revision, untracked ignored) — simulateur: `SimRepo`; real temporary git repository for the adapter — RG-5.1, 5.4
- `PROP-ST33-3` : concurrent identical deposits create one item — simulateur: two processes on one SQLite file — RG-1.7
- `PROP-ST33-4` : permutations of the same report batches, in any order, converge to the same items — simulateur: `SimStore` — RG-2.2

## Questions pour Quentin

**[Closed: remaining to agents, blocking to pilot] Q-ST33-1 : Who receives a report's remaining points?**
- (a) the agents (recipient agent): visible in the item listing, not in your stack; only a deposited gesture reaches you.
- (b) you (recipient pilot, exempt from the category rule): one line per remaining point in your stack, as AC-21.5 reads.
- *Default: (a).* US-24 says your stack holds only what you alone can do; a remaining point is work an agent can pick up.

**Q-ST33-2 : Confirm the defaults of the decidable criteria?** Plain title (RG-ST33-1.3: fewer than 3 letters after removing digits and punctuation, or one 20+ character token, is refused); command limit 200 characters on one line; locators `owner/repo#n` for a review and `owner/repo/runs/n` for a CI run. *Default: as written;* all are constants, easy to move.

**Q-ST33-3 : Until you can declare engaging operations (ST-44), should a draft or preprod gesture be refused?**
- (a) refused (nothing declared engaging yet), as written.
- (b) accepted.
- *Default: (a)*, the safe side; production and merge scopes work meanwhile.

**Q-ST33-5 : Where do you see refused deposits?** The cadre said "as a signal". A signal is shown, then marked read, by the next command of anyone, so the agent's own retry would consume it before you see it, and a module cannot write one. Chosen instead: a durable list, `arbitre agents refusal list` (the stack of ST-06 can read it later).
- (a) the durable list only.
- (b) the list plus a signal deposited from the CLI (small change in `main.rs`).
- *Default: (a).*
