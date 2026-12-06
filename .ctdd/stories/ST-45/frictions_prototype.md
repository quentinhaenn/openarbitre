# Frictions noted by Quentin while using the prototype (2026-12-06)

The first captures were lost (page state only, see feedback_proto_v6.md); re-dictated:

1. A Terminals entry at the bottom left of the sidebar, in addition to the top-bar button (which is good).
2. Count badges in the sidebar are not contrasted enough in the Tokyo Night theme (e.g. the "6" next to Pull requests).
3. Sidebar entries that carry a criticality (requests, PRs) could show a colour-coded breakdown instead of one count (critical red, high orange, medium yellow, low green, trivial blue). Agreed shape (Quentin, 2026-12-06): at most two badges in the sidebar, a red one counting critical + high ("look up now") and a grey one for the rest (e.g. "● 3  5"; only grey when nothing is urgent); the full breakdown on hover; inside lists each level keeps its colour with its icon and word. Five colours side by side would be noisy and hard for colour-blind eyes.

## Ideas for later (Quentin, 2026-12-06)

- Formal specification files (`.ctdd/cadre/formal/`, story specs) readable from the Knowledge base.
- A real C-TDD cycle editor with the compiler (US-33, Spec-NL `.law` / `.spec`).
- Ask each element directly (a story, a spec, a knowledge note, a session): an agent scoped to it.
- The whole project governance in one place.
- Collaborate as much as steer: the project at the centre, global knowledge linked to it.
- Explain any design element in place: e.g. on an ER diagram, ask "why this column / this foreign key" and get the decision record or knowledge note behind it, or an agent that answers where, when, why and who (provenance from decisions, attestations, PRs).
