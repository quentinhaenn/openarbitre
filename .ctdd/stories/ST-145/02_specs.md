# ST-145: specs

- RG-145-1 `plan.capacity.show` input is `[environment: enum employer|personal, optional]`; output is `minutes` plus the seven weekday words, all required, nothing else.
- RG-145-2 Absent `environment` is `employer` (unchanged, `environment_of`).
- RG-145-3 `revalidate` decodes `minutes` of a settings record by its id: `capacity-personal` with `decode_day_capacity`, any other with `decode_capacity`.
- RG-145-4 `accept` on an item whose `proposal_to` is `story`, `backlog` or `drop` writes `status` to it in the same apply as the text and ref; `drop` is then terminal as for `triage`; no `proposal_to`: status stays `new`.
- INV-145-1 The shown output equals its declared schema (`output_mismatch` never fires on `capacity.show`).
- CASE-145-1 `{}` on `capacity.show`: employer, minutes 360 when unset. CASE-145-2 `{environment:"personal"}` unset: all zeros. CASE-145-3 `{environment:"x"}`: `input_invalid`.
