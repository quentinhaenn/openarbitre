# Revue Devil's Advocate — OpenArbitre, cadre global (découpe en stories), plan v3

- Inputs : `01_story.md`, `02_specs.md`, `04_plan.md` (v3) ; contexte `03_archi.md`, `~/.claude/commands/orchestrateur.md` ; revue précédente `history/05_da_review_v2.md`. Les sections « Arbitrages de Quentin » de 01, 02, 03 et de la revue v2 (F-10) font foi.
- Consigne de Quentin, appliquée ici : le plan ne date aucun jalon au-delà de ST-04. Cette revue ne le reproche pas. Elle vérifie que le recalibrage est exécutable et que l'ordonnancement respecte le plafond.
- Seuil BLOQUANT : ce qui empêche de lancer le cycle de ST-01, ou crée un trou de sécurité.
- Date : 2026-11-03 · Itération DA : 3 / 3.
- Biais à signaler : le plan v3 et cette revue sont produits dans la même session. La revue s'appuie donc sur des vérifications externes au plan (skill orchestrateur, specs, archi) plutôt que sur une relecture de son raisonnement.

> Seuls les questions, les arbitrages et leurs résolutions sont gardés ici. Le détail des failles (F-n, N-n) est dans git : `git show dec65256:.ctdd/cadre/05_da_review.md`.

## Arbitrage de Quentin (2026-11-02) — repris des revues v1 et v2, fait foi

- **F-10** : la voie decision diff tourne en parallèle du planning dès que le socle (ST-01 à ST-04) est posé. « Socle → planning → decision diff » devient un ordre de priorité : en cas de conflit d'arbitrage ou de capacité, le planning passe d'abord. Conséquence pour F-9 : la démo ST-22 arrive tôt, au service des entretiens.
