# ST-250 · Hand off one manual phase to Vibe

Hand-run Full at f34404bb. The pilot delegated DDD execution and reviews on 2026-12-29.
A hand-run phase should require no copying between terminals. The orchestrator owns the
transition, gives one bounded mandate to a fresh session and reads the proposal and costs
from a private directory. The helper never records a validation or advances a phase.

## Acceptance and design

- RG-1. Standalone local example `cargo run -p anvil --example vibe_handoff -- [--run]
  PHASE COPY FULL_HEAD MANDATE OUTPUT`. Preview is the default and makes no provider
  request or write. Explicit run is for trusted projects and an approved model budget
  only. No new installed command, action, dependency or store access.
- RG-2. The application policy in `anvil_agents::handoff` chooses `mistral-5-0-flash`
  for sheet, da, review and `mistral-5-0-nano` for skeleton, code. Reject other phases.
  Each request gets a fresh UUID v4, a phase-specific prompt including the expected head
  and a mandate of 1–65536 UTF-8 bytes. Reject blank mandates. Never resume or silently
  substitute a model. A proposal may include a patch. Applying or committing it is out
  of scope, as are retry, scheduling, authority to approve and model-driven routing.
- RG-3. Refuse an Anvil agent environment. Require a clean linked Git worktree root at
  the exact full commit before dispatch. Recheck after return. Refuse stale, dirty or
  unreadable state. This check is for drift, not an isolation boundary. Each role runs
  in a distinct copy prepared by the orchestrator. Never remove an existing directory.
- RG-4. Run Vibe once by argv in COPY, with fresh session id, explicit model and workdir,
  private prompt file, output directory, time and token limits, closed stdin, approval
  policy ask and a read-only tool allow-list. No trust override, shell tool, MCP access,
  ambient Anvil or GitHub credentials, process-wide environment mutation or arbitrary user
  flags. Retain only required runtime environment (HOME for the operator's Vibe config
  and PATH for tools). The operator must trust local Vibe config and project instructions.
  Cost accounting is observational. Tool selection is not an OS sandbox.
- RG-5. Privately create OUTPUT once outside the working copy (mode 0700 on Unix).
  Preserve mandate, session id, result and Vibe's export.json with metrics. Emit a short
  JSON receipt identifying phase, model, base, session, elapsed time and explicit outcome.
  A nonzero exit, absent or invalid export, empty proposal or changed tree cannot be a
  successful handoff. No status is evidence of completed work or a passed review.
- RG-6. Preserve existing Claude launch, role cards, validation gates, store, sandbox and
  seal logic. `machine::next_launch` consumes a pilot decision. A headless invocation has
  no faithful implementation of the observable resume/stop contract in `launcher.rs`.
  Keeping hand-run execution separate prevents a provider fallback from granting rights.

## Tasks and checks

1. DA. Challenge phase isolation, permissions, exit semantics, tool and path selection.
2. Skeleton. Add pure policy tests inline in `crates/agents/src/handoff.rs`, register it
   in `crates/agents/src/lib.rs`, exercise the adapter in
   `crates/cli/examples/vibe_handoff.rs` with a fake provider and disposable local Git.
   Cover every route, misbound or dirty worktree, output reuse, denied permissions,
   provider failure, missing export and successful proposal. Seal failing tests by commit.
3. Fresh coder. Fill in policy and adapter only. Use existing getrandom, serde_json and
   std::process::Command. Check the two test blocks against the seal. No provider call
   during checks. Demonstrate a wrong case. Run targeted anvil-agents lib handoff tests
   and anvil example tests, format and clippy under repository policy.
4. Independent review. Verify scope, guards, exact command and test evidence. Record
   whether a live provider was tried separately, without treating a fake run as live.
