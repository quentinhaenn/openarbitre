# ST-220 phase 8 review (independent reviewer, one pass)

Verdict: no blocking issue. Fixed in this PR: withdrawn "still owed" only when a refusal exists; "N decisions to review" instead of an asserted zero; unknown evidence kinds read unknown (only `resolved` is "not a fact"); inert verdict buttons are `disabled` and not primary; keyboard focus follows "go to decision"; dead fields removed; "partial" without limits says "no reason given".
Left, with reason: RC-R3 collapsed mechanical list (fixtures hold none), full-diff path (wiring PR), inline styles to classes (polish), no render test of ReviewG3 (no DOM test harness in the UI; the model is tested, the screen was checked in headless Chrome at 1440 and 390), focus-visible rules rely on the shell style.
Ponytail lens: `bump` and dead fields deleted.
