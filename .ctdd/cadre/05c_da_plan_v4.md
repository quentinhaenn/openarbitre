# Revue avocat du diable — plan v4 (`04_plan.md`, 2026-12-05)

- Objet : `04_plan.md` v4, y compris « Arbitrages de Quentin sur le plan v4 » (font foi : 5 voies actives, A-7 déclaré une fois dans `ST-A1`, J1 attend ST-34, hybride post-quantique pour la synchro après la V1).
- Sources confrontées : `01_story.md`, `02_specs.md`, `03_archi.md` (extension du 2026-12-05 et ses arbitrages), `05b_da_specs_v4.md`, `recalibration_measures.md`, `05_da_review.md` (v3), `CONTRIBUTING.md`, `scripts/`, `crates/`, `.github/workflows/`.
- Itération 1.

> Seuls les questions, les arbitrages et leurs résolutions sont gardés ici. Le détail des failles (F-n, N-n) est dans git : `git show dec65256:.ctdd/cadre/05c_da_plan_v4.md`.

## Questions pour Quentin

**Q-1 — Avec 5 voies, que deviennent le budget du soir (120 min d'arbitrage) et la règle « un seul cycle fort à la fois » ?**
- (a) Les deux restent : 5 voies peuvent être ouvertes, mais l'ouverture reste bornée par votre temps. J1 ≈ soirée 12, V1 ≈ soirée 17 (environ une soirée de gain par rapport à N = 3).
- (b) La règle 3 est levée, le budget gardé : V1 ≈ soirée 13-14, mais deux stories fortes en même temps (exécuteur ST-37 et sessions ST-38), toutes deux dans le modèle de menace.
- (c) Le budget du soir est augmenté (préciser les minutes).
- *Recommandation : (a)* jusqu'au point de mesure de F-3, puis (b) si `k_a` mesuré sous 5 voies le permet. La v3 l'a montré : le budget, pas le nombre de voies, fixe le rythme.

**Q-2 — Où vérifier la garde de performance d'`arbitre serve` ?**
- (a) La CI Linux vérifie ce qui y est stable (aucun réveil inutile au repos), et la mesure CPU et mémoire se fait sur votre Mac par le même script, lancé en local avant toute fusion qui touche `serve/`.
- (b) Ajouter un runner macOS à la CI (PR `ci-change`, durée de CI plus longue ; CPU partagé, donc seuil à élargir).
- *Recommandation : (a).* C'est votre Mac qu'il faut protéger, et un seuil de 0,5 % CPU sur un runner partagé sera instable.

**Q-3 — J1 doit-il inclure l'exécuteur (ST-37) ?**
- (a) Oui : J1 ≈ soirée 12, avec la bande entière dans OpenArbitre.
- (b) Non : J1 environ deux soirées plus tôt, avec « décision » et « à la main » dans OpenArbitre, mais les « à autoriser » attendent ST-37 (ou restent dans l'ancienne bande).
- *Recommandation : (a).* Deux soirées ne valent pas une bande partagée entre deux outils.

## Arbitrages de Quentin (2026-12-05)

- **Q-1 : (b), mode « berserk ».** Les 5 voies avancent pour de vrai : le budget d'arbitrage du soir est relevé et la règle « une seule story à charge forte à la fois » est levée. Quentin assume la charge d'arbitrage ; les questions des sessions partent en bloc.
- **Q-2 :** réveils au repos vérifiés en CI ; CPU et mémoire mesurés en local sur le Mac.
- **Q-3 :** l'exécuteur ST-37 reste dans J1.

## Résolution (v4.1)

- **F-1** : RG-25.6, voie « lisible par la session », placée dans **ST-44** (nouvelle, J1, voie A) : la session lit réponse, autorisation, caducité « révision dépassée, redépose » et issue par la CLI et le MCP ; règle du déposant non vérifié retenue par défaut (PL-14 : même identité déclarée et même copie de travail) ; `send_reply` reste en ST-38b ; ST-37 dépend de ST-44.
- **F-2** : règles d'ouverture réécrites (5 voies, plusieurs fortes, budget 6,0 points réparti sur la durée des cycles) ; Q1 close ; calendrier en une colonne : J0 soirée 7, J1 soirée 10, V1 soirée 17.
- **F-3** : hypothèse H-1 (`c` = 1,3, `k_m` effectif 2,46) ; G-4b à la fin de la soirée 3 ; repli à 3 cycles écrit d'avance (`c` > 1,45, échecs machine, ou pas de mesures) ; sensibilité `c` = 1,0 / 1,6 donnée ; `--jobs 1` par agent.
- **F-4** : `ST-A1` ne gèle que le partagé ou l'exigé par J1 ; A-3, A-4 et `Repo` dans la PR 1 ; `source`, `authenticator`, `attestation`, `tbox-*`, `compatible`, `project` et `TextIndex` déclarés dans leur story (ST-34, ST-36, ST-41).
- **F-5** : A-7 complété : `libc` (kqueue, inotify ; déjà dans l'arbre), FFI CoreGraphics sans crate pour le verrouillage, `web-sys`/`js-sys`/`wasm-bindgen-futures` (arbre de `leptos`), `serde_json` (déjà déclaré), `base64ct` ; S6 (5) confirme la liste avant la PR 2.
- **F-6** : aucun `*-st01-*` modifié ; PR `ci-change` dédiées CI-1, CI-35 et PR 0 de ST-22 (`.cargo/mutants.toml`, PL-13), listées en gestes réservés à Quentin ; réveils au repos en CI, CPU et mémoire par `scripts/local/serve-footprint.sh` sur le Mac.
- **F-7** : un propriétaire à la fois par répertoire : `arbitre-agents` à A seule (actions du pilote sur les gestes en ST-44, extension par le catalogue générique) ; `serve/` à U puis à A (une ligne, ST-38a, après ST-36) ; ST-34 passe en voie U, `arbitre-sources` change de main par arêtes. Le critère « moins d'une minute » passe en ST-36 avec l'arête ST-34 → ST-36 (variante prévue par la correction) au lieu d'une arête ST-34 → ST-35, qui aurait retardé J1 de deux soirées.
- **F-8** : RG-21.8 et la branche vérifiée de RG-21.10 en ST-38a ; ST-33 garde le chemin « déposant non vérifié ».
- **F-9** : ST-38 scindée en ST-38a (lancer, état réel, copie, M forte) et ST-38b (reprise, modèle par rôle, bac à sable, `send_reply`, M moyenne) ; ST-39 et ST-42 n'attendent que ST-38a.
- **F-10** : lignes `crates/cli/Cargo.toml` et `Cargo.lock` au tableau des collisions ; `cargo build` ne dépend jamais de `dist/` (PWA lue dans `<données>/web/`, `trunk build` en CI-35 et à l'installation).
- **F-11** : G-7 (clé de sécurité si S6 (1) échoue) ; S7 rejoué à l'ouverture de ST-38a ; `launch` absent ⇒ re-plan ; contrat Claude Code local seulement.
- **F-12** : G-6, bascule de la bande juste après J1, critère : 7 soirées sans l'ancienne bande.
- **F-13** : ST-35 ne dépend plus de ST-06 ; la vue de la pile passe en tête de ST-36.
- **F-14** : encadré « Règles partagées entre stories » : RG-21.7, 23.5, 21.10, 25.2, 25.6, 25.12, 27.3, chaque partie placée une fois.
- **Fusions** : protocole précisé, commits de fusion seulement, une fusion à la fois, chemin de J1 d'abord.
