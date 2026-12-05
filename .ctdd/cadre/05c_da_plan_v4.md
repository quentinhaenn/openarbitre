# Revue avocat du diable — plan v4 (`04_plan.md`, 2026-12-05)

- Objet : `04_plan.md` v4, y compris « Arbitrages de Quentin sur le plan v4 » (font foi : 5 voies actives, A-7 déclaré une fois dans `ST-A1`, J1 attend ST-34, hybride post-quantique pour la synchro après la V1).
- Sources confrontées : `01_story.md`, `02_specs.md`, `03_archi.md` (extension du 2026-12-05 et ses arbitrages), `05b_da_specs_v4.md`, `recalibration_measures.md`, `05_da_review.md` (v3), `CONTRIBUTING.md`, `scripts/`, `crates/`, `.github/workflows/`.
- Itération 1.

## Verdict global

**BLOQUÉ** — sur un seul point, qui se corrige en déplaçant une règle : au jalon J1, la réponse du pilote et l'issue d'une exécution n'ont aucun chemin vers l'agent (F-1), donc J1 ne remplace pas la bande. Le reste tient : la couverture V1 est complète, l'arithmétique des durées est juste, les arêtes déclarées sont cohérentes. Mais l'arbitrage « 5 voies » n'est reporté ni dans les règles ni dans le calendrier, et plusieurs collisions et dépendances ne sont pas déclarées (réserves majeures).

Arithmétique vérifiée : les six durées types (120 à 384 min), la reprise de ST-22 (300), la charge de J1 (2 587 min, 24 points) et celle de la V1 (4 332 min, 37 points) sortent bien de `k_m × taille + k_a × 15 × points`.

## Failles identifiées

### [BLOQUANT] F-1 : à J1, ni la réponse ni l'issue ne reviennent à l'agent
- **Axe** : Complétude / J1
- **Source** : RG-25.6 (`02_specs.md` l. 1667 : réponse livrée par `send_reply`, « sinon lisible par cette session seule via la CLI/MCP ») ; RG-25.2 « révision dépassée → session avertie (RG-25.6) » ; fiche de la bande §2 (verdict `relayer` : la bande d'aujourd'hui transmet la réponse à la session) ; douleur 12.
- **Stories concernées** : ST-36, ST-37 (J1), ST-38 (hors J1).
- **Description** : RG-25.6 n'est placée qu'en ST-38, et cela vaut aussi pour sa voie de repli sans lanceur (lecture de la réponse par la CLI ou le MCP). ST-36 couvre RG-25.1 (« choisir une option »), mais aucune story de J1 ne permet à la session de lire la réponse à son geste « décision », l'issue d'un « à autoriser » exécuté par ST-37, ou l'avis « révision dépassée, redépose ».
- **Scénario d'échec** : soirée ~12, J1 déclaré. Une session dépose « décision : a/b ? », le pilote répond b dans la PWA. La session attend indéfiniment, ou Quentin recopie la réponse dans le terminal de la session, c'est-à-dire la douleur que la bande refaite doit supprimer. Même chose pour un go exécuté : la session ne sait pas que sa commande a réussi.
- **Aggravant** : avant ST-38, aucune session n'est lancée par OpenArbitre. Tous les dépôts de J1 sont donc « déposant non vérifié » (RG-21.10), et RG-25.6 ne dit pas comment un déposant non vérifié prouve qu'il est « cette session seule » quand il lit une réponse (question pour le Spécificateur).
- **Correction** : placer en J1, dans ST-36 ou ST-37, la voie « lisible par la session » de RG-25.6 (lecture de la réponse, de l'issue et de la caducité par la CLI, au minimum), avec une règle de lecture pour le déposant non vérifié. `send_reply` reste en ST-38.

### [MAJEUR] F-2 : l'arbitrage « 5 voies » n'est pas reporté, et il ne gagne presque rien tant que le budget et la règle 3 restent
- **Axe** : Cohérence / calendrier
- **Source** : arbitrage du plan v4 (« plafond de voies en cycle passe à 5 ; budget… reste mesuré ») ; § Règles d'ouverture 2, 3, 4, 6 ; Q1 encore ouverte ; calendrier en colonnes N = 2 / N = 3 ; `recalibration_measures.md` l. 81-84 (« N = min(3, …) », « le budget, et non N, est la contrainte qui lie ») ; F-44 de la v3 (attente entre voies qui arbitrent en même temps).
- **Description** : les règles et les dates ne connaissent que N = 2 ou 3. La règle 6 parle encore de « N − 1 autres » places, la formule de N plafonne à 3, et la règle 4 (points ≤ 4,8) ainsi que la règle 3 (un seul cycle fort) restent en vigueur, alors que l'arbitrage annonce « plus de points par soirée ». L'orchestrateur ne sait donc pas quelle règle appliquer.
- **Calcul** (durées du plan, soirée de 150 min, S6 et S7 en parallèle) :
  - chemin critique de J1 : ST-A1 → ST-05 → ST-06 → ST-35 → ST-36 → ST-37 = 1 774 min, soit **J1 ≈ soirée 12**, contre 13 à N = 3 ;
  - V1 sans la règle 3 : ST-38 commence à la fin de ST-35 (1 196 min) et ST-42 finit à 1 914 min, soit **≈ soirée 13** ;
  - V1 avec la règle 3 : ST-38 (fort) attend la fin de ST-37 (fort), ce qui donne 2 492 min, soit **≈ soirée 17**, contre 18 à N = 3.
  - Conclusion : cinq voies, à règles constantes, gagnent environ une soirée sur J1 comme sur la V1. Le gain réel dépend de la règle 3 et du budget, que l'arbitrage laisse flous.
- **Scénario d'échec** : la soirée 1 ouvre S6 (2), S7 (1), ST-22 (2) et ST-A1 (4), soit 9 points contre 4,8 au budget. Ou bien l'orchestrateur applique la règle 4 et ouvre deux éléments, ce qui revient à N = 2 malgré l'arbitrage.
- **Correction** : reporter l'arbitrage dans les règles 2, 3, 4 et 6, clore Q1, recalculer le calendrier en une seule colonne et fixer explicitement B et la règle 3 (voir Q-1).

### [MAJEUR] F-3 : la contention de la machine n'est pas dans `k_m`, et le recalibrage arrive trop tard
- **Axe** : Cohérence / durées
- **Source** : `recalibration_measures.md` (mesures à deux flux parallèles au plus, l. 27) ; mémoire « cargo mutants --jobs 1 chacun » ; règle 9 et G-5 (recalibrage à la fin de ST-37).
- **Description** : cinq cycles sur un seul Mac, c'est cinq `cargo build`/`test`/`mutants`, plus `trunk` et wasm32 pour ST-35 et ST-36. `k_m = 1,89` a été mesuré avec un ou deux flux. Or le recalibrage G-5 tombe à la fin de ST-37, quand environ 60 % de la charge V1 est déjà ouverte : il ne peut plus corriger le pari des 5 voies.
- **Scénario d'échec** : les mutations se marchent dessus, `k_m` réel ≈ 3, la soirée 12 devient 18 sans que rien ne le signale avant J1.
- **Correction** : un point de mesure G-4 court, après ST-A1 plus la première story de chaque voie (`k_m` et `k_a` sous 5 voies), avec la règle de repli à N = 3 écrite d'avance.

### [MAJEUR] F-4 : `ST-A1` gèle trop, et dans le mauvais ordre
- **Axe** : Over-engineering / dépendances
- **Source** : fiche ST-A1 (livrable en 3 PR) ; R-17 (« une PR fusionnée débloque déjà ST-05 et ST-33 si elle porte A-3 ») ; § Amendements (A-3 en PR 3) ; règle de gel v3 (« tout autre changement est un amendement non planifié »).
- **Description** :
  1. **Ordre** : A-3 (élément), seul prérequis de ST-05 et (avec A-4 et `Repo`) de ST-33, est dans la dernière PR. La mitigation de R-17 est contredite par l'ordre que le plan fixe. P et A attendent toute ST-A1.
  2. **Gel prématuré** : `ST-A1` gèle `arbitre/attestation`, `tbox-entry`, `tbox-version`, `compatible` (consommateurs uniques : ST-41 et ST-42), `authenticator`, `settings` (ST-36) et le port `TextIndex` (ST-41), avant que ces stories aient fait leurs propres specs et leur archi. Une retouche découverte au cycle de ST-41 devient un amendement non planifié, qui gèle les 5 voies.
- **Scénario d'échec** : à la phase 2 de ST-41, le format d'attestation doit porter l'outil d'agents et la révision séparément. Il faut un amendement, P, A, U et D s'arrêtent, et le goulot de départ devient un goulot en plein milieu de la V1.
- **Correction** : `ST-A1` ne gèle que ce que deux voies au moins partagent (A-1, A-2, A-3, A-4, `Repo`, `Forge`, A-7, A-8), et la PR qui porte A-3, A-4 et `Repo` passe en premier. Les dispositions à consommateur unique naissent en fichiers neufs avec leur story, comme `source.rs` et `presence.rs`. Cela réduit aussi la taille de `ST-A1`, qui est sur tous les chemins critiques.

### [MAJEUR] F-5 : des dépendances nouvelles ne figurent pas dans A-7
- **Axe** : Complétude / arbitrage « déclarées une fois »
- **Source** : arbitrage Q-A2 (« FSEvents/kqueue plutôt que relevé périodique ») ; S6 (3) (verrouillage de l'écran lu depuis un processus utilisateur) ; A-7 (`tiny_http`, `p256`, `sha2`, `leptos`, `trunk`, `rmcp`, `tokio`) ; `AGENTS.md` (« A new dependency is a foundation amendment ») ; `crates/cli/Cargo.toml` (`serde_json` en dev seulement).
- **Description** : la bibliothèque standard n'offre ni kqueue, ni FSEvents, ni inotify. La garde de performance exige donc `libc`, `notify` ou une crate équivalente. La lecture du verrouillage sous macOS passe par une crate CoreGraphics/objc ou par un sous-processus, selon ce que S6 trouvera. WebAuthn côté Leptos demande des features de `web-sys`, voire `wasm-bindgen` ou `js-sys` en direct. `serve` doit décoder du JSON (`clientDataJSON`, corps de l'API) et du base64url.
- **Scénario d'échec** : en ST-35, la veille par événements exige `notify`. Cela fait un amendement non planifié en pleine V1, contraire à l'arbitrage « une seule fois » et à la règle de gel.
- **Correction** : S6 (soirée 1, avant la PR 1 de `ST-A1`) rend la liste exacte des dépendances de `serve` et de la PWA, et la PR 1 attend ce verdict. Sinon, A-7 nomme explicitement la crate de veille et le chemin du verrouillage.

### [MAJEUR] F-6 : le plan enfreint les règles de CI, et la garde de performance est vérifiée sur la mauvaise machine
- **Axe** : Cohérence avec la codebase / testabilité
- **Source** : `CONTRIBUTING.md` l. 101-113 (« les fichiers `*-st01-*` et `ci.sh` ne changent pas » ; tout ajout `ci.d` = PR dédiée `ci-change`, sans chemin sous `crates/`, label posé par Quentin seul) ; `scripts/ci.d/20-st01-browser.sh` (liste wasm32 codée en dur : `core`, `plan`) ; `.github/workflows/ci.yml` (`ubuntu-latest`) ; fiche ST-A1 (« `scripts/ci.d/30-st01-graph.sh` ») ; fiche ST-35.
- **Description** :
  1. ST-A1 liste `30-st01-graph.sh` dans ses fichiers, et étendre le contrôle wasm32 à `arbitre-memory` et `arbitre-web` impose de toucher `20-st01-browser.sh`. Les deux fichiers sont gelés. Il faut passer par `scripts/lib/graph.py` et un nouveau fichier `NN ≥ 60`.
  2. ST-35 livre en une story le code (`crates/`) et `70-st35-serve-idle.sh` : ce sont deux PR obligatoires, dont une `ci-change` étiquetée à la main. De même pour l'outillage `trunk`/wasm (`tools.env`, `.github/`). Le plan ne compte ni ces PR, ni l'attente du label.
  3. Le banc tourne en CI sur `ubuntu-latest` : pas de FSEvents, pas de kqueue (Linux a inotify), pas de launchd, et un CPU partagé et bruité. Un seuil de 0,5 % CPU y est soit instable, soit sans rapport avec le Mac de Quentin. La garde arbitrée (« ne pas peser sur l'ordinateur ») n'y est donc pas vérifiée.
- **Scénario d'échec** : le banc vert en CI ne dit rien du Mac, ou il échoue une fois sur cinq à cause du bruit, et la fusion à la file (« une à la fois ») se bloque pour les 5 voies.
- **Correction** : PR `ci-change` explicites dans les fiches ST-A1 et ST-35. Le banc en CI mesure ce qui est stable sous Linux (nombre de réveils au repos, aucune boucle de moins de `A_source`). La mesure CPU et mémoire se fait sur macOS en local (ou sur un runner macOS). Voir Q-2.

### [MAJEUR] F-7 : `serve/` et `arbitre-agents` sont écrits par d'autres voies, et des arêtes manquent
- **Axe** : Dépendances cachées / collisions
- **Source** : tableau des voies (U propriétaire exclusif de `arbitre/serve/`, A de `arbitre-agents`) ; fiches ST-35, ST-36, ST-37, ST-38 ; § Arêtes entre voies.
- **Description** :
  - ST-37 (A) ajoute à `serve/` le signal d'interruption, ST-38 (A) y ajoute la boucle d'état des sessions, et ST-35 (U) y met la boucle de lecture des sources.
  - **Le critère de ST-35** (« un geste fait à la forge disparaît de la PWA en moins d'une minute ») exige `reconcile_source` et l'adaptateur `gh` de **ST-34**, alors que l'arête ST-34 → ST-35 n'est pas déclarée.
  - ST-36 (U) écrit les actions `pilot_only` des gestes dans `arbitre-agents`. Le « fichier neuf `pilot.rs` » ne suffit pas : le catalogue du module (`actions()`, `execute`) et la machine Jouable/Autorisé de ST-33 sont dans des fichiers existants.
  - Le tableau des collisions n'a aucune ligne pour `serve/`.
- **Scénario d'échec** : ST-38 et ST-36 modifient en même temps `serve/` et le catalogue d'`arbitre-agents`, et le rebase de la seconde casse la première. Ou bien ST-35 ne peut pas tenir son critère sans attendre ST-34.
- **Correction** : déclarer ST-34 → ST-35 (ou ramener le critère au simulateur `Forge`) ; une ligne de collisions pour `serve/` (une boucle = un fichier neuf, un enregistrement d'une ligne) ; nommer le point d'extension d'`arbitre-agents` utilisé par ST-36.

### [MAJEUR] F-8 : ST-33 couvre des règles qui supposent des sessions lancées
- **Axe** : Dépendances cachées / testabilité
- **Source** : RG-21.8 (« session introuvable », état externe requis : sessions de l'outil, RG-26.1 ; simulateur : outil d'exécution simulé) ; RG-21.10 (identité remise au lancement ; « dépôt au nom d'une autre session lancée → refus ») ; port `Launcher`, jetons de session : ST-38.
- **Description** : ST-33 revendique RG-21.1 à 21.10, mais le registre des sessions, leurs jetons et le simulateur de lanceur naissent en ST-38. ST-33 devrait donc fabriquer une forme de session que ST-38 redéfinira, ou laisser ces règles non testées.
- **Correction** : placer RG-21.8 et la branche « vérifiée » de RG-21.10 en ST-38. ST-33 ne garde que le chemin « déposant non vérifié », qui est d'ailleurs le seul vécu à J1 (voir F-1).

### [MAJEUR] F-9 : ST-38 est trop grosse pour une revue
- **Axe** : Taille
- **Source** : fiche ST-38 : US-26, US-27 (27.2, 27.3), RG-29.1, US-30, RG-25.6, RG-25.14, port `Launcher` et adaptateur Claude Code, worktrees, boucle dans `serve` ; L forte (384), sur le chemin critique de la V1.
- **Description** : quatre US, un adaptateur externe à risque élevé (R-14) et une boucle de processus permanente tiennent dans une seule L, la taille maximale. `AGENTS.md` : « A PR too complex to review is split ».
- **Correction** : deux stories, par exemple (a) lancer, état réel, alerte de permission, copie par session (US-26, RG-29.1) ; (b) reprise, modèle par rôle, bac à sable, `send_reply` (US-27, US-30, RG-25.14, RG-25.6). La seconde ne bloque pas ST-39.

### [MINEUR] F-10 : `crates/cli/Cargo.toml`, `Cargo.lock` et l'embarquement de la PWA ne sont pas dans les collisions
- **Source** : tableau des collisions ; `CONTRIBUTING.md` l. 92 (règle `Cargo.lock`) ; CI en `--locked`.
- **Description** : ST-05, ST-07, ST-22, ST-33, ST-35, ST-36 et ST-41 ajoutent chacune une ligne au manifeste du binaire, avec un conflit textuel garanti en fin de `[dependencies]`. La règle `Cargo.lock` existe dans `CONTRIBUTING.md` mais n'est pas citée par le protocole d'intégration. Enfin, servir la PWA suppose que `trunk build` précède `cargo build -p arbitre` (`include_bytes` ou répertoire). Cet ordre n'est placé nulle part, alors qu'il touche `cargo install` et la CI.
- **Correction** : deux lignes au tableau, et l'ordre de construction de la PWA dans la fiche ST-35.

### [MINEUR] F-11 : S6 et S7 n'ont pas de repli daté
- **Source** : `03_archi.md` § Spikes (repli S6 : « clé de sécurité externe ») ; R-14, R-15.
- **Description** : le repli de S6 (1) demande du matériel, sans geste d'achat ni délai. Si S6 échoue, ST-36 (J1) n'a pas de date. Pour S7, « capacité absente → règle surveillée » n'a pas de sens si c'est `launch` qui manque : aucun déclencheur de re-plan n'est écrit. Par ailleurs, S7 rend son verdict à la soirée 3 pour un consommateur (ST-38) vers la soirée 11 ou 16, sur un outil qui change vite. Enfin, le contrat de l'adaptateur Claude Code ne peut pas tourner en CI (authentification), et la fiche ne le dit pas.
- **Correction** : un geste « clé de sécurité » conditionnel au verdict de S6 ; S7 rejoué brièvement à l'ouverture de ST-38 ; contrat Claude Code déclaré local seulement.

### [MINEUR] F-12 : aucun geste ne fait basculer la bande vers OpenArbitre
- **Source** : J1 (« bande refaite ») ; fiche de la bande §2 (source actuelle : listes de tâches de Claude Code, `kanban.py`).
- **Description** : J1 suppose que l'orchestrateur et les sessions déposent par `arbitre` au lieu des listes de tâches. Rien ne place cette bascule (consignes de l'orchestrateur, retrait de `kanban.py` et du mod), ni un critère d'usage réel (par exemple une semaine sans la bande). Sans cela, J1 est livré mais pas utilisé.
- **Correction** : un geste hors story « bascule » juste après J1, avec son critère.

### [MINEUR] F-13 : l'arête ST-06 → ST-35 met U sur le chemin critique de J1
- **Source** : fiche ST-35 (dépend de ST-06) ; § Calendrier.
- **Description** : seule la vue finale de la pile a besoin de ST-06. Le serveur, l'exposition (RG-25.15), le banc, `gui.rs` et l'installation launchd ne dépendent que de `ST-A1` et de S6. En les découplant, le chemin de J1 devient ST-A1 → ST-33 → ST-34 → ST-36 → ST-37 = 1 630 min, soit environ une soirée de moins.
- **Correction** : ST-35 dépend de ST-06 pour son seul dernier critère, ou la vue de la pile passe en tête de ST-36.

### [MINEUR] F-14 : des règles sont placées deux fois
- **Source** : RG-27.3 (A-5 de `ST-A1`, « où en étions-nous », et ST-38) ; RG-21.7 (ST-34 « à l'affichage », ST-35 « périodique »).
- **Description** : la consigne « chaque règle placée une fois » n'est pas tenue à la lettre. Le partage est implicite, et deux cycles peuvent chacun croire que l'autre teste la règle.
- **Correction** : dire quelle partie de la règle va dans quelle story.

## Axes sans faille détectée
- **Couverture V1** : US-19 à 30, 32, 34, 35 placées. RG-19.8, 25.7, 25.9, 28.7, 29.2 à 29.5, 30.5, 32.4 et 35.16 sont bien laissées hors V1, et rien d'après la V1 n'est glissé dedans (sauf la remarque de placement F-1).
- **Arithmétique** : durées et charges conformes à la formule et aux coefficients mesurés.
- **Arbitrage post-quantique** : cohérent. P-256 n'est utilisé que pour vérifier une présence en temps réel, et l'hybride X25519 + ML-KEM-768 est renvoyé à ST-18, hors V1, sans aucune story V1 touchée.
- **Voie D** : place réservée cohérente. Seule ST-27 attend ST-07 (déclaré), et la collision `graph.py` ST-22 / A-8 est notée.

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

## Recommandation

Retour au Planner : corriger F-1 (condition pour valider), puis F-2 à F-9 avant la soirée 1. Les mineures peuvent être reportées dans les fiches au cycle de chaque story.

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
