# What notifies (AC-8.1)

Closed list: nothing else notifies. Each kind shows in the bell and, if enabled, as a browser notification while the page is open in a tab (push to a closed page is a later story, Q-ST45-4). Each kind can be muted in Settings › Notifications or from the bell ("Mute this kind"); the choice is kept.

| # | Kind | When | Opens (AC-8.2) |
|---|---|---|---|
| 1 | You are named reviewer | A pull request names you reviewer or assignee. | The PR panel of that pull request. |
| 2 | A session waits for you | A session waits for your permission or your answer. | Its request in Needs you. |
| 3 | The orchestrator asks a decision | A decision or a plan review from a project orchestrator. | Its request (and from there its story). |
| 4 | A run failed or its outcome is unknown | After a go, the executor reports a failure or lost contact during the run. | The request with its outcome. |
| 5 | A request no longer matches its source | A PR got merged or a ticket closed elsewhere. | The request, to re-check or dismiss it. |
| 6 | A session went silent | No sign of life for 30 min while it should be working (possibly stuck). | The Sessions panel on that session. |
| 7 | A session went idle | Nothing left to do for 30 min; it can be cleaned up. | The Sessions panel on that session. |

Not notified on purpose: new own tasks, knowledge updates, merges you did yourself, a session working normally.

Backend: none of this exists yet (no notifications story). Sources: gesture list and outcomes (ST-33, ST-37), session states (ST-38a), reconciliation (ST-34), forge reading for reviewer-named (new).
