# ST-249 review

Independent static review covered f34404bb through 7a5bb5c3 and then the complete
delta through 189ce345. The second pass found no remaining blocker. The delegated
orchestrator owns the acceptance and the checks below. No personal pilot signature.

## Findings and disposition

- The old closure fixtures simulate a recorded outcome. A new test calls the actual
  production adapter for false, absent and true on the same eligible work item.
  Removing the check let the first call end the item and the new test failed.
  The original assertions remain unchanged.
- The CLI still distinguishes a declared sheet path from a code path subject to an
  effective Full classification. A Full default cannot supply missing sheet coverage.
  The same helper handles the existing CLI tests and the live submission path.
- Keep the remote result visible when writing its fact fails. Only another read of
  the same merged PR with matching locator, head, branch and merge SHA justifies one
  more local write. Persistent failure returns recorded=false and leaves the work
  item open. No second merge, durable retry daemon or atomicity across GitHub and SQL.
- An action is routed once at the module boundary. Cross-domain joins use typed
  inputs where the values are known. Prior sandbox and store-location guards and
  output validation stay common to all routes. Closure receives the actual principal.

## What stays in wiring

| Boundary | Domain owner | Adapter responsibilities retained |
|---|---|---|
| Caller and grant | agents identity, session, pilot and app/grant | Environment, SHA-256 token encoding with the existing CLI dependency, store reads, clock and conversion to stable action errors |
| Phases and observation | agents app/submit, app/observe and shown | Git and launcher I/O, path observations from diff, lock handles, record codecs and atomic batch application |
| Review and merge | diff review and gate, prs app, agents app/merge_close | Namespace reads, lock lifetime, live forge and repository adapters, receipt serialization and post-merge dispatch |
| Laws | ctdd lock | Read actual lock records and files, execute sealed builds and return diagnostics |
| Knowledge | memory kg | Read graph snapshots, allocate identifiers and persist the selected evidence |
| Calendar | plan calsnap | Google account and event deduplication, key-to-environment mapping, explicit Agenda write binding and transport |

This removes 765 net lines from the changed non-test wiring files. This is a count
of file deltas. It cannot measure remaining policy. Further per-file extractions are
incremental. No shared validator was introduced across unrelated vocabularies.

## Evidence

- 19 domain witnesses failed at their stubs. The original 11 sealed domain blocks
  match 701a35d1. Supplemental test commit 99133b2b only adds coverage.
- In one temporary batch, twelve incorrect rules across both stories caused 14 of
  21 focused library tests to fail, including stale overrides, changed evidence,
  missing coverage, released sessions and retargeted grants. Restored before checks.
- See the PR for the tested tree, suite results and exclusions.

## Fixture isolation

The integrated run with no ambient ANVIL_STORE found four unexpected system blockers.
The CLI test factory had provided a data directory but no Review reader. Delivery
then tried to select the default store and reported unknown rejections, as designed
when reads fail. The four constructors now use the same StoreReviews implementation
against each scenario's own SQLite path. Independent review covered all nine added
lines. Neither production behavior nor any existing assertion changed. The 36 committed
chantier view fixtures and their canonical byte comparisons remain the reference.
