---
title: "OpenArbitre — spec formelle du module agents (itération 3)"
date: 2026-12-05
lang: fr
header-includes:
  - \usepackage{newunicodechar}
  - \newunicodechar{→}{\ensuremath{\rightarrow}}
  - \newunicodechar{↔}{\ensuremath{\leftrightarrow}}
  - \newunicodechar{⇒}{\ensuremath{\Rightarrow}}
  - \newunicodechar{⊆}{\ensuremath{\subseteq}}
---

**Statut : itération 3, arbitrages de Quentin intégrés** (spec formelle, revue avocat du diable `05b_da_specs_v4.md` itérations 1 à 3, modèle de menace, Q6). Les règles citées (`RG-x.y`, `INV-n`, `PROP-n`, `AMB`, `CONFLIT`) sont dans `.ctdd/cadre/02_specs.md`. Les diagrammes sources sont dans ce dossier (`*.puml`) ; `build.sh` les rend en PNG et produit ce PDF.

**Périmètre V1 du module agents :** US-19 à US-28, RG-29.1 (une copie de travail par session), US-30, US-32, US-34, la mémoire partagée (US-35 hors RG-35.16, RG-26.7), sur une seule machine (pas de synchronisation). Juste après : US-31. Ébauche : le reste d'US-29. Hors V1 : US-33, `remplace`, BYOK, règles à plusieurs appareils (`[après synchro]`).

# Modèle de menace et de contrôle

![Fenêtre de présence, go, bail, exécution](securite.png)

- **Modèle de menace.** Les agents sont semi-fiables : ils agissent parfois au nom du pilote, y compris sur des composants sensibles, et leur production est relue et revue en CI. La sécurité de V1 vise les **erreurs** (go ambigu, go périmé, double exécution, geste fermé à tort, cible qui a changé) et la **traçabilité**.
- **Risque résiduel assumé.** Un agent malveillant sous le même compte système peut écrire le stockage d'OpenArbitre, piloter l'interface pendant une fenêtre ouverte, ou modifier ce que l'exécuteur lance hors de l'empreinte (fichiers ignorés, configuration git, `PATH`). Aucune règle ne prétend l'en empêcher ; la CI et la revue sont le filet, la trace rend l'écart visible (alerte « fait hors exécuteur »).
- **OpenArbitre lance les sessions** par un lanceur par outil d'exécution (Claude Code d'abord). Une règle qui exige une capacité absente de l'outil est **surveillée** et affichée comme telle (RG-26.5). **Bac à sable au choix de l'utilisateur, par session** ; demandé sans capacité de l'outil, le lancement est refusé (RG-25.14). Au plus `N_sessions` sessions vivantes par chantier.
- **Agents lancés hors d'OpenArbitre** : acceptés, marqués « déposant non vérifié » jusqu'à l'écran du go ; ils nomment leur copie de travail, soumise aux mêmes contrôles ; leurs gestes peuvent mener à une exécution, toujours par le go du pilote (RG-21.10).
- **Fenêtre de présence, sur le modèle de `sudo`** : une preuve biométrique, sur un défi de la machine exécutante, ouvre une fenêtre (15 min ou jusqu'au verrouillage, réglable), tenue en mémoire. Dans la fenêtre, une action du pilote se donne d'un clic sur son écran ; un go sur une **cible critique** redemande la preuve. Elle garde des erreurs et des clics accidentels (RG-25.11).
- **Ce que vérifie la machine exécutante** (l'ordinateur local en V1, RG-26.6) : action reçue par l'interface, fenêtre ouverte, empreinte et version de l'objet principal encore exactes, geste jouable, production ⇒ 30 s depuis la dernière modification, sur sa propre horloge ; un go en double n'est appliqué qu'une fois (RG-25.13).
- **Empreinte et copie de la session** (Q6 b) : commande, portée, cible, dépôt, copie, révision **figée au dépôt du geste** (tête de la copie), répertoire, version de l'objet. Dépôt refusé si la copie a des fichiers suivis modifiés ou si la révision déclarée n'est pas sa tête. L'exécuteur lance **dans la copie de travail de la session**, fichiers ignorés compris, après avoir vérifié tête = révision et fichiers suivis non modifiés ; sinon « révision dépassée » : autorisation caduque, la session redépose depuis sa nouvelle tête et le pilote redonne un go (RG-25.2). L'écran du go dit si la révision est sur la branche protégée (RG-25.3).
- **Bail tenu par la commande** : une seule prise par geste, refusée si le geste est redevenu non jouable (autorisation gardée) ; le bail suit le groupe de processus de la commande, est repris au redémarrage, et borné par `D_exec` ; commande sans entrée. Pendant l'exécution, aucune sortie d'`Actif` : lecture de source appliquée après l'issue, retrait et « fait » refusés ; seul le pilote l'interrompt. Après l'issue, une copie changée marque l'issue. Issue inconnue (interruption comprise) ou échec : sur cible critique, autorisation consommée et le pilote tranche ; sinon relançable sans lui (RG-25.4).
- **Actions du pilote, liste fermée** (dont « interrompre une exécution »), offertes par l'interface seule, jamais par la CLI ni le MCP (RG-25.12, amendement du socle CONFLIT-27). Le serveur de l'interface écoute sur l'adresse de bouclage, contrôle `Host` et `Origin`, refuse toute écriture par `GET` et tout encadrement (RG-25.15).
- **Hors de la construction, et dit** : véracité de la cible, de la portée et de la catégorie déclarées (AMB-30, AMB-38) ; contenu d'un script, fixé par la révision mais non affiché ; risque résiduel ci-dessus.

# Geste

![Cycle de vie d'un geste](geste.png)

Statut stocké du socle : `actif / fait / supprimé` ; `inconnu` est dérivé (source non lue à temps) et bloque toujours (RG-19.3, RG-19.10). Les sous-états de `Actif` sont propres au module agents ; **Bloqué / Jouable sont dérivés du graphe**. Un geste renvoyé reste actif, destinataire agent. Seule une **source tierce** (forge, CI) clôt un geste adressé au pilote ; une source écrite par un agent (dépôt CLI/MCP, liste de tâches de l'outil d'exécution) qui le clôt, ou la session qui le retire, le rend « retiré par l'agent », jamais « répondu » (RG-20.2, RG-20.7).

Invariants tenus : forme, catégorie et objets à l'entrée (INV-101 à INV-106, INV-111, INV-112, INV-158) ; non jouable → ni autorisé, ni fait, ni pris (INV-122) ; empreinte (INV-117) ; production (INV-118) ; vérification à la machine exécutante (PROP-51, PROP-52, PROP-58) ; bail et consommation (PROP-50) ; « fait » du pilote = fait (INV-109) ; rapprochement par la source (PROP-30) ; geste rouvert (PROP-32).

# Session d'agent

![Session d'agent](session.png)

L'état est **une fonction du dernier rapport**, pas une machine : toute valeur rapportée est acceptée, un rapport plus vieux que `A_session` donne `Inconnu`, jamais `Active` (INV-124). Les seules transitions propres à l'outil sont le lancement, la reprise et le rattachement. « Attend le pilote » est dérivé des gestes. Une session introuvable reste listée tant qu'un geste ou une ressource la référence (RG-26.4).

# Chantier et cycle C-TDD

![Chantier et phases](chantier.png)

La liste de phases est propre au chantier, **stockée dans OpenArbitre** (défaut réglé par le pilote), jamais lue dans la branche du chantier ; l'amender, c'est remplacer les phases non validées, par le pilote seul (RG-32.1, RG-32.6). Le cycle est **tenu** à deux endroits : au lancement d'une session (rôle de la phase courante seulement) et au go de fusion (toutes les phases validées) (RG-32.2). Fin : toutes les phases validées et revue principale fusionnée ; une fusion avant donne `Terminé (hors cycle)` avec alerte (RG-32.7). `exige_pilote` vaut vrai par défaut. Mesures par phase, dormance et réouverture : après V1.

# Ressource

![Cycle de vie d'une ressource](ressource.png)

Une ressource appartient à un chantier seulement par un marqueur posé à sa création, sinon elle est orpheline (RG-28.0). Sortes V1 : copie de travail, session, projet Docker Compose lancé depuis une copie du chantier (rattaché par son nom de projet) ; images, volumes et caches après la V1. Une copie référencée par un geste autorisé n'est pas récupérable, et jamais rendue pendant une exécution (RG-28.2). « Récupérable » est évalué au rendu par les règles paramétrables de sa sorte ; la règle par défaut d'une copie de travail lit la fusion dans la forge et compare HEAD à la tête de la revue, ce qui tient avec un squash et une branche supprimée (PROP-54). Rien de non sauvegardé, conversation non archivée comprise, n'est rendu sans le pilote (INV-129). Une copie de travail par session est en V1 (RG-29.1) ; l'écrivain unique vient après.

# Graphe des dépendances

![Graphe des dépendances](graphe.png)

| Sorte | Forme | Acyclique | Effet sur jouable | Règle |
|---|---|---|---|---|
| `bloque` | arête orientée | boucle refusée localement, signalée si fusion | cible non jouable tant que la source est active ou inconnue | RG-19.3 à RG-19.5 |
| `partie_de` | champ `parent` (un seul), profondeur 1 en V1 | oui par construction | aucun ; parent jamais fait seul | RG-19.7 |

Une arête retirée par un auteur non source n'est jamais rétablie par la réaffirmation d'une source (RG-19.9). Après V1 : `remplace` (RG-19.8), `doublon_de`, `produit_par`, `lie_a`.

# Ordre de la pile

Score `Σ w_i·f_i` sur la priorité, l'urgence, ce que l'élément débloque, le temps disponible et le temps nécessaire ; poids réglables, détail affiché (RG-9.6). Le score ne change le rang qu'à l'insertion d'un nouvel élément et sur « appliquer » (RG-9.7) : le geste courant ne saute jamais sous l'effet d'une variation du temps disponible, et il est collant (une insertion se place au plus juste après lui, sauf urgence annoncée). Capacité inconnue : `f_tient` = 0, affiché.

# Mémoire partagée (US-35)

![TBox et ABox](connaissance.png)

Pas de base de graphe : une **connaissance** est un élément du socle de type `connaissance`, hors de toute pile ; ses relations sont des **arêtes typées** à nom libre, sans effet sur la jouabilité (RG-35.1, CONFLIT-28, CONFLIT-29). Portée `(projet, environnement)` fixée à la création, aucune arête entre portées : elle cloisonne l'**ABox** (RG-35.2). Chaque affirmation et chaque confirmation est une **attestation** immuable (auteur, vérifiée, outil, révision informative, **empreintes du contenu** des chemins concernés lues à l'écriture, non commité compris, date) (RG-35.3) ; la fraîcheur compare ces empreintes à celles du lecteur, sans dépendre d'aucun commit (RG-35.13). **Une seule TBox**, commune à tous les environnements, faite de définitions de types seulement [Q-K6] ; la **TBox de départ**, sans `disjointes`, est gelée ; la TBox change par promotion acceptée ou quand le pilote modifie ou retire une entrée non gelée, chaque fois en version `n+1`, sans réécrire l'ABox (RG-35.8). Les étiquettes d'un fichier sont des arêtes `a_classe` attestées (`classer`, RG-35.5) ; les sessions lisent le vocabulaire et les noms refusés (`vocabulaire`, RG-35.7). **Non typée**, **contredite**, **à revérifier**, **confirmée** sont dérivées, jamais stockées (RG-35.9, RG-35.12 à RG-35.14). Contradictions = trois motifs simples, sans raisonneur (RG-35.11).

![Cycle d'une connaissance](connaissance-cycle.png)

![Proposition de promotion](promotion-cycle.png)

Une seule question par contradiction ou par nom candidat, toutes portées confondues (RG-13.7) ; `N_promo` se compte dans une portée ; la question ne stocke que la définition du type, ses exemples sont calculés à l'affichage [Q-M1] ; celles qu'une même version de TBox fait naître sont groupées sous un parent, sans autre regroupement [Q-M2]. Deux arêtes de même valeur sont un accord, pas une contradiction (RG-35.11). Une contradiction qui disparaît sans le pilote donne « levée par <auteur> », jamais « tranchée » (CONFLIT-31). Une session qui retire ou corrige une connaissance de l'utilisateur alerte le pilote [Q-M4]. Une session lancée reçoit la mémoire de son projet et le vocabulaire au lancement, bornée à sa portée (RG-26.7). Après la V1 : doublons et fusion, recherche sémantique (RG-35.16).

## Questions pour Quentin

**Q-K1 — Qu'est-ce qu'un projet ?** (RG-35.2, MANQUE-11)
- (a) Un dépôt = un projet, sans déclaration.
- (b) Un projet déclaré par le pilote (nom, environnement, un ou plusieurs dépôts) ; un dépôt dans un seul projet.
- *Recommandation : (b).* L'environnement doit être posé par le pilote de toute façon (clé de B11), et un projet réel couvre souvent plusieurs dépôts (code et infrastructure) qui partagent conventions et pièges. Coût : un réglage de plus.

**Q-K2 — La fraîcheur se mesure contre quelle révision ?** (RG-35.13, AMB-40)
- (a) Celle du lecteur : la tête de la copie de travail de la session ; la branche par défaut pour le pilote ou un assistant sans copie.
- (b) Toujours la tête de la branche par défaut.
- *Recommandation : (a).* Avec (b), un constat fait sur une branche pas encore fusionnée est « à revérifier » pour tout le monde dès son écriture, y compris pour les sessions sœurs du même chantier. La fraîcheur étant dérivée, la calculer au lecteur ne coûte rien de plus.

**Q-K3 — Une session qui trouve une connaissance fausse la corrige-t-elle elle-même ?** (RG-35.14)
- (a) Oui : nouvelle connaissance `dérivé_de` l'ancienne, ancienne retirée, en une écriture, tracé, sans question.
- (b) Non : elle affirme `contredit`, et le pilote tranche.
- *Recommandation : (a).* Agents semi-fiables : la trace suffit, et la correction est récupérable. Avec (b), chaque passage d'audit remplit la pile de questions ; le pilote ne doit voir que les désaccords entre deux connaissances encore actives.

**Q-K4 — Combien de classes par connaissance ?** (RG-35.5, RG-35.11 c)
- (a) Une classe fixée à la création pour un constat, une décision, un piège, une convention ; les individus à clé (fichier/composant, session) cumulent les classes qu'on leur affirme.
- (b) Classes cumulables partout (affirmations de type séparées).
- (c) Une seule classe partout ; la contrainte `disjointes` ne sert pas en V1.
- *Recommandation : (a).* Un fichier est le seul sujet sur lequel plusieurs sessions posent des étiquettes (« déprécié », « critique ») ; c'est là que `disjointes` détecte quelque chose. Cumuler partout complique la lecture sans cas d'usage.

**Q-K5 — Une arête typée hors de son domaine ou de son codomaine ?** (RG-35.9)
- (a) Acceptée, marquée « non typée », comme un nom inconnu.
- (b) Contradiction, donc une question.
- (c) Refusée.
- *Recommandation : (a).* Du bas vers le haut : l'ABox accepte tout, les questions restent réservées aux désaccords entre faits. Un usage hors domaine récurrent est un signal pour élargir la relation, pas une erreur à trancher.

**Q-K6 — Une TBox pour qui ?** (RG-35.8, AMB-41)
- (a) Une seule pour l'installation.
- (b) Une par environnement (employeur, personnel).
- (c) Une par projet.
- *Recommandation : (b).* (a) fait passer des noms de classes de l'employeur dans le personnel, ce que B11 veut empêcher ; (c) refait les mêmes promotions dans chaque projet. Coût : la TBox porte la clé d'environnement, déjà présente sur chaque connaissance.
- **Arbitré : (a)**, TBox commune ; ABox cloisonnée ; une promotion ne porte que la définition du type (RG-35.8, RG-35.10).

# Architecture

Source : `.ctdd/cadre/03_archi.md`, section « Extension du 2026-12-05 », qui détaille les crates, les données, les ports, les amendements du socle et les conflits tranchés.

![Composants et crates](archi-composants.png)

- **Socle** : `arbitre-core` reçoit l'élément, les arêtes, le graphe, `inconnu`, le rapprochement de source, la fenêtre de présence (pure) et les ports `Repo`, `Forge`, `TextIndex` (CONFLIT-18). `arbitre-memory` (no_std, nouveau) porte la TBox, les contradictions, la promotion et la fraîcheur. `arbitre-sqlite` ajoute un index FTS5 trigramme des intitulés, tenu dans la transaction d'écriture. `arbitre-sources` (nouveau) adapte git (CLI) et GitHub (`gh`).
- **Modules**, qui ne dépendent que du socle : `arbitre-plan` (extension de l'élément, score, insertion, geste courant), `arbitre-agents` (gestes, empreinte, chantiers, sessions, rôles, ressources, exécuteur, lanceur Claude Code), `arbitre-diff`.
- **Interfaces** (binaire `arbitre`) : CLI et `arbitre mcp`, dérivées du catalogue sans les actions `pilot_only` ; `arbitre serve`, surface GUI sur l'adresse de bouclage, seule à produire une action du pilote ; `arbitre agents exec`, enveloppe d'une exécution. `arbitre-web` (Leptos) est un client léger de `serve` en V1.

![Déploiement sur une seule machine](archi-deploiement.png)

Aucun RPC entre processus d'arbitre : ils partagent le fichier SQLite (WAL). Le **bail** d'une exécution est un verrou `flock` sur le fichier de sortie de la commande, hérité par tout son groupe de processus : il tient tant qu'un processus du groupe vit et se relit au redémarrage par `try_lock` (RG-25.4, RG-27.1). Seul flux réseau interne : navigateur ↔ `serve`, sur 127.0.0.1 (RG-25.15).

![Séquence 1 : dépôt, pile, fenêtre, go, bail, exécution](archi-seq-geste.png)

![Séquence 2 : constat, contradiction, question](archi-seq-memoire.png)

**Amendements du socle** (mini-cycle `ST-Ax`) : A-1 drapeau `pilot_only` du catalogue ; A-2 parité `GUI \ pilot_only ⊆ CLI ⊆ MCP` dans le test de conformité (CONFLIT-27) ; A-3 élément, arêtes et `ModuleStore` étendu, en une transaction ; A-4 identité de l'appelant dans `Context` ; A-5 actions et données de la mémoire au socle, mots réservés ; A-6 ports `Repo`, `Forge`, `TextIndex` ; A-7 dépendances (`tiny_http`, `p256`, `sha2`, `leptos`) ; A-8 CI des frontières. `Store` est inchangé.

# Plan (v4.1)

Source : `.ctdd/cadre/04_plan.md` (v4.1), qui détaille les fiches, les collisions et le calendrier ; revue : `05c_da_plan_v4.md`.

![Stories de la V1 par voie, et leurs dépendances](plan-v4.png)

- **Voies V1, toutes ouvertes en même temps (mode berserk)** : F (socle étendu : ST-A1, ST-07, ST-41, ST-42), P (planning : ST-05, ST-06), A (agents : S7, ST-33, ST-44, ST-37, ST-38a, ST-39, ST-38b), U (interface du pilote et sources : S6, ST-35, ST-34, ST-36), D (decision diff : ST-22 reprise à la phase 4, puis ST-23 à ST-32). Le téléphone (voie M) et l'agenda (suite de P) viennent après la V1 ; US-31 (ST-43) juste après.
- **Un propriétaire à la fois par répertoire partagé** : `arbitre-agents` à A seule ; `serve/` à U, puis à A pour une ligne en ST-38a ; `arbitre-sources` passe de A à U (ST-34) puis revient à A, garanti par les arêtes.
- **Amendements du socle** : ST-A1 ne gèle que ce que plusieurs voies partagent ou ce que J1 exige. PR 1 (A-3, A-4, `Repo`), puis PR 2 (A-1, A-2, `Forge`, réglages, A-7 complété), puis CI-1 (A-8, `ci-change`). Les formats à consommateur unique naissent avec leur story.
- **CI** : aucun fichier `*-st01-*` modifié ; ajouts en PR `ci-change` dédiées (CI-1, CI-35, PR 0 de ST-22), label posé par Quentin seul.
- **J0** (pile en CLI, gestes visibles) : soirée 7. **J1, premier jalon utilisable** (journée et gestes des agents pilotés depuis OpenArbitre ; réponse, caducité et issue lues par la session, ST-44) : ST-A1, ST-05, ST-06, ST-33, ST-44, S6, ST-35, ST-34, ST-36, ST-37, **soirée 10**. **V1** : **soirée 17**. Coefficients mesurés (`k_m` = 1,89, `k_a` = 1,67), contention de cinq cycles supposée (`c` = 1,3, `k_m` effectif 2,46), budget relevé à 6,0 points par soirée, plusieurs cycles forts à la fois ; recalibrage précoce après la soirée 3 (G-4b), avec repli à 3 cycles écrit d'avance.
- **Garde de performance** d'`arbitre serve` : réveils au repos comptés en CI (`scripts/ci.d/70-st35-serve-idle.sh`) ; CPU et mémoire mesurés sur le Mac (`scripts/local/serve-footprint.sh`) ; seuils fixés par S6.

# Arbitrages de Quentin

Sur la spec formelle (2026-12-05) : statut `inconnu` au socle ; `bloque`, `partie_de`, `remplace` en V1 (`remplace` reporté après la V1 à l'itération 2) ; ordre proposé par score, ordre final de l'utilisateur ; première réponse reçue par la machine exécutante ; phases propres au chantier et amendables ; actions du pilote par l'interface seule.

Sur la revue avocat du diable (2026-12-05) : OpenArbitre lance les sessions ; fenêtre de présence sur le modèle de `sudo` ; PWA locale avant le téléphone ; score appliqué à l'insertion et sur « appliquer » ; échec consommant sur cible critique seulement ; périmètre V1 ci-dessus.

Sur l'itération 2 (2026-12-05) : OpenArbitre exécute lui-même, sous bail exclusif ; une copie de travail par session ; modèle de menace (erreurs et traçabilité, agent malveillant du même compte = risque accepté) ; bac à sable au choix par session ; issue inconnue relançable sur cible non critique, tranchée par le pilote sur cible critique ; déposants non vérifiés acceptés ; phases stockées dans OpenArbitre, pilote seul ; `remplace` après V1.

Sur la mémoire partagée (2026-12-05) : Q-K1 à Q-K5 selon les recommandations ; Q-K6 (a), TBox commune ; revue : exemples calculés à l'affichage, aucun garde-débit, entrée non gelée modifiable ou retirable, alerte au pilote, fraîcheur par empreinte de contenu.

Sur l'itération 3 (2026-12-05) : exécution dans la copie de travail de la session, après contrôle de tête et de fichiers suivis (Q6 b) ; go caduc → la session redépose, le pilote redonne un go ; ménage V1 = copies, sessions, projets Docker Compose ; « interrompre une exécution » réservé au pilote ; les cinq facteurs du score restent.
