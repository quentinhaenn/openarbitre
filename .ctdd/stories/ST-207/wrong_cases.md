# Wrong cases — ST-207 PR 1a

Each break applied to `crates/diff/src/interpret.rs`, the named test run, then restored.

## Review fixes (this pass)

| Fix | Break | Failing test |
|---|---|---|
| F-1 | drop the `path: None` refusal for fragment/excerpt | `f1_a_fragment_or_excerpt_without_a_path_is_withheld` |
| F-2 | range allowed on an item with no own range again | `f2_v10_range_only_on_an_item_that_has_a_range` |
| F-3 | remove `to_lowercase` (review M6) | `deny_list_withholds_each_listed_path` (rows `.ENV`, `Secrets.TOML`, `.Git/config`, `ID_RSA`) |
| F-5 | drop the duplicate-id check at build | `f5_duplicate_item_ids_fail_the_build` |
| F-5 | `validate` on a request without `items` panics again (reported as V2 instead of V1) | `f5_a_request_without_items_is_invalid_not_a_panic` |
| F-7 | unchecked `a + n` cost sum | `f7_a_cost_sum_overflow_is_unknown_not_a_panic` |

Rule chosen for F-2 (V10 says "inside the cited item's own range"): a `range` is accepted only on an item that has one (`context_excerpt`), bounded by it; on any other item (fragment, rationale, memory note, cycle doc) it is `V10` at `...evidence[i].range`. A fragment has a `line`, not a range, so there is nothing to lie inside.

## From review (07_review.md, M1-M10)

| # | Break | Failing test |
|---|---|---|
| M1 | `.env` prefix -> exact `.env` | `deny_list_withholds_each_listed_path` |
| M2 | V5 fragment membership check removed | 5 tests (`v5_*`, `v12_a_withheld_fragment_cannot_be_cited`, record mapping) |
| M3 | request cap `>` -> `>=` | `the_request_cap_is_200_000_bytes` |
| M4 | floor dropped | `floor_raises_...`, `i1_obeyed_injection_...` |
| M5 | floor lowers non-`Full` decisions | `floor_raises_a_full_zone_decision_to_high_and_never_lowers` |
| M6 | `to_lowercase` removed | survived in review; now killed (F-3 rows) |
| M7 | V10 range bound skipped | `v10_range_lies_inside_the_cited_excerpt` |
| M8 | memory-note kind gate off | 2 policy tests |
| M9 | V11 size cap off | `v11_the_answer_is_capped_at_262_144_bytes` |
| M10 | `measured` check off | `v7_measured_is_absent_or_false` |

## Questions for the pilot

- **F-4, deny-list (signed, not changed).** The signed list misses `id_ecdsa` and `id_dsa` (real private keys), and a directory named `.env/` (`.env/prod`: only the basename is tested for the `.env` prefix). Proposal: match `id_` + anything except `.pub`, and test `.env` as a path component too. Needs the pilot's signature on the list.
- **`Outcome::Failed.offline`.** A red test (`interpret_record.rs::failed`) constructs the field, so the ponytail cut (derive it from `id == "ai_unreachable"`) was NOT made. Cut it with the pilot's go to change that test.

## RG-ST207-22 amendment (deny-list: `id_ecdsa`, `id_dsa`, `.pub`, `.env` component)

| # | Wrong case | Caught by |
|---|---|---|
| M11 | code reverted to the signed list (no `id_ecdsa`/`id_dsa`, no `.pub`, `.env` not a component) | `deny_list_withholds_each_listed_path` red on `id_ecdsa` before the change |
| M12 | `.env` removed from `DENY_COMPONENTS` only | `deny_list_withholds_each_listed_path` red on `.env/key` |
