# Decision ST-38b: roles, resume and the pushed reply

- Date: 2026-12-06 · Story: ST-38b · Sources: `.ctdd/stories/ST-38b/` (specs v2, archi, plan v2, arbitrations A-1 to A-9 answered 2026-12-06, DA review, `07_review.md`).
- Status: adopted, **except the live facts** (section "Contract run"): they are known from S7's pasted output and fixtures until Quentin runs `agents_wake_live`. Code comments point here; this file holds the *why*.

## Shape

Pure rules in `arbitre-agents`: `role.rs` (declaration, validation, `model_matches`, `gap`) and `wake.rs` (resume checks, push text, delivery plan, retry and alert rules). The `Launcher` port grows `resume` and `effective_model`; the Claude Code adapter implements both. Wiring: `agents_role.rs` (declarations), `agents_wake.rs` (resume, attach, send, push list, the answer scan, the delivery tick), edits to `agents_session.rs` (launch reads the role, the poll reads the effective model and the conversation id). `arbitre.item.where` is a read-only action of the foundation over the same reading as `arbitre.item.list`.

- **The session id is the identity, the tool reference is a mutable field.** Gestures and the work item name `s-...`; a resume that changes the tool reference writes one link and nothing else. Re-pointing every gesture would touch each record and break half way on a crash; with the id as identity, "the gestures of the old conversation are the new one's" is a property. A copy started by the tool (the session was running) is a link by `launcher`; a conversation resumed outside OpenArbitre stays unlinked and the pilot attaches it (`attach`, candidates by working directory). No automatic link by name or directory (A-5): a wrong one silently moves gestures to another conversation.
- **A push is a notice, the read route stays the truth.** The text carries the reading's own `next` line; no answer exists only in a pushed message, so a lost push is harmless and ST-44's `agents reply` is unchanged.
- **Queue by scan, not by hook.** The scan of answer states (`authorized`, `answered`, `sent_back`) runs in the existing 10 s tick: no edit to `grant`, `send-back` or `item.choose`. A baseline record (`agents/push-since/device`) makes the first scan mark existing answers `skipped`, so history is never replayed. Cost: a read of the gestures of living carriers every tick, only when the launcher can push.
- **Stop then resume, idle only.** Claude Code has no supported way to put text in a running session (below). A push is delivered only to an idle (after a fresh read, then `stop`) or stopped session; a working, blocked or unknown one waits and the read route serves it at once. Resuming a running session would fork the conversation (a copy). A human attached in a terminal looks idle to the tool and would be disconnected: a stated ceiling.
- **The stop of a push ignores `copy_in_use`.** That guard protects a copy from being returned while a go is authorized in it; the answer being pushed is often that very go, and the stop is followed at once by the wake of the same conversation. `deliver` calls `launcher.stop` directly.
- **A resume reserves the session before the tool is called.** Under the launch lock the checks run (copy, phase, cap with the others), the stored state becomes `unknown` (live, so the cap holds) and `resuming` is stamped; the poll skips a session for 120 s after the stamp, so it cannot write the old `stopped` over the reservation. A refusing tool restores the state; a crash leaves a stamp that expires by itself.
- **One model per role.** A declaration is a record read at launch (no cache); the launch input has no `model` (A-3). Amended by ST-251: a launch may give its own `model`, which says which tool runs it ([`vibe-headless.md`](vibe-headless.md)). The effective model comes from the conversation's transcript tail (last 64 KB, last own assistant line, subagent and `<synthetic>` lines ignored), fail-soft: an undocumented format, so a miss keeps the last value and never raises a gap. It replaces itself the day `claude agents --json` carries the model.
- **Sandbox follows the parent** (input, else the proven caller's, else the setting): a child never gets a weaker sandbox than its caller, and an unsandboxed parent's choice wins over a sandboxed default.

## Is there a supported push into a running session? (A-2, checked 2026-12-06, Claude Code 2.1.337; re-checked 2026-12-07, unchanged)

No. Read: agent view, cross-session messaging, channels, channels reference. The 2026-12-07 re-check (`.ctdd/stories/ST-38b/arbitrations.md`) found the inbox socket's auth line and `/status` path documented, the message format still not.

| Route | Verdict |
|---|---|
| Agent view peek panel | a reply joins the session's queue, `/stop` stops it; interactive terminal UI only |
| Channels | research preview; a custom channel needs `--dangerously-load-development-channels` and a confirmation dialog, which is ignored in non-interactive mode; organisation policy `channelsEnabled`; `--bg` not stated |
| Cross-session messaging (`SendMessage`) | the sender is a Claude session: a helper session was rejected (token cost) |
| Inbox socket | documented (path in `CLAUDE_CODE_MESSAGING_SOCKET`, optional `{"type":"auth","token":...}` line) but not the message format after it, nor how an outside process finds the path |
| `claude --bg --resume <id> "<prompt>"` | documented; what this story uses |

To watch: the day the inbox socket's message format is documented, a push to a *busy* session becomes possible (`Capability::ReplyToBusy` is already in the port, declared by no launcher) and the adapter is the only place that changes.

## The store ST-43 and ST-50 read

`agents.role.list`, `agents.session.list` (`model_source`, `model_effective`, `model_gap`, `parent`, `links`, `pending_replies`, the watched rules) and `agents.push.list`; never the raw fields, which are add-only. Records: `agents/role/<role>`, `agents/push/<key>`, `agents/push-since/device`; session fields `tool_session`, `parent`, `model_source`, `model_effective`, `gap`, `links`, `resuming`.

- **ST-50** sends the pilot's chat message with `agents.session.send` and shows its state from `agents.push.list`. The orchestrator is a role like any other. Two things are ST-50's: its exemption from `N_sessions`, and its phase check: a work item with no stored record is not gated, so the orchestrator's pseudo work item must have none, or a push to it is refused with `phase_role_refused`. A chat message to a working session waits; show `pending` and say why.
- **ST-43** adds fallback models as fields of the role record (add-only); the effective-model read is how a switch is seen.

## Contract run (A-6): pending

`crates/cli/tests/agents_wake_live.rs` (`#[ignore]`, at most three sessions, $0.10 each). To record here after the run: the wording of a wake and of a copy; the positional message accepted; whether a copy keeps `--name` and `--settings` (decides the watched rule "identity after a resume"); the model read from the transcript; `stop` on an idle session; `--bg` with the sandbox. If the run contradicts S7, the adapter and its fixtures (`resume_same.txt`, `resume_copy.txt`) change, and that rule.

## Actions the interface offers (ST-36, ST-45, ST-52)

Pilot only (absent from the CLI and the tool server): `agents.role.set`, `agents.session.attach`, `agents.session.send`. Open: `agents.role.list`, `agents.session.resume`, `.unlinked`, `agents.push.list` (a proven session sees its own rows without the text), `arbitre.item.where`. An interface needs: a role table (set), a session card with links, `gap`, pending replies and the watched row "identity after a resume", an attach picker fed by `unlinked`, a resume button, a send-message box feeding `send` with `push list` as the delivery state.

## Ceilings kept

A delivery blocks the tick up to the adapter's timeouts (stop 15 s, wake 60 s); the tick reads the tool again afterwards. `attach` holds the launch lock across one tool read (8 s at most). A push is at least once: a crash after the wake and before the record is written delivers the notice again (its key ends the text). Pending pushes need `serve` (or a manual `agents session refresh`) running. A role declaration cannot be deleted.
- ST-221: a resume whose process started but whose delivery is uncertain (timeout, unreadable output, exit 0 with an unrecognised answer) is kept as an `unconfirmed` push, never retried; the pilot settles it with `agents.push.resolve`. Contract: `docs/contract/ST-221.md`.
