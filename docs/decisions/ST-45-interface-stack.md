# Decision ST-45: the pilot interface is rebuilt in React, not Leptos

- Date: 2026-12-06 · Story: ST-45 · Sources: `.ctdd/stories/ST-45/` (story, prototype feedback v1 to v4, adversarial review of v5), decision ST-35 (`ST-35-serve.md`).
- Status: adopted by Quentin (2026-12-06). Foundation amendment: Node and npm become a build tool of `crates/web` (CONTRIBUTING, "A new shared dependency … is a foundation amendment").

## Context

ST-35 chose Leptos (Rust compiled to wasm) for the PWA: fast, light, installable, portable. The ST-45 design iterations were run on a throwaway Vite + React + TypeScript prototype with Tailwind and Radix/shadcn-style components; five iterations in one afternoon converged on an interface Quentin finds usable, where the Leptos version was judged ugly and unclear.

## Why React

- **The ST-35 reasons hold for both.** Installability comes from the PWA manifest and service worker, not the framework. Both produce static files served by `arbitre serve`, so both run in any browser. Bundle sizes are of the same order once compressed. Runtime speed shows no sensible difference at this scale.
- **The interface is a thin, moving layer.** All logic lives in the foundation (`AGENTS.md`); the interface only wires actions to the API and shares almost no code with the engine. The real value is the engine, the CLI and the MCP server. The interface will change a lot with use (friction inbox), so the cheapest stack to change wins.
- **Iteration speed and components.** React has mature component, drag-and-drop and terminal libraries that Leptos lacks at the same level, and agents write it well (the prototype is the evidence).

## What it costs, and the guard rails

- **Node and npm to build the interface.** The built files stay committed (as `crates/web/dist` is today), so neither CI nor a user needs Node; only whoever changes the interface does. CI checks that the committed build matches the sources when the interface changes.
- **Supply chain.** npm widens the attack surface of a tool that holds the pilot's authorizations. Rules: a lockfile committed, exact versions, few dependencies (each one justified in the PR, like a Rust dependency), no install scripts (`ignore-scripts`), Aikido device protection on the machine.
- **Two languages.** The API contract stays the action catalogue; types are written on the TypeScript side from it, not shared.

## Not done here

The rebuild itself: it follows the ST-45 wireframe screen by screen, each screen landing with the backend story it needs (the adversarial review orders screens by "could be real soonest"). The Leptos crate stays until the React interface covers its screens, then is removed.
