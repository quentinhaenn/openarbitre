# Decision: a session gains no right by dropping its identity

- Date: 2026-12-22 · Principle decided by the pilot, for the results (ST-224, ST-241) and the background Verify (ST-238) · Written once here; each action enters by a row of its own contract.

## The fact

A session Anvil starts proves itself with `ANVIL_SESSION` and `ANVIL_SESSION_TOKEN`. Without them its command is the same as the pilot's terminal. Anvil does not try to recognise a session that dropped them: its environment, its parent process and the page's HTTP headers can all be changed by the caller. Only two things prove something: a token, and the presence window (Touch ID).

## The rule

On an action **named below**, a caller that proves nothing has no more rights than a proven session. So the action takes one of two forms:

1. **No session may call it**: `pilot_only`. Every other caller is refused by the check that exists (`check_principal`), the page without the presence window included.
2. **Some sessions may call it**: the pilot, or a session proven and allowed by its role card or its enrolment. Any other caller is `identity_mismatch`.

| Action | Form | Contract |
|---|---|---|
| `agents.result.close` | 1 | ST-224 |
| `agents.result.await`, `agents.result.deliver` | 2 | ST-224, ST-241 |
| `agents.chantier.end` | 1 | ST-240 |
| `law.run.start` | 1, proposed | ST-238 |

Form 2 is written in one handler today (`result_as`, `wiring/agents_result.rs`). A second action of that form moves it to the dispatch.

## What does not change

Every other right of a terminal stays as it is: starting or stopping sessions, the shared memory, `law.verify` on the command line. On those, dropping the identity still gives more rights than keeping it. Closing them is a separate decision, action by action, because the pilot's own terminal uses them.

A related limit, read in the code and not tried: the presence window can end on the server a few seconds before the page knows it. An action that is not `pilot_only` and that the page sends in between (stopping or launching a session, `agents.reconcile`) is then judged and recorded as a terminal's, not as the pilot's. A `pilot_only` action is refused instead.
