# ST-146: specs

- RG-146-1 `show` and `connection` both run `bind_done` then `mirror_write(read_bindings)`.
- RG-146-2 `draw_day` partitions the small items by `DrawItem.environment`; one daily block per `(date, environment)`, key `<date>/daily/<env>`, `Kind::Daily`; an item with no environment is `unknown_environment` as today.
- RG-146-3 `environment_of` still refuses a mixed block; with RG-146-2 a daily block never mixes.
- RG-146-4 `own_blocks` dedupes on `(account, id)`; `owner` maps `(account, id)` to the client; `OwnBlock.id` stays the Google id and `OwnBlock.environment` is set from the account.
- RG-146-5 `reconcile` groups own blocks by `(environment, key)` and wanted blocks by `(environment, key)`; own blocks with `environment: None` group under `None` and match only a wanted block of `None`.
- INV-146-1 `reconcile` never emits an op on an own block of an environment that has no wanted block and was not in the window.
- CASE-146-1 same key `2026-01-12/item-a` own in employer, wanted in personal: one `Delete` (the employer block), one `Create` (personal). CASE-146-2 same key own in both, wanted in both: no op. CASE-146-3 own employer daily + wanted personal daily same date: delete and create.
