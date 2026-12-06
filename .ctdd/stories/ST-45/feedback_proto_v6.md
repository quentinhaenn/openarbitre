# Quentin's feedback on throwaway prototype v6 (2026-12-06)

- Rewording accepted (Critical / Normal / Generic, Challenge, Test scaffold, "Steps by kind of code"), **except "Design" for the architecture step**: architecture is system design, design is the interface; two different things. The step stays "Architecture". Repository files and docs keep the C-TDD terms; the interface translates.
- **Sub-gestures (new need).** A gesture can hold a checklist of sub-steps (e.g. "click through the Touch ID prompt, the two merge paths, a stale request…"), each marked done or not, kept pinned in Quentin's visible scope until done, so they do not drown in a conversation.
- Checked by hand: stale request (found on a bulq-app merge), re-check works, dark theme and JetBrains Mono already in use.
- Wants to see the final wireframe before the ST-45 PR.
- **Frictions are real data (incident 2026-12-06).** Frictions captured in the prototype lived only in page state and were lost on a hot reload. Requirement for the real Inbox: a friction is written to the arbitre store (database) by the server at capture time, never kept only in the page; it then follows the pilot across devices once synchronization exists (lane M, after V1).
