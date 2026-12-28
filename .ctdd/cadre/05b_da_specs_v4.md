# Revue avocat du diable — specs v4 (module agents, US-19 à US-34, spec formelle)

- Date : 2026-12-05. Branche `cadre/agents-module-v4` (commit 8c61ca8).
- Objet : ce qui a été ajouté aujourd'hui à `01_story.md` (US-19, US-20, partie D, règles globales, arbitrages, priorités), à `02_specs.md` (SPEC-US-19 à 32 et 34, INV-85 à 152, PROP-25 à 46, CONFLIT-18 à 26, AMB-23 à 37, MANQUE-7 à 10, arbitrages sur la spec formelle) et au brouillon `formal/` (4 machines à états, graphe).
- Grille : la fiche de la bande (`bande-agents-2026-12-05.md`), §5 et §9. Chaque douleur doit devenir impossible **par construction** (RG-G11).
- Les six arbitrages de Quentin sur la spec formelle ne sont pas rediscutés. Quand ils sont cités ci-dessous, c'est pour une conséquence ou une contradiction qu'ils entraînent.

> Seuls les questions, les arbitrages et leurs résolutions sont gardés ici. Le détail des failles (F-n, N-n) est dans git : `git show dec65256:.ctdd/cadre/05b_da_specs_v4.md`.

## Questions pour Quentin

**Q1 — OpenArbitre lance-t-il les sessions, ou les observe-t-il seulement ?** (F-11)
- (a) Il observe seulement (adaptateurs en lecture, réponses déposées pour l'agent). US-29 à US-32 deviennent « constater et signaler ».
- (b) Il lance les sessions (rôle, modèle, copie de travail, phase), à travers un contrat d'outil d'exécution à capacités déclarées.
- (c) Il passe par des crochets propres à chaque outil (hooks Claude Code, etc.).
- *Recommandation : (a) pour la V1 (la bande refaite n'a besoin que de lire et de déposer), avec les règles requalifiées honnêtement. (b) ensuite, quand US-29 à US-32 reviennent.*

**Q2 — Comment rendre l'autorisation impossible à forger pour un agent de la même machine ?** (F-1)
- (a) Signature par passkey/WebAuthn avec présence de l'utilisateur (Touch ID, ou téléphone), vérifiée par l'exécutant.
- (b) Clé d'appareil au trousseau du système, déverrouillée par l'utilisateur, sans présence à chaque geste.
- (c) Le magasin appartient à un utilisateur système distinct, et les agents passent par un socket restreint.
- (d) Risque accepté en V1 et documenté.
- *Recommandation : (a). Un seul mécanisme sert l'ordinateur et le téléphone, la présence est prouvée, et la signature par appareil prévue par MANQUE-6 est réutilisée.*

**Q3 — Avant la PWA, quelle surface a le droit d'autoriser ?** (F-6)
- (a) Aucune : la bande refaite attend la voie M.
- (b) Une page locale minimale servie par `arbitre` sur localhost, avec la signature de Q2.
- (c) Une CLI interactive qui exige la signature de Q2 (l'ancienne option (c) de la question 6).
- *Recommandation : (b). Elle respecte la lettre de l'arbitrage 6 (« interface »), elle débloque la priorité n° 2 sans attendre relais, crypto et spike iOS, et la PWA la remplacera ensuite.*

**Q4 — Quand le score proposé change-t-il le rang ?** (F-8)
- (a) Seulement à l'insertion d'un nouvel élément, et sur une action explicite « appliquer la proposition ».
- (b) En continu pour les éléments jamais déplacés à la main.
- (c) Jamais : score et détail affichés à côté du rang.
- *Recommandation : (a). L'ordre reste stable (pas de rafale d'annonces RG-34.4), le score sert, et l'ordre final reste le vôtre.*

**Q5 — Une exécution échouée consomme-t-elle l'autorisation ?** (F-3)
- (a) Non, jamais (AMB-29 actuel).
- (b) Oui, toujours.
- (c) Non pour les portées jusqu'à la fusion, oui pour la production.
- *Recommandation : (c). La douleur 11 est réglée pour les fusions, et une migration de production à moitié appliquée n'est jamais relancée sans vous.*

**Q6 — Ligne V1 du module agents ?** (F-16)
- (a) Toute la partie D telle que spécifiée.
- (b) US-19 à US-27, US-34 et US-28 (le ménage), avec US-29 à US-32 en ébauche.
- (c) (b) sans US-28.
- *Recommandation : (b). C'est exactement la liste « urgent » du 2026-12-05.*

## Arbitrages de Quentin (2026-12-05)

1. **OpenArbitre lance les sessions** (pas seulement observer). Le lancement passe par un adaptateur par outil d'agents (Claude Code d'abord), pour ne pas dépendre d'un seul (B1, RG-10).
2. **Preuve de présence, sur le modèle de `sudo` :** une preuve biométrique (Touch ID, passkey) ouvre une fenêtre d'autorisation (par défaut 15 min ou jusqu'au verrouillage de l'écran, paramétrable) pendant laquelle un go se donne d'un clic ; un go sur un système **critique** redemande la preuve à chaque fois. Sans fenêtre ouverte, aucune autorisation n'est acceptée par la machine qui exécute.
3. **Surface d'autorisation avant le téléphone :** l'interface Leptos/WebAssembly déjà décidée au cadrage (PWA), servie en local sur l'ordinateur, avancée dans le plan ; le téléphone vient ensuite avec la même interface.
4. **Le score ne change le rang** qu'à l'insertion d'un élément et sur une action explicite « appliquer ».
5. **Un échec d'exécution consomme l'autorisation seulement sur un système critique.** « Critique » est une propriété de la cible, déclarée par l'utilisateur : un sous-ensemble de la production, pas toute la production.
6. **Périmètre V1 élargi :** la proposition (US-19 à 27, 34, 28) **plus le cycle C-TDD imposé** (US-32) **et le modèle par rôle** (US-30), choisi au lancement de la session. Voir venir les limites (US-31) vient juste après la V1. Le compilateur C-TDD (US-33) reste hors V1 (pas encore de dépôt).

## Résolution (itération 2)

Spécificateur, 2026-12-05. Règles dans `02_specs.md` (modèle de contrôle en tête des SPEC-US), AC dans `01_story.md` (marqués « 2026-12-05 »), diagrammes dans `formal/` (`securite.puml` ajouté).

- **F-1** → fenêtre de présence par preuve biométrique sur un défi de la machine exécutante (RG-25.11) ; la machine exécutante n'accepte qu'une action signée par une fenêtre ouverte, avec nonce neuf, et une preuve fraîche pour un go critique ; toute autre écriture est ignorée et signalée (RG-25.13, INV-160, PROP-52) ; sessions lancées tenues à l'écart du stockage et des clés (RG-25.14, PROP-53).
- **F-2** → empreinte = commande, portée, cible, dépôt, révision, répertoire, version de l'objet ; copie propre exigée, ce qui fixe le contenu des scripts ; exécutable hors du dépôt refusé ; recalcul juste avant le lancement (RG-25.2, INV-117) ; exécution limitée au chantier du geste (RG-25.4).
- **F-3** → exécution par l'exécuteur d'OpenArbitre seul, prise atomique sous bail, bail expiré ⇒ issue inconnue, retrait par le pilote, une machine exécutante par chantier (RG-25.4, RG-26.6, PROP-50, INV-162).
- **F-4** → `inconnu` dérivé et non stocké (pas d'oscillation LWW), fusionné avec « non à jour » ; un bloqueur inconnu bloque ; reste dans la pile ; le pilote peut le déclarer fait (RG-19.1, RG-19.3, RG-19.10, RG-9.1, PROP-49) ; région « Fraîcheur » supprimée de `geste.puml`.
- **F-5** → liste fermée et exhaustive `actions_pilote` (RG-25.12, INV-159) ; une source ne clôt ni ne tranche jamais un geste adressé au pilote, elle peut seulement le retirer (RG-20.7, INV-156, RG-20.2).
- **F-6** → interface PWA servie en local sur l'ordinateur, seule surface des actions du pilote ; amendement du socle `catalogue(GUI) \ actions_pilote ⊆ CLI ⊆ MCP` (RG-3.1, RG-4.1, AC-3.1, AC-4.1, CONFLIT-27, INV-10) ; avancer la PWA et amender le test de parité gelé : au Planner (Dépendances).
- **F-7** → `objets(g)` typés avec objet principal et version vue (RG-22.7, INV-158) ; RG-23.1, RG-23.3, RG-25.5 réécrites dessus.
- **F-8** → RG-9.6 (score sur priorité 0/1/2, urgence, débloque, temps disponible, temps nécessaire ; poids réglables ; détail ; départage par id, INV-153) et RG-9.7 (rang changé seulement à l'insertion et sur « appliquer », PROP-47) ; CONFLIT-19 tranché ; RG-34.1, RG-34.4 alignées.
- **F-9** → `partie_de` = champ `parent` (un seul par construction), sans effet sur jouable, `bloque` ancêtre ↔ descendant refusée (RG-19.7, INV-154) ; `remplace` : ancien supprimé, arêtes reportées, acyclique, pas de résurrection (RG-19.8, INV-155) ; arête retirée prioritaire sur la réaffirmation d'une source (RG-19.9, PROP-48) ; « geste rouvert » retiré de `remplace` ; usage V1 : le lot de cadrage (RG-21.6).
- **F-10** → état = fonction du dernier rapport, `inconnu` au-delà de `A_session`, « attend le pilote » dérivé, introuvable conservée tant que référencée, reprise par le lanceur ou par le pilote (RG-26.1, RG-26.4, RG-27.2, `session.puml`).
- **F-11** → lanceur par outil d'exécution, à capacités déclarées ; chaque règle est tenue ou surveillée, et c'est affiché (RG-26.5, INV-161) ; canal retour ou lecture par la session (RG-25.6) ; identité donnée au lancement (RG-21.10, MANQUE-10 clos).
- **F-12** → brouillon et préproduction seulement pour une opération déclarée engageante par le pilote ; cible critique ⇒ production (RG-22.1, INV-101).
- **F-13** → contrôles de durée et de fraîcheur faits par la machine exécutante, sur son horloge, à l'acceptation ; le délai de synchronisation n'est plus un motif de refus ; rapprochement par source avec `A_source` et un budget d'appels (RG-25.3, RG-25.10, RG-23.1, RG-23.5, PROP-51) ; `A_max` supprimé.
- **F-14** → attribution par marqueur posé à la création (RG-28.0, INV-163) ; règle par défaut d'une copie = revue fusionnée selon la forge, squash compris ; conversation non archivée = non sauvegardée (RG-28.2 → PROP-54, RG-28.3).
- **F-15** → liste de phases propre au chantier, `rôles(p)`, `exige_pilote` vrai par défaut (RG-32.1) ; amendement par le pilote (RG-32.6, INV-164) ; fin = dernière phase validée et revue fusionnée, hors cycle sinon, sortie de dormance, réouverture (RG-32.7, PROP-57) ; option « renvoyer » alignée (RG-32.3) ; cycle tenu au lancement et au go de fusion (RG-32.2).
- **F-16** → périmètre marqué dans chaque US et SPEC : V1 = US-19 à 28, 30, 32, 34 ; US-31 juste après ; US-29 en ébauche ; US-33 hors V1 ; ids hors V1 marqués `[hors V1]` dans la synthèse.
- **F-17** → glossaire, CONFLIT-19/23/25/26 tranchés, MANQUE-8/9/10 clos, cycle du dépôt par défaut, `spec-formelle.md` réécrite.
- **F-18** → RG-25.4, RG-28.2, RG-29.2, RG-31.3 reclassées `@Property` (INV-119, 123, 128, 134, 142 retirés ; PROP-50, 51, 54, 55, 56) ; RG-21.3 réduite à sa partie décidable, l'objet passe au champ typé.
- **F-19** → clé `(chantier, point)` (RG-21.5) ; une seule question « déjà fait ? » tous appareils confondus (RG-23.2) ; refus visible en alerte (RG-21.9).
- **F-20** → geste renvoyé dans `Actif`, fermable par une session de son chantier (RG-24.4, RG-20.7) ; « réponse non délivrée » en alerte (RG-21.8) ; une question épinglée ne masque jamais un urgent (RG-34.2).
- **Hors failles** → RENVOI-10 et RENVOI-11, mal placés dans la matrice d'US-16 depuis l'itération 1, remis dans la table des renvois ; nouvelle ambiguïté AMB-38 (véracité de la cible déclarée).

## Arbitrages de Quentin sur l'itération 2 (2026-12-05)

- **OpenArbitre exécute lui-même les commandes autorisées** (exécuteur, bail exclusif, retrait possible) ; la session ne fait que demander l'exécution. Validé.
- **Une copie de travail (worktree) par session dès la V1** : RG-29.1 entre en V1. Validé.

## Revue itération 2

### Questions pour Quentin

**Q1 — En V1, refuser de lancer une session sans `restreindre` (sandbox de l'outil d'exécution) ?** (N-1, N-2)
- (a) Oui : sandbox obligatoire en V1 ; sans elle, l'outil refuse le lancement.
- (b) Non : lancement permis, et la fenêtre, l'exécuteur et l'identité s'affichent « surveillés ».
- *Recommandation : (a).* Sans sandbox, une session du même utilisateur peut écrire les ancres de confiance ou cliquer dans la fenêtre ouverte, et la fenêtre de présence devient un décor. Claude Code a une sandbox (écritures limitées au répertoire, réseau filtré) ; il faut l'étendre aux lectures du stockage, des identifiants et du profil du navigateur, et aux Apple Events.

**Q2 — Issue `inconnue` (bail expiré) sur une cible non critique : la commande est-elle relançable sans vous ?** (N-4)
- (a) Oui, comme un échec (lecture actuelle de RG-25.4).
- (b) Non : le geste reste « issue inconnue » jusqu'à ce que la source le dise fait ou non fait, ou que vous relanciez.
- *Recommandation : (b).* Votre arbitrage porte sur l'**échec**. Une issue inconnue est souvent un succès non rapporté, et la relancer double une fusion ou un déploiement.

**Q3 — Un déposant non vérifié (session non lancée par OpenArbitre) peut-il obtenir une exécution par l'exécuteur ?** (N-5)
- (a) Oui, avec l'étiquette « non vérifié ».
- (b) Non : seulement des gestes « à la main » et « décision ».
- *Recommandation : (b).* L'exécuteur détient les identifiants. Le prêter à un auteur inconnu, dans un répertoire inconnu, annule RG-25.14.

**Q4 — Qui crée un chantier, et d'où vient son cycle par défaut ?** (N-6)
- (a) Toute session, cycle lu dans la branche de la session.
- (b) Toute session, cycle lu sur la branche protégée.
- (c) Le pilote seul (ajout à `actions_pilote`).
- *Recommandation : (b).* Les agents gardent leur autonomie pour ouvrir un chantier, et le cycle ne se contourne plus par un commit.

**Q5 — `remplace` : le garder en V1 sans producteur, ou le reporter avec `doublon_de` ?** (sur-spécification)
- *Recommandation : le reporter.* Aucune story V1 ne le crée, et son report d'arêtes a des cas de fusion non triviaux.

## Arbitrage de Quentin sur l'itération 2 — modèle de menace (2026-12-05)

**Risque résiduel assumé.** Les agents pilotés sont semi-fiables : ils doivent parfois agir au nom du pilote, y compris sur des composants sensibles (`.env`, configuration…), et ce qu'ils produisent est relu et revu en CI. La sécurité de V1 vise les **erreurs** (go ambigu, go périmé, double exécution, geste fermé à tort, cible qui a changé) et la traçabilité, **pas un agent malveillant** qui tournerait sous le même compte système (N-1, N-2) : ce cas est documenté comme risque accepté, la CI et la revue en sont le filet. Le bac à sable n'est pas obligatoire en V1 (possible, non exigé).

## Réponses de Quentin aux questions de l'itération 2 (2026-12-05)

- **Q1 bac à sable :** au choix de l'utilisateur, **par session** (lancer une session sandboxée ou non). Non obligatoire.
- **Q2 issue inconnue sur cible non critique :** relançable sans le pilote (pas grave sur un système non critique). Sur cible critique, le pilote tranche.
- **Q3 déposant non vérifié :** accepté. Le pilote doit pouvoir lancer ses agents hors d'OpenArbitre ; leurs gestes peuvent mener à une exécution, toujours via le go du pilote (fenêtre de présence, empreinte).
- **Q4 origine du cycle d’un chantier :** la liste des phases est stockée dans OpenArbitre, modifiable par le pilote seul (action réservée) ; jamais lue depuis un fichier de la branche du chantier.
- **Q5 `remplace` :** reporté après la V1. Arêtes V1 : `bloque`, `partie_de`.

## Résolution (itération 3)

Spécificateur, 2026-12-05. Règles dans `02_specs.md` (modèle de menace et de contrôle en tête des SPEC-US, section « Arbitrages de Quentin sur l'itération 2 »), AC dans `01_story.md` (marqués « itération 3 »), `formal/*.puml` et `spec-formelle.md` réécrits, `build.sh` passe.

- **F-1, N-1** → modèle de menace : agent malveillant du même compte = risque résiduel accepté, écrit une fois (modèle de contrôle) ; signature par clé de fenêtre, nonce et règle d'enrôlement par présence physique retirés ; fenêtre gardée contre les erreurs, tenue en mémoire (RG-25.11) ; RG-25.13 réécrite et reclassée `@Property` (INV-160 retiré, PROP-58) ; phrase « RG-25.13 tient sans restreindre » supprimée ; AC-25.9 corrigé.
- **F-2, N-2** → risque accepté pour les fichiers ignorés, la config git et le `PATH` (modèle de contrôle) ; contenu des scripts fixé par la révision, non affiché (« hors de la construction »).
- **N-11** (et F-2 d) → révision figée au dépôt ; l'exécuteur lance depuis sa propre extraction de `(dépôt, révision)` ; « copie propre » supprimée ; la session continue sans rendre le go caduc (RG-25.2, INV-117).
- **F-3, N-4** → bail tenu par le groupe de processus de la commande, repris au redémarrage, borné par `D_exec`, commande sans entrée (RG-25.4, PROP-50, RG-27.1) ; issue inconnue : relançable sur cible non critique, le pilote tranche sur cible critique (réponse Q2, AMB-29).
- **F-5, N-3** → sources tierces / sources écrites par un agent ; un geste au pilote clos par sa source écrite par un agent → « retiré par l'agent », jamais répondu (RG-20.2, RG-20.7, PROP-25, INV-156, AC-20.5, matrice US-20 ligne 9).
- **N-5** → déposant non vérifié accepté, exécution par le go du pilote, étiquette sur l'écran du go (réponse Q3 ; RG-21.10, RG-25.4, INV-157).
- **N-6, F-15** → phases stockées dans OpenArbitre, défaut réglé par le pilote, jamais lues dans la branche ; créer un chantier non réservé (réponse Q4 ; RG-32.1, RG-25.12, INV-145).
- **N-7** → RG-25.15 (bouclage, Host, Origin, pas d'écriture par GET, non encadrable ; INV-166).
- **N-8** → go de fusion ⇒ toutes les phases validées ; fin alignée (RG-32.2, RG-32.7, INV-146, PROP-57, `chantier.puml`).
- **F-14, N-9** → copie récupérable si revue fusionnée et HEAD = sa tête ou ancêtre (RG-28.2, PROP-54, matrice US-28 ligne 9).
- **N-10** → geste courant collant, sauf urgence annoncée (RG-9.7, RG-34.1, PROP-47).
- **F-12, N-15** → portée fusion ⇒ objet principal = revue ; véracité de la portée dans AMB-38 et « hors de la construction » (RG-22.1).
- **F-16, F-17, N-12** → RG-29.1 en V1 partout (SPEC-US-29, INV-133, `01_story.md`, `spec-formelle.md`) ; arbitrages de l'itération 2 reportés (`02_specs.md`, `01_story.md`).
- **N-13** → RG-25.13 `@Property` ; RG-19.7 réduite à la profondeur 1, question écrite comme prédicat d'état ; RG-32.6 réduite au remplacement, donc sans état ; identité d'un point (RG-21.5) ; « chemin explicite hors du dépôt » (RG-25.2).
- **N-14** → la fenêtre dispense de la preuve, jamais de l'écran de confirmation (RG-25.3).
- **N-16** → `f_tient` = 0 et affiché quand la capacité est inconnue (RG-9.6).
- **N-17** → aucune règle : agents semi-fiables qui manipulent déjà des composants sensibles (risque accepté).
- **N-18** → marque collante et date qui fait foi : `[après synchro]`, en V1 la machine locale (RG-19.9, RG-19.10).
- **N-19** → plafond `N_sessions` par chantier (RG-26.5, INV-161) ; `ajuster_réflexion` non réservé (agents semi-fiables).
- **N-20** → alerte « fait hors exécuteur » (RG-23.1, PROP-30).
- **Q1** → bac à sable au choix par session, hérité d'une parente ; demandé sans capacité → refus (RG-25.14, INV-165 ; PROP-53 retiré).
- **Sur-spécification** → plusieurs machines `[après synchro]` (RG-25.7, RG-25.9, RG-23.2, RG-26.6 réduite à l'ordinateur local, PROP-34, INV-121) ; `remplace` après V1 (réponse Q5 ; RG-19.8, INV-155, `graphe.puml`) ; BYOK hors V1 (RG-30.5, INV-140, AC-30.5) ; mesures par phase, dormance et réouverture hors V1 (RG-32.4, RG-28.7, PROP-39, PROP-45) ; amendement = remplacer les phases non validées (RG-32.6, INV-164) ; `partie_de` de profondeur 1 (RG-19.7, INV-154).
- **Nouvelle question (Q6)** → l'extraction propre à l'exécuteur n'a pas les fichiers ignorés (`.env`, `node_modules`, `target/`) : (a) une commande autorisée doit se suffire à elle-même, et l'environnement d'une cible vient des identifiants que l'exécuteur tient pour elle ; (b) lancer dans la copie de la session à la révision figée, ce qui ramène N-11. *Recommandation : (a)*, déjà écrite dans RG-25.2.

## Revue itération 3

### Questions pour Quentin

**Q1 — Un go devenu caduc parce que la session a avancé sa copie : comment repartir ?** (N3-3)
- (a) Le geste devient « retiré : révision dépassée », avec une alerte, et la session est avertie et redépose depuis sa nouvelle tête.
- (b) Au nouveau go, la révision est refigée à la tête courante, affichée sur l'écran du go.
- *Recommandation : (a).* Le pilote n'autorise que ce qu'on lui a montré, et la session, qui sait si son travail est prêt, décide de redéposer. (b) est plus rapide, mais fait autoriser des commits que personne n'a présentés.

**Q2 — Ménage V1 : quelles sortes de ressources ?** (sur-spécification RG-28.0)
- (a) Copies de travail et sessions seulement : le lanceur les crée et les marque.
- (b) Plus les conteneurs, images et volumes Docker marqués par étiquette.
- *Recommandation : (a).* C'est ce que le lanceur sait attribuer sans heuristique. Docker vient ensuite, comme une nouvelle sorte, sans toucher au cœur (RG-28.2 le permet déjà).

**Q3 — Ajouter « interrompre une exécution » aux actions du pilote ?** (N3-8)
- (a) Oui : arrêt du groupe de processus, issue `inconnue`, puis RG-25.4 s'applique (critique : le pilote tranche).
- (b) Non : `D_exec` suffit.
- *Recommandation : (a).* C'est une seule action réservée, et c'est le seul recours contre un go donné par erreur une fois la commande partie.

## Arbitrages de Quentin sur l'itération 3 (2026-12-05)

- **Q1 go caduc :** la session redépose son geste depuis sa nouvelle tête ; le pilote redonne un go sur la nouvelle empreinte. Pas de refigeage automatique.
- **Q2 ménage V1 :** copies de travail, sessions **et projets Docker Compose lancés depuis la copie de travail du chantier** (rattachés par le nom du projet). Images et volumes orphelins après la V1.
- **Q3 :** « interrompre une exécution » ajouté aux actions réservées au pilote.
- Les cinq facteurs du score restent (demande explicite de Quentin) ; la réserve de sur-spécification sur ce point est écartée.

## Résolution des réserves (itération 3)

Spécificateur, 2026-12-05. Règles dans `02_specs.md`, `formal/*.puml` et `spec-formelle.md` reportés, `build.sh` passe.

- **N3-1** (Q6 b) → RG-25.2 (copie dans l'empreinte, contrôle tête et fichiers suivis), INV-117, RG-28.2 (phrase « extraction » retirée), glossaire « Exécuteur », dépendances, arbitrage n° 1 de l'itération 2 annoté ; matrice US-25 lignes 3 et 23 inversées ; `securite.puml` (message « extraction propre » remplacé), `spec-formelle.md`.
- **N3-2** → RG-25.4 « jouable à la prise » (refus « bloqué depuis le go », autorisation gardée, reste Autorisé), RG-25.8, INV-122, PROP-50, `geste.puml` (garde `[jouable]`), matrice US-25 ligne 31.
- **N3-3 + Q1** → RG-25.2 « Dépôt » (copie absente, fichiers suivis modifiés ou révision déclarée ≠ tête → refus à l'entrée, RG-21.9) et « Révision dépassée » (au go ou à la prise : caduque, la session redépose, nouveau go, pas de refigeage) ; RG-25.13 (go ⇒ copie conforme) ; matrice US-25 lignes 1, 32, 33, 40.
- **N3-4** → RG-25.4 « Pendant `En exécution` » (sorties d'`Actif` différées, retrait et « fait » refusés, seul le pilote interrompt), RG-20.7, RG-23.1 (« fait hors exécuteur » seulement sans prise), PROP-30, PROP-50, `geste.puml` ; matrice US-25 lignes 34, 35.
- **N3-5** → RG-28.2 (copie d'un geste autorisé non récupérable, d'un geste en exécution jamais rendue avant l'issue), RG-25.2 (copie absente → refus), RG-25.4 « Copie après l'issue » (issue marquée, alerte), PROP-54, `ressource.puml` ; matrices US-25 lignes 36, 37, US-28 ligne 10.
- **Q2** → RG-28.0 (sortes V1 : copie, session, projet Docker Compose de la copie, rattaché par son nom ; images, volumes, caches après la V1), RG-28.1, RG-28.2 (règle du projet Compose), INV-163, glossaire « Ressource », matrice US-28 lignes 1 et 4, `ressource.puml`, `01_story.md`.
- **Q3 / N3-8** → RG-25.12 (« interrompre une exécution »), RG-25.4 « Interrompre », PROP-50, `geste.puml`, `securite.puml`, matrice US-25 ligne 38.
- **N3-6** → `geste.puml` : « déclarer fait » (pilote) gardé par `[jouable]`, RG-23.4 pour « à la main ».
- **N3-7** → RG-21.10 (le déposant non vérifié nomme sa copie, mêmes contrôles, affichée au go), `securite.puml`, `spec-formelle.md`.
- **N3-9** → AC-19.6 « (reporté après la V1) » sur place ; `spec-formelle.md` (arbitrage sur la spec formelle annoté).
- **N3-10** → RG-25.3 (écran du go : révision sur la branche protégée ou non, information seulement), matrice US-25 ligne 39.
- **Sur-spécification RG-9.6** → écartée : les cinq facteurs restent (demande de Quentin).
- **RG-32.3** → non traité (hors du périmètre de cette passe).

## Revue — mémoire partagée

### Questions pour Quentin

**Q-M1 — La question de promotion montre-t-elle des exemples ?** (K-1)
- (a) Oui, calculés à l'affichage depuis l'ABox de la portée où le pilote regarde, jamais stockés dans la question ni dans la TBox.
- (b) Non, seulement la définition du type.
- *Recommandation : (a).* Sans exemple, le pilote accepte un nom à l'aveugle. Q-K6 vise ce qui est persisté et partagé, et le pilote est la même personne dans les deux environnements.

**Q-M2 — Comment éviter l'inondation de la pile ?** (K-5)
- (a) Un parent groupé par portée et par sorte (vocabulaire, contradictions) ; seuil de promotion compté sur des chantiers distincts.
- (b) Une question par nom ou par paire, comme aujourd'hui.
- *Recommandation : (a).* Trente-cinq sessions d'un même chantier ne sont pas trois avis indépendants.

**Q-M3 — Le pilote peut-il défaire une promotion en V1 ?** (K-6)
- (a) Oui : modifier ou retirer une entrée non gelée, en version `n+1`, par une action du pilote.
- (b) Non.
- *Recommandation : (a).* C'est une action de plus et aucun recalcul, puisque tout est dérivé.

**Q-M4 — Une session qui retire ou corrige une connaissance affirmée par le pilote ?** (K-10)
- (a) Permis, avec une alerte au pilote.
- (b) Permis, trace seule (règle actuelle).
- (c) Refusé.
- *Recommandation : (a).* C'est l'erreur que vise la V1, et l'alerte coûte peu.

## Arbitrages de Quentin sur la revue « mémoire partagée » (2026-12-05)

- **Q-M1 :** oui, exemples dans la question de promotion, calculés à l'affichage dans l'environnement courant, jamais stockés dans la TBox.
- **Q-M2 :** **non**, pas de regroupement ni de seuil sur chantiers distincts : un afflux de questions au début est accepté, il se calmera avec le temps.
- **Q-M3 :** oui, une entrée non gelée de la TBox se modifie ou se retire en version n+1 ; les types de départ restent gelés.
- **Q-M4 :** oui, une session peut corriger ou retirer une connaissance écrite par le pilote, avec une alerte au pilote.
- **K-2 (fraîcheur) :** l'empreinte du contenu de chaque fichier concerné est retenue à l'écriture : la fraîcheur ne doit pas dépendre de la survie d'un commit (dépôts tiers en squash, branches supprimées). Quentin préfère les merge commits pour ses propres dépôts.

## Résolution — mémoire partagée

Spécificateur, 2026-12-05. Règles dans `02_specs.md`, AC dans `01_story.md`, `formal/connaissance*.puml` et `spec-formelle.md` reportés, `build.sh` passe.

- **K-1** (Q-K6, Q-M1) → glossaire « TBox », RG-35.2 (la portée cloisonne l'ABox seule), RG-35.8 (une TBox, sans clé, définitions seulement), RG-35.10 (`N_promo` compté **dans une portée**, une question par nom toutes portées confondues, question = définition seule, exemples calculés à l'affichage dans l'environnement courant), AMB-41 tranchée, AMB-42, INV-174, PROP-59, AC-35.6, `connaissance.puml`, `promotion-cycle`, `spec-formelle.md` (Q-K6 arbitrée) ; matrice lignes 28, 29.
- **K-2** → RG-35.3 (empreintes de contenu par chemin, lues à l'écriture, non commité compris ; révision informative), RG-35.13 (comparaison d'empreintes, dans le dépôt du chemin), RG-35.14, glossaires « Attestation », « Fraîcheur », dépendances, INV-169, PROP-61, AC-35.8, `connaissance.puml`, `connaissance-cycle.puml` ; matrice lignes 15, 17 (« à jour » après squash), 26.
- **K-3** → RG-35.8 (aucune `disjointes` de départ ; relation `a_classe`), RG-35.5 et RG-35.7 (`classer` écrit une arête `a_classe` attestée, retirable), RG-35.9, RG-35.11 c (paire = deux arêtes `a_classe`, classe de clé exclue), RG-35.12 (« garder x » retire une arête), INV-171, INV-173 ; matrice lignes 23, 24.
- **K-4** → RG-35.11 b (`valeur` = clé ou énoncé normalisé ; même valeur = accord, jamais contradiction), RG-35.10, INV-176 ; matrice lignes 10 (récrite avec des connaissances), 25.
- **K-5** → écartée par Q-M2 : aucun regroupement nouveau ni seuil sur chantiers ; seul reste le parent par version de TBox (RG-35.12, edge du cahier).
- **K-6** (Q-M3) → RG-35.8 (modifier ou retirer une entrée non gelée, version `n+1`, nom retiré → refusé ; ABox non réécrite : non typée et contradictions recalculées, questions « levées par le pilote »), RG-35.12, RG-25.12 (`actions_pilote`), RG-35.7, INV-174, AC-35.6, `connaissance-cycle.puml`, `promotion-cycle` ; matrice lignes 30, 31.
- **K-7** → RG-35.7 (`vocabulaire` : TBox courante et noms refusés, CLI et MCP), RG-26.7, INV-173, AC-35.4 ; matrice ligne 33.
- **K-8** → RG-35.13 (chemin absent ⇒ à revérifier), RG-35.14 (confirmer refusé « chemin absent », renvoi à corriger) ; matrice ligne 27.
- **K-9** → RG-35.13 (empreinte lue dans le dépôt du chemin), AMB-40.
- **K-10** (Q-M4) → RG-35.14, RG-35.15 (alerte au pilote), PROP-62, AC-35.9, `connaissance-cycle.puml` ; matrice ligne 32.
- **K-11** → RG-35.3 (auteur distinct ; non vérifié = `(outil, identifiant déclaré)`), RG-35.10 (`N_promo` : vérifiés et utilisateur seulement).
- **K-12** → RG-35.1 (forme commune : intitulé, origine, destinataire), RG-35.5 (individu créé implicitement : énoncé = clé, attestation de l'écriture ; individu `session` suit RG-27). `créateur = socle` (question de promotion) non ajouté à RG-19.1 : laissé au plan.
- **K-13** → RG-35.1 (exclusion par défaut de toute règle ou vue qui compte les éléments actifs).
- **K-14** → écartée (Q-M2 : pas d'amortisseur ; la trace suffit).
