# Quentin's feedback on throwaway prototype v1 (2026-12-06)

Overall: "rustic", ugly; looks like a Sphinx documentation page. The main page feels empty.

## Information architecture
- **Overview home**: the big KPIs, the general (out-of-project) chat, and one card per project to enter it.
- **Project = global navigation context.** Once in a project, every screen is scoped to it.
- Main screen of a project: the top gestures, plus a reminder of which sessions are running in this project.
- The separate Sessions screen is superfluous as a screen; keep an overview of waiting/idle sessions somewhere, to kill or clean them.
- Merge screen redundant with the gesture list as it is. Replace with: the list of PRs assigned to me, one click to open on GitHub, and a tag naming the session that holds each PR. The two merge gestures do not need their own screen.

## Gesture card
- Click a card: a side panel with the wider context of the request, and richer options than a few words.
- From a gesture, enter the session that asked for it.
- Project knowledge from a gesture: links to the knowledge that concerns this gesture (not a bare "what does X know" page). A knowledge page with its own agent to ask questions: maybe, rather V2.

## Today / calendar
- The day's calendar is missing from Today.
- Drag and drop in both the list and the calendar.
- Capacity: set it, raise or lower it.

## Settings
- Missing: number of tasks (parallel sessions) and the thinking level of the chosen model.
- No dropdown selector at the top left: a profile icon instead (like a Google account avatar).
