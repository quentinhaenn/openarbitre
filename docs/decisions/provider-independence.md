# Decision: intelligence providers are interchangeable

- Date: 2026-12-21 · Decided by Quentin · Vision: [docs/positioning.md](../positioning.md).

## Decision

Anvil connects several providers, accounts and models at once, and assigns a model to each use independently. Contracts, facts, memory, proofs, mandates, guarantees and authority levels never depend on a provider: a better frontier or open-weight model improves Anvil without redefining a business rule or a guarantee.

- **Two capabilities, kept apart:** text generation and interpretation; agent sessions with tools, a working context and a mandate. A provider may offer one without the other.
- **Three connection modes:** an existing subscription through the provider's official mechanisms; pay-per-use API, only with explicit authorization and budget; local inference, with no data sent out.
- **Each connection states** its capabilities, availability, billing mode, known limits and the data categories it may receive.
- **Policies the architecture must allow:** local models for sensitive data; paid subscriptions first; no API billing without authorization; an economical default for routine work; the strongest models for complex arbitration; a different model family for an independent review when relevant; budgets per use, project and period; provenance and available usage kept with every result; a degraded mode when quotas run out or a provider is down.
- **No silent switch** between providers, accounts, billing modes or data scopes. A fallback needs the pilot's explicit authorization. An unknown cost stays unknown.
- **The narrator** works from structured facts and identified sources; it has no write authority, never changes a deterministic fact and never turns an interpretation into a declared intent. Its outputs are cached, invalidated when their sources or parameters change, and built incrementally where possible. Anvil's core works without any model.

## Delivery

Not a connector platform. The narration experiment on Decision Diff is the first ground: Haiku through the subscription, reusing ST-207's `Ai` port, with the Claude-specific dependencies listed. Then a second remote provider and a quantized local model (4B to 8B) on the same PRs, comparing French quality, fidelity, hallucinations and omissions, cold and warm latency, memory, impact on Rust builds and concurrent sessions, cost and limited-context behaviour, with caps on context, concurrency and residency. No model install or download without the pilot's authorization.
