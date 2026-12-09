# ST-115: devil's advocate (2026-12-09, all decided)

Targets: the plan alone; findings applied in `01_story.md`, `04_plan.md`.

## Blocking

1. **A PR can lower a zone for later PRs.** Strictest of base and head stops a PR lowering its own zone, but a new story `zones.toml` with `Gen=["crates/agents/**"]` merges as a lowering and the next PR sees it at base. Decision: summary key `zones_lowered` (AC-6): per file of the head tree, zone under head-only declarations vs zone under base-only declarations; paths whose zone went down are listed. Red tests T-1: the new story file case, the trimmed `scripts/full-paths.toml` case.
2. **The gate files must be Full.** The "Full by omission" claim is false: `crates/diff/src/rust/**` is Std today, and omission is one `zones.toml` away from `Gen`. Decision: `zones.rs`, `checkout.rs`, `lib.rs`, `summary.rs`, `bounds.rs` and `scripts/full-paths.toml` are listed in `scripts/full-paths.toml`, native in T-2 (AC-7). ST-115 lands FIRST among the chantier 2 PRs.
3. **The base is caller-chosen.** A lenient `base` defeats strictest-of-two. Decision: also take the zones at the tip of `default_base`; strictest of three (AC-5). Chantier 5: `prs.merge` recomputes the summary and never trusts the stored one (epic, Deferred).

## Also

- Glob: DP over segments, O(|p|·|s|); extra literals and the trailing-slash pattern in T-3.
- Wrong-case lines added for T-1, T-2 (and T-3 kept).
