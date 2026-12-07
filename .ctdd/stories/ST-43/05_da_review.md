# Devil's Advocate review: ST-43, Seeing usage limits coming (reduced scope)

Phase 5 applied by hand: the `devil-advocate` skill returned instructions only; its 7 axes and severities were followed. Same author as phases 1 to 4 (one agent session), so the review is anchored on the design; findings come from re-reading the specs against the status line documentation (`03_archi.md`), S7, and the code (`write_files`, `call.rs` identity, `main.rs`, `store.tsx`, existing tests). The review of the superseded v2 (wake and fallback design, commit `a3f58ba`) is in that commit and is not repeated.

## Iteration 1 (specs v3, plan v3): BLOCKED

### [BLOCKING] F-1 : The only gauge source is rejected on an assumption nobody checked
- **Axis**: Cohérence, Cas d'erreur. **Source**: specs RG-ST43-1.4 ("no proof → `identity_required`, nothing written") against its own text ("and of the pilot"); `03_archi.md` facts (the command runs in the session's environment) — S7 Q5 verified `env` delivery for **hooks**, never for `statusLine`; `crates/cli/src/call.rs` `caller` (no `ARBITRE_SESSION` is the pilot's call, not an anonymous one). **Tasks**: T-2, T-3.
- **Description**: if the tool does not hand the session's `env` to the status line command, every report arrives without identity. The spec refuses it, so the single source of the gauges is silently dead even where the tool does run the command. And the rule contradicts the system's own model, where an identity-less call is the pilot.
- **Proof**: matrix row 16 expects `identity_required` for a bare process; the same process is legitimately the pilot in every other action; the spec has no row for "command runs, `env` missing".

### [MAJOR] F-2 : A late report overwrites a newer window; a past window is stored
- **Axis**: Edge cases, Cohérence. **Source**: specs RG-ST43-1.2 ("a report replaces a window's fields iff it gives that window"), RG-ST43-1.1 (`resets_at ≥ now - 1 h` accepted), row 30; status line docs ("Claude Code drops a window once its `resets_at` time passes"). **Tasks**: T-1, T-2.
- **Description**: a session that was idle through a reset and reports from its previous window (or a lagging parallel session) replaces the stored current window with an older one; a stored past window then reads `Reset` although a newer one was seen. Row 30 stores a window already past its reset, which has no value.
- **Proof**: CONFLIT-2 accepts "seconds" of lag, but nothing bounds the case of a whole window; two sessions straddling a reset produce it.

### [MAJOR] F-3 : Sandboxed sessions are not covered
- **Axis**: Cas d'erreur. **Source**: S7 Q3 (the sandbox refuses writes under `$HOME` outside the cwd; `/tmp` stays writable), specs RG-ST43-1.5; `write_files` (sandbox is a per-session setting). **Tasks**: T-3, T-8.
- **Description**: whether the status line command runs inside the Bash sandbox is not documented. If it does, the store write is refused for every sandboxed session; the spec says nothing and the live cases list does not test it.
- **Proof**: no matrix row, no live case with `sandbox` on.

### [MINOR] F-4 : The 64 KiB bound may be below a real payload
- **Axis**: Cas d'erreur. **Source**: specs RG-ST43-1.1, 1.5; status line docs (the object also carries workspace, git, cost, context and prompt-cache data, sizes not stated). **Tasks**: T-1, T-3.
- **Description**: a payload over the bound is refused as a whole, so the feature would die on a size nobody measured.

### [MINOR] F-5 : A write per assistant message
- **Axis**: Over/Under-engineering. **Source**: specs RG-ST43-1.2; `store.tsx` (reads re-run on every store change); status line docs (the command runs on each new assistant message). **Tasks**: T-2, T-5.
- **Description**: identical readings rewrite the record at message rate and re-trigger every read in the interface for nothing.

### [MINOR] F-6 : An alert banner on every screen with no way to hide it
- **Axis**: Complétude. **Source**: specs RG-ST43-2.2 (read-only), RG-ST43-4.3 (banner until the window resets, up to 5 hours). **Tasks**: T-5.
- **Description**: a banner that cannot be dismissed on every screen for hours is an interface defect, though a stored acknowledge was rightly not asked for.

## Axes sans faille détectée
- Complétude: AC-1.1 to AC-4.4 each have a rule and a matrix row; the frame's RG-31.2 (θ, once per period) and RG-31.6 (unexposed limit: marked) are covered; RG-31.3 and PROP-56 are explicitly moved to BL-6.
- Sécurité: no raw payload is stored or echoed; the kind from the transcript is bounded to `[a-z0-9_]{1,32}`; the report writes only two record families (PROP-ST43-3); the user's settings are never read or written.
- Régressions: `write_files` adds one key; existing tests assert the settings with `contains`; the watched-rules tests that change are named (T-1).

## Recommendation
Return to the Specificateur and Planner for F-1 to F-3. F-4 to F-6 in the revision.

## Iteration 2 (specs v4, plan v4): PASSE AVEC RÉSERVES

- F-1: RG-ST43-1.4 now treats no identity as the pilot's call (accepted, `session` empty) and keeps `identity_mismatch` for a wrong token; row 16 rewritten; RG-ST43-1.5 states the unverified `env` delivery and sends it to the live run. Resolved.
- F-2: a report replaces a window only if its `resets_at` is not earlier than the stored one (row 16b); a window already past its reset is ignored at validation (row 30, INV-ST43-1 and rows 5 updated). Resolved.
- F-3: RG-ST43-1.5 names the sandbox case (command exits 0, gauge stays `Unavailable`); T-8's live case now includes sandbox on. Resolved.
- F-4: bound raised to 262 144 bytes (RG-ST43-1.1, 1.5, rows, plan). Resolved.
- F-5: an unchanged reading under 60 s writes nothing (RG-ST43-1.2, row 16c). Resolved.
- F-6: banners can be hidden in the page (RG-ST43-4.3). Resolved.

### [MINOR] F-7 : The 60 s no-write rule delays the "age" display
- **Axis**: Cohérence. **Source**: RG-ST43-1.2 (60 s), RG-ST43-1.3 (`old` at 15 min). **Description**: a reading's `read_at` may be up to 60 s behind the last report; the age shown is therefore an upper bound by at most a minute, against a 15 min threshold. Accepted; stated in `docs/decisions/ST-43-usage.md` (T-8).

### [MINOR] F-8 : An alert for a window first seen already above 80 %
- **Axis**: Edge cases. **Source**: RG-ST43-2.1, row 24. **Description**: the first report after a restart of sessions, in a window already at 90 %, raises an alert about a state the pilot may have seen. Intended (the pilot cannot know otherwise); noted.

### Axes sans faille détectée (iteration 2)
- Cohérence: the rules for identity, window replacement and validation no longer contradict each other; the fallback source (hits) stays independent (RG-ST43-3.5).
- Over-engineering: nothing added; the revision removed the identity refusal and the past-window storage.

Verdict: **PASSE AVEC RÉSERVES**; no iteration 3. Reservations F-7, F-8 accepted.
