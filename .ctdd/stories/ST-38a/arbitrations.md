# ST-38a: arbitrations for Quentin

Defaults (the recommendation) hold in specs and plan until you answer. Nothing below blocks phases 1 to 5; A1, A2, A6 block phase 6+.

## Decisions

### A1 : Role-in-phase refusal at launch, and what a "chantier" is today
- **Question**: AMB-35 (a) says a launch is refused if the role is not in the chantier's current phase. Chantiers and phases arrive with ST-39, after this story.
- **Options**: (a) ST-38a takes `chantier` and `role` as free text and leaves the phase check to ST-39 (one hook added there); (b) swap order, ST-39 first; (c) implement a minimal chantier record here.
- **Recommendation**: (a). Order of lane A is fixed (plan), (c) duplicates ST-39.
- **Why**: until ST-39 nothing can be out of phase; RG-32.2 is not live in V1 before it.

### A2 : Which settings does a launched session load (`--setting-sources`)
- **Question**: S7 left this to ST-38a (RG-26.7). A session started with no setting source ignores your user hooks and plugins (good) but also the project's checked-in permission rules (more prompts, so more "waiting for permission").
- **Options**: (a) none (S7 default, most isolated); (b) project only (the repository's checked-in settings: shared permission allowlist, no user hooks); (c) all (the session behaves like your interactive one).
- **Recommendation**: (b). Isolation from your personal hooks, fewer needless blocks.
- **Why**: I could not measure the effect without launching a session; the contract run (A6) checks it. Costs nothing to change later (one argument, asserted in a fixture test).

### A3 : Permission mode of launched sessions
- **Question**: a background session in `default` mode blocks on each unallowed tool call and waits for you (that is the alert this story builds). Other modes reduce that, at a cost in safety.
- **Options**: (a) always `default`, never a bypass mode (spec INV-ST38a-4); (b) allow `acceptEdits` per launch; (c) allow bypass in a sandbox.
- **Recommendation**: (a). How you answer a permission (attach in a terminal; a hook answering from the PWA is not tested, S7 "not exercised") is ST-38b's question.
- **Why**: tightening later is a refusal, loosening later is an arbitration; start closed.

### A4 : "Fresh" means our reading time, not the tool's
- **Question**: `agents --json` carries no timestamp, so a session the tool still calls "busy" but that hung stays `active` as long as the tool says so. The tool's own timestamp is in an undocumented file (`~/.claude/sessions/<pid>.json`, `statusUpdatedAt`).
- **Options**: (a) read only `agents --json`, show "freshness of the tool's own report" as a **watched** rule on every session; (b) also read the pid file (true age, reads an undocumented file that may change).
- **Recommendation**: (a).
- **Why**: RG-26.5 says watched rather than silently lost; (b) can be added by an adapter-only change if a real hang is ever seen.

### A5 : How the pilot is warned of a permission wait
- **Question**: RG-26.2 says "pilot warned in under 60 s". No alert channel exists outside the PWA, and an interface design story follows.
- **Options**: (a) an `alert` on the session, readable by `agents.session.list` and the existing alert surface (store only); (b) plus a macOS notification from `serve`; (c) a push to the phone (after V1).
- **Recommendation**: (a) now, (b) as a small addition in the interface story.
- **Why**: no new screen here (your instruction); (b) is 10 lines but a product choice (sound, grouping, do-not-disturb).

### A6 : Accord for the local contract run, and its limits
- **Question**: the Claude Code adapter contract test runs on your Mac with your login (plan "Accord d'exécution", soirée 11); also settles A2 and the cost of one `claude agents --json` call.
- **Options**: (a) yes: one session on a scratch trusted repo, cheapest model, low effort, `--max-budget-usd 0.10`, stopped and purged afterwards (S7 spent about $0.30 for ten); (b) no, fixtures only (R-3 stays open, adapter unproven).
- **Recommendation**: (a), when T-7 is merged.
- **Why**: the adapter is the highest-risk dependency (R-14); fixtures from one day and one version prove nothing about the next release.

### A7 : A session starting or stopping another
- **Question**: RG-26.5 lets a session start another (cap `N_sessions`). Spec adds two guards you did not ask for: (i) a sandboxed session cannot start one without sandbox; (ii) stop is allowed to the pilot or a session of the same chantier.
- **Options**: (a) both guards; (b) none (a session may do anything the pilot may, RG-25.12 closed list); (c) launch by the pilot only (contradicts RG-26.5).
- **Recommendation**: (a).
- **Why**: costs two refusal ids; prevents a sandbox escape by one call and a cross-chantier kill. Stop could also become pilot-only (add it to the closed list, a spec amendment).

## Minor points (defaults hold, answer only to change)
- **M1** `N_sessions = 4`, `A_session = 30 s`, poll period 10 s, read timeout 8 s. `refresh.rs` runs every 30 s, which would age every state to unknown, so ST-38a adds its own loop beside it (one line).
- **M2** The pilot sets `N_sessions` and the default sandbox by a pilot-only action only; no settings-screen field (interface story).
- **M3** The token travels in `ARBITRE_SESSION_TOKEN`, read by the agents wiring from the environment; `Context` (frozen core) is not amended. Alternative: add a field to `Context`, a foundation amendment (+1 PR).
- **M4** Trust: no check of `~/.claude.json`; the adapter reports `repo_not_trusted` from the tool's own refusal text, with the one-time instruction (S7 arbitration 2026-12-05). Project declaration (ST-41/42) owns the gesture.
- **M5** Copy base: input `base`, default the repository's head at launch; a review of a given branch passes it.
- **M6** `model_effective` stays `unknown` for background sessions (S7: only banner or transcript).
- **M7** "Answer not delivered" alert of RG-21.8 left to ST-44/ST-38b; here only "session introuvable" and the kept gestures.
- **M8** A crash between creating the record and the tool launch leaves a record without tool reference and a copy; listed `unknown`, cleaned by ST-39 (`ponytail:` ceiling).
- **M9** Sandbox on: the card states the `/tmp` write hole (accepted 2026-12-05); a sandboxed session also writes `.claude/.cc-writes/` in its copy, ignored from the copy's git status by an exclude entry (to confirm in the contract run).
- **M10** Interface: no screen designed. Minimum shown through the catalogue (`agents.session.list`): state, chantier, role, models, sandbox, watched rules, alert. **Flag for the interface story**: session card (state, watched list, `/tmp` note), alert list entry "waiting for permission" and "session introuvable", cap setting field.

## Quentin's answers (2026-12-06)

All recommendations accepted: A1 to A7 (A6: the local contract run is allowed, one session, cheapest model, low effort, $0.10 cap) and M1 (own 10 s session loop beside the 30 s source loop). Minor points M2 to M10: defaults taken.
