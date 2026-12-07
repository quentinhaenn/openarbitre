# Specs: ST-08

Refines RG-7.5 and RG-7.6 (closes their `[À DÉFINIR]`); defaults (MANQUE-5) already live in `default_duration` (RG-ST05-2.2).

- **RG-ST08-1 (tokens).** A title's tokens are its maximal runs of alphanumeric characters, lowercased, accents folded to the base letter (`àâä`, `çé èêë`, `îï`, `ñ`, `ôö`, `ùûü`, `ÿ`; `œ` to `oe`, `æ` to `ae`), as a set.
- **RG-ST08-2 (similar).** `similar(k1,t1,k2,t2) ⇔ k1 = k2 ∧ A,B nonempty ∧ 2·|A∩B| ≥ |A∪B|` (Jaccard at least 1/2). Symmetric, deterministic, no AI. "relire le contrat" and "relire le contrat de Y" (3/5) match; "relire le contrat" and "relire le brief" (2/4) match at the boundary; "envoyer le devis" and "relire le contrat" (0/6) do not.
- **RG-ST08-3 (history).** The corrections are the pilot's work items, not deleted, with origin `fixed`: `(type, title, duration)`.
- **RG-ST08-4 (proposal).** With `S` the durations of the similar corrections and `n = |S|`: `propose = round_half_up((default(kind) + Σ S) / (n + 1))`; `n = 0` gives the default (RG-7.4). Adding a correction `d` gives a convex combination of the old proposal and `d`, so it lands between them (RG-7.5, PROP-11); rounding is monotone and the bounds are integers.
- **RG-ST08-5 (when).** Only at `plan.add` without `minutes`; the result is stored as `proposed`. Nothing recomputes a stored duration (AMB-9). A `fixed` duration is written only by `plan.add --minutes` and `plan.edit --minutes` (RG-7.3).

Cases: 1 no history, default; 2 one similar correction on a gesture 30 to 120, next proposal 75; 3 similar title, other type: default; 4 dissimilar title: default; 5 case and accents ("Relire LE contrât" similar to "relire le contrat"); 6 symmetric; 7 empty or punctuation-only title: never similar; 8 `proposed` items are not corrections; 9 a fixed item edited to another type keeps its duration; 10 generator: PROP-11 and convergence on random histories.
