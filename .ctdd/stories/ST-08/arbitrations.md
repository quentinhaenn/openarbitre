# Arbitrations for Quentin: ST-08

Defaults below are taken and the work continues; a different answer is cheap to apply.

## A-1 : What counts as a correction?
- **Question**: origin `fixed` comes from `plan.edit --minutes` and from `plan.add --minutes`; the store cannot tell them apart.
- **Options**: (a) every fixed duration; (b) only edits (needs a new stored marker, a format change).
- **Recommendation**: (a). A duration typed at creation is still the pilot's own estimate.

## A-2 : Editing the type of a proposed item
- **Question**: `plan.edit --type` on a `proposed` item resets to the type default (ST-05); should it propose from history?
- **Recommendation**: leave as is (no silent recompute, AMB-9); revisit if it is felt.

## A-3 : Weight of the default
- **Question**: the default counts as one observation next to the corrections, so one correction moves the proposal halfway.
- **Options**: (a) default as one observation; (b) latest correction wins.
- **Recommendation**: (a): matches RG-7.5 "se rapproche" and converges as corrections accumulate.

## Decision (pilot)
- **Decision (Quentin, 2026-12-07):** all defaults kept (A-1 to A-3).
