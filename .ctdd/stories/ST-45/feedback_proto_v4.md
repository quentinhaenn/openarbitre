# Quentin's feedback on throwaway prototype v4 (2026-12-06)

Overall: "really better", "a real agentic governance interface". Further improvements will come from use.

- **Per-task tracking is a real gap (process bug).** Plans record no per-task status today, so the story screen can only mark tasks done when the PR merges. Needed to dig deep, and to review a plan before any code is sent. Backend/process need: each task's status written by the implementing agent as it goes (source shared by Quentin and the agent), and a plan review step visible as "waiting for you" before implementation.
- **Integrated friction inbox.** Capture frictions and needs while using the interface, feeding a list of frictions and needs directly (to triage into the backlog).
- **Pull request click:** open a short summary of the PR's decisions (decision diff, US-16/17) first, with "Open on GitHub" from there, rather than going to GitHub directly.
- **V2, C-TDD compiler in the interface:** already framed as US-33 (`.ctdd/cadre/01_story.md`, QD-5 answer: the app runs the compiler and shows its verdict per chantier like a CI result; out of V1, specified once the compiler has a repository) and in the Spec-NL / `.law` discussion to compile at the end of sprint v4.1.
