# ST-86: UX note (phase 1b)

Plain words, one screen per question. Story ids in parentheses only. Text sketches, no image.

## Screen 1: What's left (default tab of Progress)

```
Progress   [What's left]  Epics  Gantt
Project: openarbitre          End: 2026-12-31 (edit)

v Cockpit            target 2026-12-20 (edit)   ON TIME, +2 days
  1 story left · 2 tasks left · 1 waiting for you
  Epic: Orchestration across projects
    Progress of each story (ST-52)              in progress
      Steps left : code (in progress), review (not started)
      Tasks left : T-2 write the reader, T-3 wire the screen
      Waiting for you : [Validate the sheet]
> V1                 no target (set)             done
```

- A milestone is a collapsible block; finished milestones collapse to one line `done`.
- Each unfinished story lists, in this order: what waits for the pilot (amber buttons), steps left, tasks left. Finished steps and tasks are not shown.
- A button opens the existing Needs you panel for that gesture; nothing new to learn.
- Empty states: "Nothing left in this milestone." / "No epic declared yet; orchestrating sessions declare them."
- The counts line is always visible, so "what is left" is answered without expanding anything.
- Filter: a project selector only. No search, no sort.

## Screen 2: dates

The date edit is an inline native date input beside each milestone and the project end, with a clear button. Verdict badges carry a word and an icon, never colour alone: `Ahead (+4 d)`, `On time (+1 d)`, `Late (-3 d)`, `No target`.

Late alert on the row, in plain words: "Cockpit is 3 days late. Progress of each story (ST-52) blocks it. It needs 7.5 h more than your capacity before 2026-12-20." The same line appears in Needs you, linking to the story. No "cut" suggestion (A-3).

Each forecast says how firm it is: "forecast from 7 finished stories" or "forecast from the plan's sizes (fewer than 3 finished)".

## Screen 3: Gantt (tab)

```
              Dec 08      Dec 15      Dec 22      Dec 29
Cockpit                         ◇ target   ◆ forecast
 Epic 2   ████ ST-50 ████ ▓▓▓ ST-52 ▓▓▓  ▒▒▒▒ ST-63 ▒▒▒▒
 Epic 3        ████ ST-23 ████   ▒▒▒▒▒▒▒
                       | today                   | end
```

Solid = done, hatched = forecast, coloured and labelled "critical" = critical path, hollow diamond = target, filled = forecast. A table of the same data sits under the chart (screen readers, keyboard). Hover or focus on a bar: story name, dates, "on the critical path".

Narrow window: the chart scrolls horizontally; What's left stays the primary view.
