# C · The Workshop — framing

[Workshop brief](../workshop.md) · [MVP orchestrator](../README.md) · Framing of 2026-12-19 on `main` at `225e5c23`, **consolidated** after the pilot chose direction G. Contracts synced on A 3.4 `a14819f2` and B 2.4 `cb9acab5` (on `main`) and the A × B × C review, concluded favourable (PR #487, `e3b80dce`). No product code changed.

| Document | What it settles |
|---|---|
| [01 Audit](01-audit.md) | What the current UI does, screen by screen, and why it reads as a generic dashboard |
| [02 References](02-references.md) | What to take, adapt or reject from T3 Code, Conductor, Zed, Stately, Kiro, Linear, Lovable, Rattle and tools outside dev |
| [03 Requirements](03-requirements.md) | C's testable requirements: Needs you, the frame, review by decision (six notions, generic renderer, persistent refusals), the Bench, laws (one surface to read and edit), Knowledge and documents, identity, measures |
| [04 Information architecture](04-information-architecture.md) | Four places (Needs you, Work, Laws, Knowledge), the units (ask, decision, rule), the frame and its four layers, the review, the Bench, the law reader and editor |
| [05 Design system](05-design-system.md) | G as the reference (iron and vellum, the seam, treatments G1–G3), roles, type, runes, `.law` highlighting, components, libraries |
| [06 Prototype](06-prototypes/README.md) | G, the single reference prototype, on fictional data, with the degraded scenarios and the kit's specimen |
| [07 Breakdown](07-breakdown.md) | One epic, six MVP stories and one after the study, feasibility, the pilot's short list of arbitrations |
| [08 Contracts](08-contracts.md) | What C needs from A, B and the engine: producer, data or action, consumer, availability, degraded behaviour, open question |
| [09 Review answers](09-review-answers.md) | One answer per objection of the three independent review passes (DA-C01 to DA-C26), the scenarios C-X01 to C-X10 as variants of S1–S5, and what stays open |

**The short version.** The current UI is organised by engine module, not by the pilot's questions. The proposal organises it in four places that answer four questions: what must I decide (Needs you), what is going on (Work), how must the product behave (Laws), how does it work and why (Knowledge). Attention goes to the ask; understanding goes to the decision, read at four depths (Gist, Behaviour, Grounds, Source), every statement in its register (fact, intent, Anvil's reading, unknown). A verdict always names its object and never stands for the merge.

**How it got here.** Round 1 proposed three directions; round 2 drew the identity from the logo and added a fourth; round 3 made two hybrids (E, F); round 4 applied two devil's-advocate reviews and cut the places to three; round 5 fused E and F into G. The pilot chose G, treatment G3, and brought Knowledge back into the MVP. Directions A to F are in git history at `00c61900`; their lessons are in 02, 04 and 05. The last pass synced the contracts on A 3.4 and B 2.4 and answered DA-C22 to DA-C26; the A × B × C review concluded favourable. The pilot validated the breakdown on 2026-12-20 (07, Pilot validation); the repository read is B's, in B.1 (XR-17).
