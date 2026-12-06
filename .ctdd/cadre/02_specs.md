# Spécifications Fonctionnelles — OpenArbitre, cadre global (socle, planning, decision diff, agents)

## Traçabilité
- Source : `.ctdd/cadre/01_story.md` (cahier des charges StoryWriter), section « Arbitrages de Quentin (2026-11-02) » incluse et faisant foi ; `.ctdd/cadre/inputs/plan-decision-diff-2026-10-02.md` pour la partie C ; `CADRAGE.md` l'emporte en cas de contradiction.
- Date : 2026-11-02 ; étendu le 2026-12-05 (US-19 à US-32, US-34 provisoire) d'après `.ctdd/cadre/01_story.md` (arbitrages du 2026-12-05, réponses QD-1 à QD-4, priorités), `.ctdd/cadre/bande-agents-2026-12-05.md` (besoins, douleurs, §5 invariants de sécurité) et `CADRAGE.md` (complété le 2026-12-05). Spec formelle : `.ctdd/cadre/formal/spec-formelle.md`. Itération 2 du 2026-12-05 : résolution de la revue avocat du diable `.ctdd/cadre/05b_da_specs_v4.md` (F-1 à F-20) selon les arbitrages de sa section finale. Itération 3 du 2026-12-05 : résolution de la « Revue itération 2 » (N-1 à N-20, sur-spécification) selon le modèle de menace et les réponses de Quentin (même fichier, section « Résolution (itération 3) »). Extension du 2026-12-05 : US-35, mémoire partagée par projet (besoin B12), et RG-26.7, d'après la section « Arbitrages de Quentin sur la mémoire partagée » de `01_story.md` ; `[ARB-K]` renvoie à ces arbitrages.
- Statut : DRAFT
- Portée : cadre global, cycle sans code. Les questions « renvoyées au cycle de chaque story » restent ouvertes, sans option (listées dans `Conflits et ambiguïtés`, lignes `RENVOI-*`).
- Contexte codebase : workspace Rust vide (`crates/core`, `crates/cli`, squelettes). Aucune interface existante à respecter.

### Conventions de ce document
- `RG-Gn` : règle métier globale n° n du cahier (RG-1 à RG-12 du cahier, renommées pour ne pas se confondre avec les règles `RG-x.y` ci-dessous). RG-G8 est retirée le 2026-12-05 ; son numéro est conservé.
- `[ARB]` : la règle découle d'un arbitrage du 2026-11-02. `[ARB-12]` : d'un arbitrage du 2026-12-05 (réponses QD-1 à QD-4 comprises). `[ARB-DA n]` : de l'arbitrage n sur la revue avocat du diable des specs v4 (`05b_da_specs_v4.md`). `F-n` : faille de cette revue que la règle résout.
- `[hors V1]` : identifiant d'une story hors du périmètre V1 du module agents (ébauche). `[après synchro]` : règle qui suppose plusieurs appareils ; la V1 n'a pas de synchronisation, elle ne s'exerce qu'après. `retiré` : identifiant abandonné, jamais réattribué.
- `[DÉRIVÉE]` : règle absente du cahier en toutes lettres mais nécessaire pour qu'une AC soit tenable ; à valider.
- `[À DÉFINIR]` : valeur ou critère manquant, à fixer au cycle de la story concernée.
- `[RENVOI]` : question renvoyée au cycle de la story ; aucune option proposée.
- Durées exprimées en minutes. 7 h 30 = 450 min.

## Glossaire du domaine

| Terme | Définition |
|-------|-----------|
| Socle | Partie commune à tous les modules : stockage, synchronisation, surfaces, adaptateur d'IA, mécanisme de modules. |
| Module | Ensemble de fonctions activable indépendamment : `planning`, `decision diff` ou `agents`. |
| Surface | Point d'accès à une même logique : interface graphique (navigateur, ordinateur ou téléphone), ligne de commande, serveur d'outils pour assistant (MCP). |
| Action | Opération offerte par un module ou le socle, identique sur toutes les surfaces (RG-G3). |
| Catalogue d'actions | Liste des actions exposées par une surface. |
| Appareil | Installation de l'outil sur une machine (ordinateur ou téléphone), avec son propre stockage local. |
| Relais | Service hébergé par l'utilisateur qui recopie les écritures entre appareils, sans pouvoir les lire. |
| Écriture | Changement de la valeur d'un champ d'une donnée, porteur d'une estampille. |
| Estampille | Marque d'ordre associée à chaque écriture d'un champ (« horloge par champ » de l'arbitrage). |
| Suppression datée | Écriture qui marque une donnée comme supprimée, porteuse d'une estampille comme les autres. |
| Fusion | Combinaison de deux états de données en un état unique selon la règle « dernière écriture gagne, champ par champ ». |
| Version écartée | Valeur d'un champ perdue lors d'une fusion ; reste récupérable. |
| Conflit de synchronisation | Deux écritures sur le même champ dont aucune n'a été faite en connaissance de l'autre. |
| Export | Fichier lisible contenant l'intégralité des données de l'utilisateur, tous modules confondus. |
| Fournisseur d'IA | Service ou modèle local que l'outil sollicite pour les fonctions qui exigent de l'IA (Claude, GPT, Mistral, modèle local). |
| Assistant | Agent d'IA de l'utilisateur qui agit via la surface MCP ; auteur « assistant » dans l'historique. |
| Historique | Journal consultable des actions passées (éléments faits, actions de l'assistant, versions écartées). |
| Élément | Objet du socle, commun à tous les modules (US-19) : intitulé, type, statut, origine (créateur et objet d'origine), destinataire, parent éventuel, échéance éventuelle. Le planning y ajoute durée et son origine, rang, priorité (0, 1, 2), jour planifié, marque d'urgence, sujet public. |
| Type d'élément | `geste`, `décision en attente` ou `engagement daté`. |
| Statut d'élément | Stocké : `actif`, `fait` ou `supprimé`. Affiché : les mêmes, plus `inconnu`, dérivé d'un élément actif dont la source n'est pas lue à temps (RG-19.10). |
| Pile | Ensemble des éléments actifs (inconnus compris), ordonnés par rang en un ordre total. Pile du pilote : ceux dont il est destinataire. |
| Score, ordre proposé | Combinaison pondérée, réglable et détaillée de la priorité, de l'urgence, de ce que l'élément débloque, du temps disponible et du temps nécessaire (RG-9.6) ; ne change le rang qu'à l'insertion et sur « appliquer » (RG-9.7). |
| Rang | Position d'un élément dans la pile. |
| Durée proposée / fixée | Durée d'un élément ; « proposée » si calculée par l'outil, « fixée » si saisie ou corrigée par l'utilisateur. |
| Correction | Fixation par l'utilisateur d'une durée différente de la durée proposée. |
| Éléments semblables | Deux éléments de même type dont les intitulés sont proches (RG-7.6). |
| Jour planifié | Jour auquel un élément est affecté. Un élément sans jour planifié est « non planifié ». |
| Jour travaillé | Lundi à vendredi. |
| Agenda en lecture | Agenda dont les occurrences comptent dans la capacité ; il peut y en avoir plusieurs [ARB]. |
| Agenda en écriture | L'unique agenda où l'outil pose ses blocs [ARB]. |
| Occurrence | Événement d'agenda daté (début, fin), récurrences déjà dépliées [ARB]. |
| Réunion comptée | Occurrence qui réduit la capacité (RG-8.1). |
| Événement de l'outil | Occurrence créée par l'outil dans l'agenda en écriture (bloc ou bloc quotidien). |
| Capacité d'un jour | Temps disponible ce jour-là (RG-8.2). |
| Charge d'un jour | Somme des durées des éléments actifs planifiés ce jour-là (RG-8.3). |
| Débordement | Charge > capacité ; l'excès est la différence. |
| Petit geste | Élément de durée < 30 min. |
| Bloc | Événement de l'outil qui réserve le temps d'un élément de durée ≥ 30 min. |
| Bloc quotidien | Événement de l'outil unique par jour qui regroupe les petits gestes. |
| Sujet public | Texte choisi par l'utilisateur pour le titre visible d'un bloc, distinct de l'intitulé. |
| En retard | Élément actif dont l'échéance est passée ou dont le jour planifié tombe après l'échéance (RG-6.3). |
| Urgent | Élément marqué urgent par l'utilisateur, ou dont l'échéance tombe avant le premier jour où il pourrait être placé (RG-13.3). |
| Question | Situation soumise à l'utilisateur (urgence, débordement) avec des choix concrets ; rien n'est déplacé pour la résoudre avant sa réponse. |
| Planification hebdomadaire | Placement des éléments non planifiés sur les jours de la semaine, au premier jour travaillé. |
| Recalcul | Relecture de l'agenda, mise à jour des capacités, prise en compte des blocs déplacés, détection des débordements ; chaque matin. |
| Dépôt | Dépôt de code versionné analysé par le module decision diff. |
| Invariant de dépôt | Règle déclarée par le mainteneur dans le fichier d'invariants du dépôt (nom, description, règle). À ne pas confondre avec le tag `@Invariant` de C-TDD. |
| Fichier d'invariants | Fichier versionné du dépôt qui contient les invariants de dépôt. |
| Famille d'invariant | Forme de règle exprimable en v1 : frontière d'import, usage des types du domaine, appel interdit [ARB]. |
| Portée | Ensemble des fichiers ou modules du dépôt auxquels une règle s'applique. |
| Vérification | Évaluation déterministe, sans IA, des invariants de dépôt sur un état du code. |
| Verdict | Résultat de la vérification : `succès` ou `échec`, accompagné d'un rapport. |
| Violation | Endroit du code (fichier, ligne) qui contredit un invariant de dépôt. |
| Modification proposée | Écart entre une base et une tête de code (une PR). |
| Itération | Version successive de la tête d'une même modification proposée. |
| Décision | Arbitrage porté par une modification proposée, résumé en une phrase et rattaché à des emplacements du code. |
| Origine d'une décision | `structurelle` (extraite sans IA, déterministe) ou `proposée par IA` (optionnelle, jamais bloquante) [ARB]. |
| Statut de couverture | `respecte`, `viole` ou `non couverte` par les invariants de dépôt. |
| État de revue | `à relire`, `acceptée` ou `rejetée`. |
| Fichier de décisions | Fichier versionné du dépôt (par ex. sous `.arbitre/decisions/`) qui conserve les états de revue [ARB]. |
| Identité de décision | Clé stable d'une décision d'une itération à l'autre, calculée sur le contenu (RG-17.1). |
| Invariant candidat | Invariant de dépôt proposé par l'outil, non encore adopté. |
| Preuve | Emplacement où un candidat est respecté. |
| Contre-exemple | Emplacement où un candidat est déjà violé. |
| Origine (d'un élément) | Créateur (module, utilisateur ou source) et, pour une source, identifiant de l'objet d'origine (RG-19.1, RG-20.1). À ne pas confondre avec l'origine d'une durée ou d'une décision. |
| Relation « bloque » | Relation orientée entre éléments : `b bloque e` (RG-19.3). Autre sorte en V1 : `partie_de` (champ `parent`, RG-19.7) ; `remplace` après V1 (RG-19.8). |
| Bloqueur actif | Élément actif qui bloque un élément donné. |
| Jouable | Élément actif sans bloqueur actif, hors boucle ; valeur dérivée, jamais saisie (RG-19.3). |
| Débloque | Nombre d'éléments actifs atteignables par « bloque », directement ou par ricochet (RG-19.4). |
| Source | Adaptateur du socle qui crée, met à jour et clôt des éléments à partir d'un outil externe (agenda, forge, outil de suivi, outil d'exécution d'agents, dépôt par CLI/MCP). |
| Source tierce / source écrite par un agent | Une source tierce lit un outil dont l'état n'est pas écrit par les agents (forge, chaîne d'intégration, suivi, agenda) ; une source écrite par un agent lit ce qu'un agent écrit (dépôt par CLI/MCP, liste de tâches de l'outil d'exécution). Seule une source tierce clôt un geste adressé au pilote (RG-20.7). |
| Modèle de menace | Agents semi-fiables : la sécurité de V1 vise les erreurs (go ambigu ou périmé, double exécution, geste fermé à tort, cible qui a changé) et la traçabilité, pas un agent malveillant sous le même compte système (risque accepté, CI et revue en filet). |
| Lecture | Relevé de l'état d'une source ou d'un outil de référence à un instant ; son âge est toujours visible (RG-23.5). |
| Non à jour | Qualifie une pile vide dont une source n'est pas lue à temps (RG-23.5) ; pour un élément, c'est le statut `inconnu`. |
| Pilote | Utilisateur qui conduit plusieurs sessions d'agent en parallèle ; seul à autoriser (RG-G12). |
| Session (d'agent) | Agent en cours d'exécution dans un outil d'exécution, rattaché à un chantier et à un rôle ; lancée par OpenArbitre (RG-26.5), en bac à sable ou non au choix de l'utilisateur (RG-25.14), ou lancée hors d'OpenArbitre (« déposant non vérifié », accepté). |
| Lanceur | Adaptateur d'un outil d'exécution qui lance, lit, joint, restreint, arrête et reprend des sessions, selon les capacités qu'il déclare (RG-26.5). |
| Tenue / surveillée | Une règle est tenue quand l'outil est sur le chemin (il empêche) ; surveillée quand il ne peut que constater et signaler, faute de capacité (RG-26.5). |
| Machine exécutante | En V1, l'ordinateur local : seul à exécuter les gestes et à accepter les actions du pilote (RG-26.6). |
| Exécuteur | Partie d'OpenArbitre qui exécute un geste autorisé sur la machine exécutante, dans la copie de travail de la session, après avoir vérifié que la révision et les fichiers suivis n'ont pas changé depuis le go (fichiers ignorés compris tels quels, Q6 (b)), sous bail exclusif tenu par la commande ; jamais dans une extraction à lui (RG-25.2, RG-25.4). |
| Outil d'exécution | Logiciel qui fait tourner les sessions (Claude Code ou autre) ; une source parmi d'autres (RG-G10). |
| Geste | Élément créé par le module agents, attendu du pilote, d'une des trois formes : « à autoriser », « à la main », « décision » (go, ✋, ? dans la bande). |
| Portée d'exécution | Niveau d'effet d'un geste « à autoriser » : brouillon, préproduction, fusion, production. Distinct de la « portée » d'un invariant de dépôt [AMB-36]. |
| Empreinte | Condensé de tout ce qui sera exécuté : commande, portée, cible, dépôt, révision figée au dépôt du geste, répertoire relatif, version de l'objet principal (RG-25.2). |
| Cible | Système visé par un geste « à autoriser », déclaré par la session (RG-22.1). |
| Cible critique | Cible déclarée critique par le pilote, sous-ensemble de la production : preuve de présence à chaque go, un échec consomme l'autorisation (RG-25.4, RG-25.11). |
| Objet (d'un geste) | `(sorte, localisateur, version vue)` ; le premier est l'objet principal ; vérifiable si une source sait lire sa sorte (RG-22.7). |
| Fenêtre de présence | Période ouverte par une preuve biométrique (Touch ID, passkey), 15 min par défaut ou jusqu'au verrouillage, pendant laquelle une action du pilote se donne d'un clic ; garde contre les erreurs et les clics accidentels (RG-25.11). |
| Actions du pilote | Liste fermée d'actions offertes par l'interface seule et vérifiées par la machine exécutante (RG-25.12). |
| Autorisation | Accord du pilote sur une empreinte, pour un geste, donné dans une fenêtre de présence ; consommée par une exécution réussie, ou par un échec ou une issue inconnue sur cible critique (RG-25.4). |
| Catégorie (d'un geste) | Raison pour laquelle seul le pilote peut le faire : console tierce, authentification forte, valeur secrète, approbation engageante, décision réelle (RG-24.1). |
| Destinataire | Pilote ou agent ; un geste renvoyé par le pilote a un agent pour destinataire (RG-24.4). |
| Lot de cadrage | Questions rendues ensemble par une session en fin de phase, présentées comme une unité (RG-21.6). |
| Chantier | Unité de travail suivie par un cycle C-TDD, à laquelle se rattachent sessions, gestes et ressources ; terminé (fusion), abandonné, ou constaté fini par le pilote. |
| Phase | Étape du cycle C-TDD d'un chantier, d'état fermée, en cours, à valider ou validée ; liste propre au chantier, stockée dans OpenArbitre, amendable par le pilote seul (RG-32.1, RG-32.6). |
| Rôle | Fonction d'une session (lecteur, codeur, relecteur, décideur…) qui détermine son modèle (RG-30.1). |
| Modèle de repli | Modèle déclaré à l'avance pour un rôle, utilisé quand une limite bloque le modèle principal (RG-31.3). |
| Limite | Plafond d'usage ou de coût d'un fournisseur, sur une période. |
| Ressource | Ce qu'un chantier crée sur la machine. En V1 : copie de travail, session, projet Docker Compose lancé depuis une copie de travail du chantier (RG-28.0) ; images, volumes et caches après la V1 (réponse Q2, itération 3). |
| Sorte (de ressource) | Famille de ressources à laquelle s'appliquent des règles de récupérabilité paramétrables (RG-28.2). |
| Récupérable | Ressource dont toutes les règles de sa sorte sont satisfaites au moment du rendu ; rendue d'office (RG-28.2). |
| Rendre | Supprimer une ressource de la machine en fin de chantier, en le journalisant. |
| Écrivain | Session qui tient une ressource partagée en écriture ; au plus un à la fois (RG-29.2). |
| Mémoire (d'un projet) | Ensemble des connaissances et arêtes typées d'une portée, plus la TBox qui les décrit (US-35). |
| Projet | Déclaré par le pilote : nom, environnement (employeur ou personnel), un ou plusieurs dépôts ; un chantier appartient au projet de son dépôt (RG-35.2). |
| Portée (d'une connaissance) | `(projet, environnement)`, fixée à la création. Distincte de la portée d'exécution et de la portée d'un invariant [AMB-39]. |
| Connaissance | Élément du socle de type `connaissance`, hors de toute pile : classes, énoncé, portée, attestations, arêtes typées (RG-35.1). |
| Constat | Connaissance de classe `constat` : ce qu'une session a découvert en travaillant (problème, fait sur le code), visible des autres sessions dès son écriture. |
| TBox | Vocabulaire versionné de la mémoire, **un seul pour l'installation, commun à tous les environnements** (Q-K6) : classes, relations (nom, domaine, codomaine) et contraintes (`une_seule_valeur`, `disjointes`) ; seul le pilote le fait évoluer, par promotion ou en modifiant ou retirant une entrée non gelée (RG-35.8). |
| ABox | Les faits affirmés : connaissances, individus à clé et arêtes typées, avec leurs attestations ; on y affirme librement, même hors TBox. |
| Non typée | Connaissance qui emploie une classe ou une relation absente de la TBox courante, ou hors de son domaine ou codomaine ; dérivé, jamais bloquant (RG-35.9). |
| Promotion | Entrée dans la TBox d'une classe ou d'une relation née dans l'ABox, proposée au pilote par une question quand assez d'auteurs l'emploient (RG-35.10). |
| Attestation | Trace d'une affirmation ou d'une confirmation : auteur, vérifiée ou non, outil d'exécution, révision, empreintes des chemins concernés, date ; jamais modifiée (RG-35.3). |
| Individu à clé | Connaissance identifiée par une clé : `fichier/composant` par `(dépôt, chemin)`, `session` par son identité ; au plus un actif par clé et par portée (RG-35.5). |
| Contradiction | Paire de connaissances ou d'arêtes actives liée par `contredit`, ou qui viole une contrainte de la TBox (RG-35.11). |
| Fraîcheur | Une connaissance qui concerne un fichier est « à revérifier » si l'empreinte du contenu de ce fichier, retenue par sa dernière attestation, diffère de celle que voit le lecteur ; dérivée, jamais stockée (RG-35.13). |

## Spécifications par User Story

### SPEC-US-1 : Garder ses données sur sa machine
**Réf :** US-1, RG-G4, RG-G7 ; arbitrages « Stockage », « Import sur une machine non vide »

#### Règles métier formalisées

**RG-1.1 : Usage complet hors ligne** `@Property`
- **Réf AC :** [US-1/AC-1.1]
- **Pré-conditions :** appareil sans aucun accès réseau.
- **Post-conditions :** l'opération est appliquée et visible à toute lecture ultérieure sur cet appareil.
- **État externe requis :** disponibilité du réseau.
- **Simulateur nécessaire :** simulateur de réseau coupé (toute sortie réseau échoue) sur un appareil.
- **Expression formelle :** `∀ type de donnée D d'un module activé ou du socle, ∀ op ∈ {lire, créer, modifier, supprimer}, réseau = coupé → op(D) réussit ∧ lire(D) reflète op`.
- **Cas d'erreur :**
  - Fonction dont la description exige un service externe (lecture d'agenda, fournisseur d'IA, relais) → elle se dégrade selon sa propre règle (RG-2.6, RG-4.5, RG-8.5, RG-10.6) ; aucune autre fonction n'est affectée.

**RG-1.2 : Aucun envoi à un tiers non choisi** `@Property`
- **Réf AC :** [US-1/AC-1.2], [US-2/AC-2.3]
- **Pré-conditions :** aucune.
- **Post-conditions :** aucune donnée n'a quitté l'appareil vers une destination non autorisée.
- **État externe requis :** agendas connectés, fournisseur d'IA choisi, relais configuré ; déclencheur de chaque envoi.
- **Simulateur nécessaire :** observateur réseau qui enregistre chaque envoi (destination, contenu, action déclenchante).
- **Expression formelle :** `∀ envoi s, destination(s) ∈ {agendas connectés, fournisseur d'IA choisi, relais de l'utilisateur} ∧ (destination(s) ∈ {agenda, fournisseur d'IA} → s est causé par une sollicitation)`. Le relais n'est pas un tiers (AC-2.3) mais ne reçoit que des données illisibles (RG-2.8). Ce qui est écrit dans l'agenda est limité par RG-11.2.
- **Cas d'erreur :**
  - Envoi vers une destination hors liste → violation bloquante.
  - Lecture d'agenda ou pose de bloc lors du recalcul automatique → voir [CONFLIT-8].

**RG-1.3 : Export intégral et réimport sans perte** `@Invariant` `[CLASSIFICATION À VALIDER]`
- **Réf AC :** [US-1/AC-1.3]
- **Pré-conditions :** état de données S quelconque.
- **Post-conditions :** un fichier lisible (format textuel documenté) contient tout S.
- **Expression formelle :** `∀ S, import(∅, export(S)) ≡ S`, où S inclut les données de tous les modules (activés ou non), l'historique, les versions écartées et les estampilles (nécessaires pour que l'import soit une fusion, RG-1.4).
- **Cas d'erreur :**
  - Échec d'écriture du fichier d'export → erreur explicite, aucune donnée modifiée.
- *Classification à valider : la règle porte sur une fonction pure de S, mais sa vérification traverse le stockage.*

**RG-1.4 : Import = fusion** `@Invariant` [ARB]
- **Réf AC :** [US-1/AC-1.3], arbitrage « Import sur une machine non vide »
- **Pré-conditions :** fichier d'export valide ; état local T quelconque (vide ou non).
- **Post-conditions :** l'état local est la fusion de T et du contenu importé.
- **Expression formelle :** `∀ T, S : import(T, export(S)) = fusion(T, S)` (fusion définie en RG-2.1 à RG-2.4). Aucun mode « remplacement ».
- **Cas d'erreur :** voir RG-1.5.

**RG-1.5 : Import atomique** `@Invariant`
- **Réf AC :** [US-1/AC-1.3] edge « fichier abîmé »
- **Pré-conditions :** fichier F présenté à l'import.
- **Post-conditions :** soit F est entièrement fusionné, soit l'état est strictement inchangé.
- **Expression formelle :** `invalide(F) → état_après = état_avant ∧ message(cause)` ; `invalide(F) ⇔ illisible ∨ tronqué ∨ incohérent ∨ format inconnu`.
- **Cas d'erreur :**
  - Fichier illisible, tronqué, incohérent, format inconnu → refus total, message qui nomme la cause.

**RG-1.6 : Durabilité des modifications confirmées** `@Property`
- **Réf AC :** [US-1/AC-1.4]
- **Pré-conditions :** une modification m a été confirmée à l'utilisateur.
- **Post-conditions :** m est présente à la réouverture, quel que soit le mode d'arrêt.
- **État externe requis :** moment de l'arrêt brutal.
- **Simulateur nécessaire :** simulateur d'arrêt brutal à un instant arbitraire (avant, pendant, après confirmation).
- **Expression formelle :** `∀ m, confirmée(m) avant arrêt → présente(m) après réouverture` ; `[DÉRIVÉE] ¬confirmée(m) → m appliquée entièrement ou pas du tout`.
- **Cas d'erreur :**
  - Arrêt pendant une modification non confirmée → aucune donnée existante n'est altérée.

**RG-1.7 : Disque plein** `@Property`
- **Réf AC :** [US-1] edge « disque plein »
- **Pré-conditions :** espace de stockage insuffisant.
- **Post-conditions :** modification refusée, non confirmée, état antérieur intact.
- **État externe requis :** espace disque disponible.
- **Simulateur nécessaire :** simulateur de stockage plein.
- **Expression formelle :** `stockage_plein → op refusée ∧ message explicite ∧ état_après = état_avant`.
- **Cas d'erreur :** c'est le cas d'erreur.

#### Matrice de cas — US-1

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Créer un élément hors ligne | Nominal | création | réseau coupé | élément créé et relu | RG-1.1 |
| 2 | Supprimer hors ligne | Nominal | suppression | réseau coupé | suppression appliquée | RG-1.1 |
| 3 | Rafraîchir l'agenda hors ligne | Edge | recalcul | réseau coupé | capacité « non à jour », reste utilisable | RG-1.1, RG-8.5 |
| 4 | Export puis import sur machine vide | Nominal | export(S) | machine vide | état ≡ S, versions écartées et estampilles comprises | RG-1.3 |
| 5 | Import sur machine non vide | Nominal | export(S) | état T | état = fusion(T, S) | RG-1.4 |
| 6 | Import de fichier tronqué | Erreur | F tronqué | état T | refus, message, état = T | RG-1.5 |
| 7 | Import d'un fichier d'un module désactivé | Edge | export avec données decision diff | decision diff désactivé | données conservées, invisibles | RG-1.4, RG-5.5 |
| 8 | Arrêt brutal après confirmation | Edge | modification confirmée | arrêt forcé | modification présente | RG-1.6 |
| 9 | Arrêt brutal pendant écriture | Edge | modification en cours | arrêt forcé | appliquée entièrement ou pas du tout | RG-1.6 |
| 10 | Disque plein | Erreur | modification | stockage plein | refus explicite, rien d'altéré | RG-1.7 |
| 11 | Envoi vers un service non choisi | Erreur | toute action | observateur réseau | aucun envoi hors liste | RG-1.2 |

### SPEC-US-2 : Retrouver ses données sur son téléphone
**Réf :** US-2, RG-G4, RG-G7 ; arbitrage « Conflits de synchronisation »

#### Règles métier formalisées

**RG-2.1 : Dernière écriture gagne, champ par champ** `@Invariant` [ARB]
- **Réf AC :** [US-2/AC-2.6], arbitrage « Conflits »
- **Pré-conditions :** deux valeurs v1, v2 d'un même champ, d'estampilles t1, t2.
- **Post-conditions :** la valeur retenue est celle de plus grande estampille ; égalité départagée par un ordre total déterministe (par ex. identité d'appareil).
- **Expression formelle :** `fusion_champ((v1,t1),(v2,t2)) = (t1,a1) > (t2,a2) ? v1 : v2`, où `a` est l'identité de l'appareil auteur et `>` un ordre total.
- **Cas d'erreur :**
  - Horloges d'appareils décalées → voir [CONFLIT-4].

**RG-2.2 : Convergence de la fusion** `@Invariant`
- **Réf AC :** [US-2/AC-2.1], [US-2/AC-2.2], RG-G4
- **Pré-conditions :** ensembles d'écritures quelconques.
- **Post-conditions :** deux appareils ayant reçu les mêmes écritures, dans n'importe quel ordre, ont le même état.
- **Expression formelle :** `fusion` est commutative, associative et idempotente : `fusion(A,B)=fusion(B,A)`, `fusion(A,fusion(B,C))=fusion(fusion(A,B),C)`, `fusion(A,A)=A`.
- **Cas d'erreur :** aucun (propriété algébrique).

**RG-2.3 : Suppression = écriture datée** `@Invariant` [ARB]
- **Réf AC :** [US-2/AC-2.6], edge « supprimée d'un côté, modifiée de l'autre »
- **Pré-conditions :** une donnée porte une suppression datée t_s et des écritures de champs.
- **Post-conditions :** la plus récente des deux l'emporte, suppression ou modification.
- **Expression formelle :** `supprimée(d) ⇔ t_s(d) > max_f t(d, f)` — comparaison à valider, voir [CONFLIT-3].
- **Cas d'erreur :**
  - Donnée supprimée puis modifiée plus tard ailleurs → elle réapparaît ; ses effets dérivés (bloc d'agenda) sont rétablis (RG-10.1).

**RG-2.4 : Pas de perte silencieuse à la fusion** `@Invariant`
- **Réf AC :** [US-2/AC-2.6], RG-G7
- **Pré-conditions :** une fusion écarte une valeur.
- **Post-conditions :** la valeur écartée est récupérable ; si elle provient d'un conflit de synchronisation, l'utilisateur voit le résultat retenu et l'existence de l'autre version.
- **Expression formelle :** `∀ fusion, ∀ valeur écartée v → v ∈ versions_écartées(champ)` ; `conflit(v, v') → signalé(champ, retenue, écartée)`. Définition de « conflit » : voir [CONFLIT-5].
- **Cas d'erreur :**
  - Fusion produisant un élément invalide (règle inter-champs violée) → voir [CONFLIT-1].

**RG-2.5 : Délai de propagation** `@Property`
- **Réf AC :** [US-2/AC-2.1], [US-2/AC-2.2]
- **Pré-conditions :** deux appareils et un relais.
- **Post-conditions :** l'écriture est visible sur l'autre appareil dans le délai.
- **État externe requis :** connectivité de chaque appareil et du relais, temps écoulé.
- **Simulateur nécessaire :** simulateur à deux appareils + relais, connectivité commandable, horloge simulée.
- **Expression formelle :** `connectés(A,B,relais) à t → écriture(A,t) visible sur B avant t+60 s` ; `écriture(B) hors ligne, B reconnecté à t_r → visible sur A avant t_r+60 s`.
- **Cas d'erreur :**
  - Relais inaccessible → RG-2.6.

**RG-2.6 : Relais facultatif et reprise** `@Property`
- **Réf AC :** [US-2/AC-2.4], edge « relais inaccessible plusieurs jours »
- **Pré-conditions :** relais arrêté ou injoignable, durée quelconque.
- **Post-conditions :** chaque appareil reste entièrement utilisable ; la synchronisation reprend seule au retour du relais ; chaque appareil affiche la date de sa dernière synchronisation réussie.
- **État externe requis :** disponibilité du relais.
- **Simulateur nécessaire :** relais commandable (arrêt, reprise) + horloge simulée.
- **Expression formelle :** `relais_down → ∀ action a ne dépendant pas du relais, a réussit` ; `relais_up après down → convergence (RG-2.2) sans action utilisateur` ; `∀ appareil, dernière_synchro_réussie affichée`.
- **Cas d'erreur :** aucun blocage ; seule l'indication de fraîcheur change.

**RG-2.7 : Relais hébergé par l'utilisateur** `@Invariant`
- **Réf AC :** [US-2/AC-2.3]
- **Pré-conditions :** aucune.
- **Post-conditions :** l'outil ne synchronise qu'avec un relais dont l'utilisateur a fourni l'adresse.
- **Expression formelle :** `relais_configuré = ∅ → aucune synchronisation, outil pleinement utilisable sur l'appareil` ; aucune adresse de relais par défaut opérée par un tiers.
- **Cas d'erreur :**
  - Adresse de relais invalide ou injoignable → message explicite, RG-2.6.

**RG-2.8 : Données illisibles sur le relais** `@Invariant` `[CLASSIFICATION À VALIDER]`
- **Réf AC :** [US-2] edge « tiers non autorisé », Hypothèse « données illisibles y compris pour l'hébergeur »
- **Pré-conditions :** donnée transmise au relais.
- **Post-conditions :** le contenu n'est lisible qu'avec un secret détenu par l'utilisateur seul.
- **Expression formelle :** `∀ envoi s vers relais, contenu(s) indéchiffrable sans secret_utilisateur`.
- **Cas d'erreur :**
  - Appareil sans le bon secret → données reçues non lisibles, message explicite, aucune donnée locale altérée.
  - Altération des données par un tiers sur le relais → non couvert par le cahier, voir [MANQUE-6].
- *Classification à valider : propriété de la transformation appliquée avant envoi (sans état), mais sa preuve demande un relais observé.*

**Contrainte C-2.9 : Téléphone sans boutique** — non classée (contrainte de distribution)
- **Réf AC :** [US-2/AC-2.5]
- **Expression :** l'outil s'installe et s'utilise sur téléphone par le navigateur, sans passage par une boutique. Vérifiable par test d'acceptation manuel, pas par une règle. Dépend du spike stockage navigateur (voir Dépendances).

#### Matrice de cas — US-2

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Modification sur l'ordinateur, tous connectés | Nominal | écriture A | A, B, relais up | visible sur B < 60 s | RG-2.5 |
| 2 | Modification hors ligne sur le téléphone | Nominal | écriture B hors ligne | B reconnecté | visible sur A < 60 s après reconnexion | RG-2.5 |
| 3 | Même champ modifié des deux côtés hors ligne | Edge | A: v1 à t1, B: v2 à t2>t1 | les deux reconnectés | v2 retenue, v1 récupérable, conflit signalé | RG-2.1, RG-2.4 |
| 4 | Champs différents modifiés des deux côtés | Nominal | A: titre, B: échéance | reconnectés | les deux modifications conservées | RG-2.1 |
| 5 | Supprimé sur A (t1), modifié sur B (t2>t1) | Edge | suppression + écriture | reconnectés | donnée présente, suppression récupérable | RG-2.3, RG-2.4 |
| 6 | Modifié sur A (t1), supprimé sur B (t2>t1) | Edge | écriture + suppression | reconnectés | donnée supprimée, version modifiée récupérable | RG-2.3, RG-2.4 |
| 7 | Estampilles égales | Edge | t1 = t2 | appareils distincts | même gagnant sur tous les appareils | RG-2.1, RG-2.2 |
| 8 | Ordre de réception différent | Edge | mêmes écritures, ordres différents | A, B | états identiques | RG-2.2 |
| 9 | Fusion produisant un engagement sans échéance | Edge | A: type→engagement+échéance, B: efface l'échéance plus tard | reconnectés | voir CONFLIT-1 | RG-2.4 |
| 10 | Relais arrêté 3 jours | Edge | usage normal | relais down | tout fonctionne, date de dernière synchro affichée, reprise seule | RG-2.6 |
| 11 | Aucun relais configuré | Edge | — | relais = ∅ | usage mono-appareil complet | RG-2.7 |
| 12 | Lecture par l'hébergeur du relais | Erreur | accès au stockage du relais | — | contenu illisible | RG-2.8 |

### SPEC-US-3 : Piloter l'outil en ligne de commande
**Réf :** US-3, RG-G3

#### Règles métier formalisées

**RG-3.1 : Parité interface graphique → ligne de commande** `@Invariant`
- **Réf AC :** [US-3/AC-3.1], RG-G3
- **Pré-conditions :** aucune.
- **Post-conditions :** toute action de l'interface graphique a son équivalent en ligne de commande, aux effets identiques.
- **Expression formelle :** `catalogue(GUI) \ actions_pilote ⊆ catalogue(CLI) ∧ ∀ a, effet_CLI(a, x) = effet_GUI(a, x)`. Exception `actions_pilote` (RG-25.12) : **amendement du socle** du 2026-12-05 [ARB-DA 3], qui touche le contrat de parité gelé en ST-04 [CONFLIT-27].
- **Cas d'erreur :** action GUI sans équivalent CLI → violation bloquante.

**RG-3.2 : Points d'entrée des modules** `@Invariant`
- **Réf AC :** [US-3/AC-3.2]
- **Expression formelle :** `arbitre plan` → module planning ; `arbitre diff` → module decision diff.
- **Cas d'erreur :** module non activé → RG-3.7.

**RG-3.3 : Commande mal formée** `@Invariant`
- **Réf AC :** [US-3/AC-3.3], [US-3/AC-3.5]
- **Pré-conditions :** commande invalide (argument manquant, inconnu, valeur mal typée).
- **Post-conditions :** affichage de l'usage attendu, aucune donnée modifiée, code de retour d'échec.
- **Expression formelle :** `mal_formée(c) → état_après = état_avant ∧ sortie ∋ usage ∧ code(c) ≠ code_succès`.
- **Cas d'erreur :** c'est le cas d'erreur.

**RG-3.4 : Double sortie** `@Invariant`
- **Réf AC :** [US-3/AC-3.4]
- **Expression formelle :** `∀ commande c, ∃ sortie_humaine(c) ∧ sortie_structurée(c)` ; les deux portent la même information (même état, mêmes signalements : débordement, retard, non planifié, non à jour).
- **Cas d'erreur :** erreur → la sortie structurée porte aussi l'erreur, dans un format stable.

**RG-3.5 : Code de retour** `@Invariant`
- **Réf AC :** [US-3/AC-3.5]
- **Expression formelle :** `∀ c, échec(c) → code(c) ≠ code_succès`. Distinction violation / erreur d'outil pour decision diff : voir [AMB-16].

**RG-3.6 : Écritures concurrentes sur un même appareil** `@Property`
- **Réf AC :** [US-3] edge « commande pendant que l'interface modifie la même donnée »
- **Pré-conditions :** deux surfaces écrivent la même donnée au même moment.
- **Post-conditions :** aucune des deux écritures n'est perdue silencieusement.
- **État externe requis :** ordonnancement des deux écrivains.
- **Simulateur nécessaire :** deux écrivains locaux concurrents à entrelacement commandable.
- **Expression formelle :** même mécanisme que la fusion (RG-2.1, RG-2.4) : la valeur écartée reste récupérable.
- **Cas d'erreur :** aucune perte silencieuse.

**RG-3.7 : Module non activé appelé** `@Invariant`
- **Réf AC :** [US-3] edge « module non activé », [US-5/AC-5.4]
- **Expression formelle :** `¬activé(m) ∧ appel(m) → message « module non activé » ∧ code ≠ succès ∧ aucune modification`. Voir [CONFLIT-6].

#### Matrice de cas — US-3

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Vue du matin | Nominal | `arbitre plan` | planning activé | journée, charge, questions en attente | RG-3.2 |
| 2 | Sortie machine | Nominal | commande + option structurée | — | sortie structurée équivalente | RG-3.4 |
| 3 | Argument inconnu | Erreur | `arbitre plan --xyz` | — | usage, rien modifié, code ≠ 0 | RG-3.3 |
| 4 | Date invalide | Erreur | échéance « 31/02 » | — | refus, rien modifié, code ≠ 0 | RG-3.3 |
| 5 | Module désactivé appelé | Erreur | `arbitre diff` | decision diff désactivé | « module non activé », code ≠ 0 | RG-3.7 |
| 6 | CLI et GUI modifient le même champ | Edge | deux écritures | concurrence locale | une retenue, l'autre récupérable | RG-3.6 |
| 7 | Action GUI sans équivalent CLI | Erreur | catalogue | — | violation détectée | RG-3.1 |

### SPEC-US-4 : Laisser un assistant d'IA agir pour moi, quel que soit son fournisseur
**Réf :** US-4, RG-G3, RG-G5

#### Règles métier formalisées

**RG-4.1 : Parité ligne de commande → assistant** `@Invariant`
- **Réf AC :** [US-4/AC-4.1]
- **Expression formelle :** `catalogue(CLI) ⊆ catalogue(MCP) ∧ ∀ a, effet_MCP(a, x) = effet_CLI(a, x)` ; `actions_pilote ∩ catalogue(CLI) = ∅` (RG-25.12, [CONFLIT-27]).
- **Cas d'erreur :** action CLI absente du catalogue MCP → violation bloquante.

**RG-4.2 : Fournisseurs sélectionnables** `@Invariant`
- **Réf AC :** [US-4/AC-4.2]
- **Expression formelle :** `{Claude, GPT, Mistral, modèle local} ⊆ fournisseurs_sélectionnables`.

**RG-4.3 : Changement de fournisseur sans perte** `@Property`
- **Réf AC :** [US-4/AC-4.3]
- **Pré-conditions :** fournisseur P1 configuré.
- **Post-conditions :** après passage à P2 par un seul réglage, données et catalogue de fonctions identiques.
- **État externe requis :** fournisseurs disponibles.
- **Simulateur nécessaire :** bouchons de fournisseurs (réponses commandables).
- **Expression formelle :** `données(après) = données(avant) ∧ catalogue(après) = catalogue(avant)`.
- **Cas d'erreur :** P2 indisponible → RG-4.5.

**RG-4.4 : Fonctions sans IA disponibles sans fournisseur** `@Invariant`
- **Réf AC :** [US-4/AC-4.4], [US-7/AC-7.5], RG-G5
- **Expression formelle :** `∀ f, ¬requiert_IA(f) → disponible(f) quand fournisseur = ∅`. Liste fermée des fonctions qui requièrent l'IA dans ce cadre : proposition d'invariants (US-18). Fonctions où l'IA est optionnelle et dont l'absence ne fait rien échouer : décisions proposées par IA (US-16), amélioration des durées proposées (US-7).
- **Cas d'erreur :** fonction requérant l'IA appelée sans fournisseur → message « fournisseur non configuré », rien d'autre affecté.

**RG-4.5 : Défaillance du fournisseur** `@Property`
- **Réf AC :** [US-4] edges « fournisseur indisponible », « clé invalide », « modèle local lent ou absent »
- **Pré-conditions :** fournisseur injoignable, clé invalide, ou réponse au-delà d'un délai [À DÉFINIR].
- **Post-conditions :** la fonction dépendante échoue avec une erreur explicite ; les autres fonctions marchent ; aucune donnée modifiée par la fonction en échec.
- **État externe requis :** état du fournisseur.
- **Simulateur nécessaire :** fournisseur simulé (injoignable, clé refusée, réponse lente, absent).
- **Expression formelle :** `défaillant(P) → ∀ f requérant P : erreur_explicite(f) ∧ état inchangé ; ∀ g ne requérant pas P : comportement nominal`.
- **Cas d'erreur :** c'est le cas d'erreur.

**RG-4.6 : Journal des suppressions et déplacements par l'assistant** `@Invariant`
- **Réf AC :** [US-4/AC-4.5]
- **Expression formelle :** `∀ action a via surface MCP, a ∈ {suppression, déplacement} → historique ∋ (date, auteur = « assistant », action, donnée)`. « Déplacement » et identification de l'auteur : voir [AMB-11].
- **Cas d'erreur :** l'action n'est pas appliquée si son entrée d'historique ne peut pas l'être (les deux ou aucune) [DÉRIVÉE].

**RG-4.7 : Action invalide de l'assistant** `@Invariant`
- **Réf AC :** [US-4] edge « action invalide »
- **Expression formelle :** même validation que sur toute surface (RG-G3) : `invalide(a) → refus explicite ∧ état inchangé`.
- **Cas d'erreur :** date inexistante, élément introuvable, type inconnu → refus explicite.

#### Matrice de cas — US-4

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Ajout via assistant | Nominal | « ajoute la relecture du contrat pour jeudi » | planning activé | élément créé, durée proposée | RG-4.1, RG-7.2 |
| 2 | Suppression via assistant | Nominal | suppression d'un élément | — | supprimé + historique (date, « assistant ») | RG-4.6 |
| 3 | Élément introuvable | Erreur | id inconnu | — | refus, rien modifié | RG-4.7 |
| 4 | Changement Claude → modèle local | Nominal | réglage | données existantes | données et fonctions identiques | RG-4.3 |
| 5 | Aucun fournisseur | Edge | usage planning | fournisseur = ∅ | planning complet, durées proposées | RG-4.4 |
| 6 | Clé invalide | Erreur | proposition d'invariants | clé refusée | erreur explicite, reste du module OK | RG-4.5 |
| 7 | Modèle local trop lent | Erreur | fonction IA | délai dépassé | erreur explicite, rien modifié | RG-4.5 |

### SPEC-US-5 : N'activer que les modules utiles
**Réf :** US-5, RG-G2

#### Règles métier formalisées

**RG-5.1 : Activation indépendante** `@Invariant`
- **Réf AC :** [US-5/AC-5.1], RG-G2
- **Expression formelle :** `∀ M ⊆ {planning, decision diff, agents}, activés = M → ∀ m ∈ M, m pleinement fonctionnel`. Aucun module ne requiert un autre module.

**RG-5.2 : Désactiver conserve les données** `@Invariant`
- **Réf AC :** [US-5/AC-5.2]
- **Expression formelle :** `données(m) après (désactiver ; activer) = données(m) avant`, modulo les écritures reçues entre-temps par synchronisation (voir [AMB-12]).

**RG-5.3 : Cloisonnement** `@Invariant`
- **Réf AC :** [US-5/AC-5.3], RG-G2
- **Expression formelle :** `∀ module m, ∀ vue ou action de m : elle ne lit ni n'écrit que des données de m ou du socle`.

**RG-5.4 : Invisibilité d'un module désactivé** `@Invariant`
- **Réf AC :** [US-5/AC-5.4]
- **Expression formelle :** `¬activé(m) → m ∉ interface ∧ m ∉ aide/catalogue CLI ∧ m ∉ catalogue MCP`. Articulation avec RG-3.7 : [CONFLIT-6].

**RG-5.5 : Données importées d'un module désactivé** `@Invariant`
- **Réf AC :** [US-5] edge
- **Expression formelle :** `import(données(m)) ∧ ¬activé(m) → conservées ∧ invisibles ; activer(m) → visibles`.

#### Matrice de cas — US-5

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Decision diff seul | Nominal | activer decision diff | planning jamais activé | aucune trace du planning | RG-5.1, RG-5.4 |
| 2 | Désactiver puis réactiver | Nominal | désactiver/activer planning | pile non vide | pile intacte | RG-5.2 |
| 3 | Catalogue MCP | Nominal | lister les outils | planning désactivé | aucun outil planning | RG-5.4 |
| 4 | Import pendant désactivation | Edge | export avec pile | planning désactivé | pile conservée, visible à l'activation | RG-5.5 |
| 5 | Vue planning | Erreur | lecture d'une donnée decision diff depuis planning | les deux activés | impossible | RG-5.3 |

### SPEC-US-6 : Tenir ma pile d'éléments à faire
**Réf :** US-6

#### Règles métier formalisées

**RG-6.1 : Validité d'un élément** `@Invariant`
- **Réf AC :** [US-6/AC-6.1], [US-6/AC-6.2]
- **Pré-conditions :** création ou modification.
- **Post-conditions :** l'élément stocké est valide.
- **Expression formelle :** `valide(e) ⇔ intitulé(e) non vide ∧ type(e) ∈ {geste, décision en attente, engagement daté} ∧ (type(e) = engagement daté → échéance(e) définie)`.
- **Cas d'erreur :**
  - Intitulé vide → refus explicite.
  - Type inconnu → refus explicite.
  - Engagement daté sans échéance → refus explicite.
  - Changement de type vers engagement daté sans échéance → refus explicite.
  - Échéance retirée d'un engagement daté → refus explicite.

**RG-6.2 : Cycle de vie** `@Invariant`
- **Réf AC :** [US-6/AC-6.3], [US-6/AC-6.4]
- **Expression formelle :** transitions `actif → fait`, `actif → supprimé` ; `fait(e) → e ∉ pile ∧ e ∈ historique consultable`. Retour de `fait` à `actif` et récupération d'un élément supprimé par l'utilisateur : [AMB-10] ; retour par la source qui détient l'état : [CONFLIT-21]. Le statut `inconnu` n'est pas une transition : il est dérivé de `actif` (RG-19.10).
- **Cas d'erreur :** opération sur un élément introuvable → refus explicite.

**RG-6.3 : Retard** `@Invariant`
- **Réf AC :** [US-6] edge « échéance passée », [US-12] edge « bloc déplacé après l'échéance »
- **Expression formelle :** `en_retard(e, aujourd'hui) ⇔ statut(e) = actif ∧ échéance(e) définie ∧ (échéance(e) < aujourd'hui ∨ (jour_planifié(e) défini ∧ jour_planifié(e) > échéance(e)))`. Une échéance passée est acceptée à la création.

**RG-6.4 : Même résultat sur toutes les surfaces** `@Invariant`
- **Réf AC :** [US-6/AC-6.5], RG-G3
- **Expression formelle :** `∀ surfaces s1, s2, ∀ entrée x : créer_s1(x) ≡ créer_s2(x)` (même élément, même durée proposée, mêmes signalements).

**RG-6.5 : Fin d'un élément et agenda** `@Property`
- **Réf AC :** [US-6] edge « élément supprimé avec bloc », [US-10/AC-10.5]
- **Pré-conditions :** élément planifié qui a un bloc ou une part du bloc quotidien.
- **Post-conditions :** voir RG-10.4.
- **État externe requis :** agenda en écriture.
- **Simulateur nécessaire :** simulateur d'agenda (voir US-10).
- **Expression formelle :** `statut(e) ∈ {fait, supprimé} → bloc(e) retiré (ou bloc quotidien réduit)` au plus tard à la prochaine écriture possible dans l'agenda.

#### Matrice de cas — US-6

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Engagement daté | Nominal | « envoyer le devis à X », engagement, vendredi | — | créé dans la pile | RG-6.1 |
| 2 | Geste sans échéance | Nominal | geste | — | créé | RG-6.1 |
| 3 | Engagement sans échéance | Erreur | engagement, échéance vide | — | refus explicite | RG-6.1 |
| 4 | Intitulé vide | Erreur | « » | — | refus | RG-6.1 |
| 5 | Échéance hier | Edge | engagement, échéance = hier | — | créé, en retard | RG-6.3 |
| 6 | Échéance aujourd'hui | Edge | échéance = aujourd'hui | — | pas en retard | RG-6.3 |
| 7 | Marquer fait | Nominal | fait | élément actif | hors pile, dans l'historique | RG-6.2 |
| 8 | Supprimer un élément bloqué | Edge | suppression | bloc dans l'agenda | bloc retiré | RG-6.5 |
| 9 | Création depuis le téléphone vs CLI | Nominal | même entrée | — | même élément | RG-6.4 |

### SPEC-US-7 : Obtenir une durée pour chaque élément, et la corriger
**Réf :** US-7, RG-G5

#### Règles métier formalisées

**RG-7.1 : Durée valide** `@Invariant`
- **Réf AC :** [US-7] edge « durée nulle ou négative »
- **Expression formelle :** `durée(e) > 0` (minutes).
- **Cas d'erreur :**
  - Durée ≤ 0 → refus explicite.
  - Durée supérieure à la capacité d'une journée → [RENVOI-1], aucune option ici.

**RG-7.2 : Durée proposée à la création** `@Invariant`
- **Réf AC :** [US-7/AC-7.1], [US-7/AC-7.4], [US-7/AC-7.5]
- **Expression formelle :** `∀ e nouveau sans durée saisie : durée(e) définie ∧ origine(e) = proposée`, calculée sans IA. `origine` est exposée sur toutes les surfaces.

**RG-7.3 : Correction** `@Invariant`
- **Réf AC :** [US-7/AC-7.2], [US-7/AC-7.4]
- **Expression formelle :** `corriger(e, d) → durée(e) = d ∧ origine(e) = fixée` ; `origine(e) = fixée → aucune proposition ultérieure ne change durée(e)`. Une durée réduite via la réponse à une question (AC-13.6) est une correction.

**RG-7.4 : Durée par défaut par type** `@Invariant`
- **Réf AC :** [US-7] edge « aucun historique »
- **Expression formelle :** `corrections_semblables(e) = ∅ → durée_proposée(e) = défaut(type(e))`. Valeurs : [MANQUE-5].

**RG-7.5 : Prise en compte des corrections** `@Property`
- **Réf AC :** [US-7/AC-7.3]
- **Pré-conditions :** historique de corrections H.
- **Post-conditions :** la proposition pour un nouvel élément se rapproche des corrections faites sur les éléments semblables.
- **État externe requis :** historique des corrections.
- **Simulateur nécessaire :** générateur d'historiques de corrections.
- **Expression formelle :** `∀ e' nouveau, ∀ correction c = (e, d) avec semblable(e, e') : proposition(e', H ∪ {c}) ∈ [min(proposition(e', H), d), max(proposition(e', H), d)]` ; sans IA, `proposition(e', H)` est déterministe.
- **Cas d'erreur :** aucun ; sans élément semblable, RG-7.4.
- *Stabilité des propositions déjà attribuées : [AMB-9].*

**RG-7.6 : Éléments semblables** `@Invariant` `[CLASSIFICATION À VALIDER]`
- **Réf AC :** [US-7/AC-7.3], Hypothèse « même type et intitulé proche, règle laissée à la spécification »
- **Expression formelle :** `semblable(e1, e2) ⇒ type(e1) = type(e2) ∧ proximité(intitulé(e1), intitulé(e2)) ≥ seuil`. Propriétés exigées de `proximité` : déterministe, sans IA, symétrique, insensible à la casse et aux accents. Mesure et seuil : [À DÉFINIR] au cycle de US-7.

#### Matrice de cas — US-7

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Premier élément | Edge | geste | aucun historique | durée = défaut(geste), origine proposée | RG-7.4 |
| 2 | Correction | Nominal | « relire le contrat » 1 h → 2 h | — | durée 2 h, origine fixée | RG-7.3 |
| 3 | Élément semblable après correction | Nominal | « relire le contrat de Y » | correction 1 h → 2 h | proposition entre l'ancienne proposition et 2 h | RG-7.5 |
| 4 | Intitulé proche, type différent | Edge | décision « relire le contrat » | correction sur un geste | correction non prise en compte | RG-7.6 |
| 5 | Durée 0 | Erreur | 0 min | — | refus | RG-7.1 |
| 6 | Durée négative | Erreur | −30 min | — | refus | RG-7.1 |
| 7 | Durée 10 h | Edge | 600 min | — | [RENVOI-1] | RG-7.1 |
| 8 | Sans fournisseur d'IA | Edge | nouvel élément | fournisseur = ∅ | durée proposée disponible | RG-7.2 |
| 9 | Durée fixée puis nouvelles corrections ailleurs | Edge | — | origine fixée | durée inchangée | RG-7.3 |

### SPEC-US-8 : Voir ma charge par jour face à ma capacité
**Réf :** US-8 ; arbitrage « Agendas »

#### Règles métier formalisées

**RG-8.1 : Réunions comptées** `@Invariant`
- **Réf AC :** [US-8/AC-8.1], [US-8/AC-8.6], Hypothèses « réunion déclinée », arbitrage « plusieurs agendas en lecture »
- **Expression formelle :** `comptée(o) ⇔ o ∈ ⋃ agendas_en_lecture ∧ ¬déclinée(o) ∧ ¬événement_de_l_outil(o) ∧ ¬journée_entière(o)`. Le socle ne reçoit que des occurrences datées [ARB]. Statuts « peut-être », « sans réponse », « disponible » : [AMB-2]. Réunions hors des heures de travail : [RENVOI-8].

**RG-8.2 : Capacité** `@Invariant`
- **Réf AC :** [US-8/AC-8.1], [US-8/AC-8.2], edges « chevauchement », « journée entière », Hypothèses « lundi–vendredi », « 7 h 30 non réglable »
- **Expression formelle :**
  ```
  capacité(d) = 0                                   si d ∉ jours_travaillés
              = 0                                   si ∃ o journée entière ou absence le jour d
              = max(0, 450 − |⋃ { [début(o), fin(o)] ∩ d : comptée(o) }|)   sinon
  ```
  `|⋃ …|` est la durée de l'union des intervalles : un temps chevauché, y compris entre agendas différents, n'est compté qu'une fois. `∩ d` découpe une réunion qui déborde sur un autre jour. Fenêtre horaire de `d` : [RENVOI-8] ; fuseau : [AMB-8]. Journée entière ≠ absence : [AMB-1].
- **Cas d'erreur :** aucun (fonction totale).

**RG-8.3 : Charge** `@Invariant`
- **Réf AC :** [US-8/AC-8.3]
- **Expression formelle :** `charge(d) = Σ { durée(e) : statut(e) = actif ∧ jour_planifié(e) = d }`. Les petits gestes comptent pour leur durée propre, pas pour la taille du bloc quotidien : [AMB-3]. Éléments faits dans la journée : [AMB-4].

**RG-8.4 : Débordement** `@Invariant`
- **Réf AC :** [US-8/AC-8.4]
- **Expression formelle :** `déborde(d) ⇔ charge(d) > capacité(d)` ; `excès(d) = charge(d) − capacité(d)`. Le signalement et l'excès figurent sur toutes les surfaces, y compris en sortie structurée (RG-3.4).

**RG-8.5 : Fraîcheur de la capacité** `@Property`
- **Réf AC :** [US-8/AC-8.5], edge « agenda injoignable »
- **Pré-conditions :** changement dans un agenda en lecture, ou agenda injoignable.
- **Post-conditions :** la capacité reflète le changement au plus tard au recalcul suivant ; si l'agenda est injoignable, la dernière capacité connue est affichée, marquée « non à jour » avec la date de la dernière lecture réussie.
- **État externe requis :** contenu et disponibilité de chaque agenda en lecture.
- **Simulateur nécessaire :** simulateur d'agendas (occurrences ajoutées, déplacées, annulées, déclinées ; indisponibilité ; plusieurs agendas).
- **Expression formelle :** `changement(agenda) à t ∧ recalcul à t' > t → capacité affichée après t' = capacité(nouvel agenda)` ; `injoignable(agenda) → capacité affichée = dernière connue ∧ marque(non à jour, date)`.
- **Cas d'erreur :** un seul agenda en lecture injoignable sur plusieurs → [À DÉFINIR] au cycle de US-8 (capacité partielle ou toute marquée non à jour).

#### Matrice de cas — US-8

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Mardi 3 h de réunions, 5 h d'éléments | Nominal | — | — | capacité 270, débordement 30 min | RG-8.2, RG-8.4 |
| 2 | Réunions > 7 h 30 | Edge | 8 h de réunions | — | capacité 0 | RG-8.2 |
| 3 | Chevauchement | Edge | 10h–12h et 11h–13h | — | 3 h comptées | RG-8.2 |
| 4 | Chevauchement entre deux agendas | Edge | même créneau pro et perso | 2 agendas en lecture | compté une fois | RG-8.2 |
| 5 | Réunion déclinée | Edge | occurrence déclinée | — | non comptée | RG-8.1 |
| 6 | Bloc de l'outil | Edge | bloc 2 h | — | non compté | RG-8.1 |
| 7 | Congé | Edge | absence toute la journée | — | capacité 0 | RG-8.2 |
| 8 | Samedi | Edge | — | — | capacité 0 | RG-8.2 |
| 9 | Réunion à cheval sur minuit | Edge | 23h–01h | — | découpée par jour | RG-8.2 |
| 10 | Réunion à 20 h | Edge | — | — | [RENVOI-8] | RG-8.1 |
| 11 | Réunion ajoutée la veille | Nominal | nouvelle occurrence | recalcul | capacité mise à jour | RG-8.5 |
| 12 | Agenda injoignable | Erreur | recalcul | agenda down | dernière capacité + « non à jour » + date | RG-8.5 |
| 13 | Charge = capacité | Edge | 270 / 270 | — | pas de débordement | RG-8.4 |

### SPEC-US-9 : Consulter et reprioriser la pile entière
**Réf :** US-9

#### Règles métier formalisées

**RG-9.1 : Ordre total unique** `@Invariant`
- **Réf AC :** [US-9/AC-9.1]
- **Expression formelle :** `pile = { e : statut_stocké(e) = actif }` (éléments `inconnu` compris, marqués, RG-19.10), planifiés ou non, munie d'un ordre total strict par rang. Après fusion de synchronisation, l'ordre reste total : [CONFLIT-2].

**RG-9.2 : Réordonnancement** `@Invariant`
- **Réf AC :** [US-9/AC-9.2]
- **Expression formelle :** `déplacer(e, p) → position(e) = p ∧ ordre relatif des autres éléments inchangé ∧ persistant`.
- **Cas d'erreur :** position hors bornes → refus explicite ; élément inactif ou introuvable → refus.

**RG-9.3 : Informations par élément** `@Invariant`
- **Réf AC :** [US-9/AC-9.3], [US-9/AC-9.4]
- **Expression formelle :** chaque élément listé expose type, durée et origine, échéance si définie, jour planifié si défini, et une marque `non planifié` distincte quand il n'en a pas (y compris en sortie structurée).

**RG-9.4 : La pile fait foi pour l'ordre** `@Property`
- **Réf AC :** [US-9/AC-9.5], CADRAGE §planning 5
- **Pré-conditions :** pile ordonnée, agenda quelconque.
- **Post-conditions :** aucun événement d'agenda ne change un rang.
- **État externe requis :** évolution de l'agenda.
- **Simulateur nécessaire :** simulateur d'agenda (déplacements, ajouts, suppressions d'occurrences, y compris de blocs).
- **Expression formelle :** `∀ séquence d'événements d'agenda E, rangs(après E) = rangs(avant E)`. Effet de la repriorisation sur le planning : [CONFLIT-10]. Durées : la pile fait foi, sauf question renvoyée sur le redimensionnement ([RENVOI-3]).

**RG-9.5 : Pile entière et pile vide** `@Invariant`
- **Réf AC :** [US-9] edges
- **Expression formelle :** consultation sans troncature quel que soit le nombre d'éléments ; `pile = ∅ → message « pile vide », pas d'erreur, code de succès`.

**RG-9.6 : Ordre proposé, explicable** `@Invariant` [arbitrage 3 sur la spec formelle], F-8
- **Réf AC :** [US-9/AC-9.6]
- **Expression formelle :** `score(e) = Σᵢ wᵢ·fᵢ(e)`, chaque `fᵢ ∈ [0, 1]` défini sur des valeurs existantes : `f_priorité = (2 − priorité(e)) / 2` avec `priorité ∈ {0, 1, 2}` (0 = la plus haute, défaut 1, champ du planning) ; `f_urgence = 1 si urgent(e) (RG-13.3), sinon 0` ; `f_débloque = débloque(e) / max(1, max_x débloque(x))` (RG-19.4) ; `f_tient = 1 si durée(e) ≤ temps disponible du jour (capacité − charge, RG-8.2, RG-8.3), sinon 0`, et `f_tient = 0`, affiché « capacité inconnue », tant que la capacité n'est pas connue (pas d'agenda, N-16) ; `f_court = 1 − min(1, durée(e) / 450)`. Poids `wᵢ ≥ 0` dans les réglages de l'utilisateur, valeurs par défaut [À DÉFINIR] au cycle de US-9. `détail(e) = [(fᵢ, wᵢ, wᵢ·fᵢ)]` exposé sur toutes les surfaces. Ordre proposé = score décroissant, égalités départagées par identifiant.
- **Cas d'erreur :** poids négatif → refus.

**RG-9.7 : Le score ne change le rang qu'à l'insertion et sur « appliquer »** `@Property` [ARB-DA 4]
- **Réf AC :** [US-9/AC-9.6], douleur 2
- **État externe requis :** valeurs qui varient (temps disponible, débloque, urgence).
- **Simulateur nécessaire :** flux d'éléments (arrivées, faits) + agenda (capacité qui varie) + horloge.
- **Expression formelle :** `insérer(e)` place `e` juste au-dessus du premier élément, dans l'ordre de la pile, de score strictement inférieur (sinon en dernier) ; l'ordre relatif des autres est inchangé. **Le geste courant est collant** (N-10) : une insertion se place au plus juste après lui, sauf un élément urgent (RG-13.3), qui passe devant et est annoncé (RG-34.4). `appliquer_proposition()` (action explicite) réordonne la pile entière selon RG-9.6. Hors insertion, `déplacer` (RG-9.2) et `appliquer`, `∀ séquence de variations des entrées du score : rangs inchangés`. La question « un élément mal classé débloque beaucoup » reste une suggestion, sans effet sur le rang.

#### Matrice de cas — US-9

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Remonter un sujet | Nominal | déplacer(e, 1) | pile de 20 | e en tête, autres inchangés | RG-9.2 |
| 2 | Position hors bornes | Erreur | déplacer(e, 999) | pile de 20 | refus | RG-9.2 |
| 3 | Non planifiés visibles | Nominal | consulter | mix planifié/non | marque `non planifié` | RG-9.3 |
| 4 | 500 éléments | Edge | consulter | 500 actifs | tous listés | RG-9.5 |
| 5 | Pile vide | Edge | consulter | ∅ | message, pas d'erreur | RG-9.5 |
| 6 | Bloc déplacé dans l'agenda | Edge | déplacement de bloc | — | rangs inchangés | RG-9.4 |
| 7 | Réordonnancements concurrents hors ligne | Edge | A et B réordonnent | reconnectés | ordre total, voir CONFLIT-2 | RG-9.1 |
| 8 | Détail du score | Nominal | consulter | — | (fᵢ, wᵢ, contribution) par élément | RG-9.6 |
| 9 | Insertion | Nominal | nouvel élément, score 0,7 | rangs 1-3 de scores 0,9 / 0,4 / 0,8 | inséré au rang 2, ordre des autres inchangé | RG-9.7 |
| 10 | Temps disponible qui baisse | Edge | capacité restante 2 h → 20 min | — | aucun rang ne change | RG-9.7 |
| 11 | Appliquer la proposition | Nominal | appliquer | pile déplacée à la main | pile triée par score, égalités par id | RG-9.6, RG-9.7 |

### SPEC-US-10 : Voir mes éléments comme des blocs dans mon agenda
**Réf :** US-10 ; arbitrage « un seul agenda en écriture »

#### Règles métier formalisées

**RG-10.1 : Plan de blocs attendu** `@Invariant`
- **Réf AC :** [US-10/AC-10.1], [US-10/AC-10.2]
- **Expression formelle :** `∀ e actif, jour_planifié(e) = d, durée(e) ≥ 30 → exactement un bloc(e) attendu le jour d, de durée durée(e)`, dans l'agenda en écriture. Heure de placement dans le jour, créneau insuffisant : [RENVOI-2], [RENVOI-8].

**RG-10.2 : Bloc quotidien des petits gestes** `@Invariant`
- **Réf AC :** [US-10/AC-10.3], [US-10/AC-10.5]
- **Expression formelle :** `P(d) = { e actif : jour_planifié(e) = d ∧ durée(e) < 30 }` ; `P(d) ≠ ∅ → exactement un bloc quotidien le jour d, de durée max(30, Σ_{e∈P(d)} durée(e))`. Un élément de 30 min exactement a son propre bloc. `P(d) = ∅` (bloc quotidien vide), heure, taille maximale : [RENVOI-5].

**RG-10.3 : Pas de chevauchement avec une réunion** `@Invariant`
- **Réf AC :** [US-10/AC-10.4]
- **Expression formelle :** `∀ bloc b placé par l'outil, ∀ o comptée : intervalle(b) ∩ intervalle(o) = ∅`. `[DÉRIVÉE]` deux événements de l'outil ne se chevauchent pas entre eux. Bloc placé par l'utilisateur sur une réunion : [CONFLIT-9].

**RG-10.4 : Retrait des blocs** `@Property`
- **Réf AC :** [US-10/AC-10.5], [US-6] edge
- **Pré-conditions :** e passe à `fait` ou `supprimé`.
- **Post-conditions :** bloc(e) retiré ; si e ∈ P(d), le bloc quotidien rétrécit selon RG-10.2.
- **État externe requis :** agenda en écriture.
- **Simulateur nécessaire :** simulateur d'agenda en écriture (création, modification, suppression d'occurrences, injoignabilité, événements créés par d'autres).
- **Expression formelle :** `agenda converge vers le plan de blocs attendu (RG-10.1, RG-10.2)` à la prochaine écriture possible.

**RG-10.5 : Événements tiers intouchables** `@Property` (bloquant)
- **Réf AC :** [US-10/AC-10.6]
- **Pré-conditions :** toute écriture de l'outil dans un agenda.
- **Post-conditions :** seuls des événements de l'outil ont été créés, modifiés ou supprimés.
- **État externe requis :** origine de chaque événement de l'agenda.
- **Simulateur nécessaire :** simulateur d'agenda avec événements d'origines mêlées.
- **Expression formelle :** `∀ opération op ∈ {modifier, supprimer}, cible(op) ∈ événements_de_l_outil` ; aucune écriture dans un agenda en lecture seule. Marqueur d'appartenance : [CONFLIT-11].

**RG-10.6 : Agenda injoignable** `@Property`
- **Réf AC :** [US-10] edge
- **Pré-conditions :** agenda en écriture injoignable au moment de poser, déplacer ou retirer un bloc.
- **Post-conditions :** l'élément reste planifié dans la pile ; l'opération est appliquée dès que l'agenda redevient joignable, sans doublon.
- **État externe requis :** disponibilité de l'agenda.
- **Simulateur nécessaire :** simulateur d'agenda avec indisponibilité et reprise.
- **Expression formelle :** `injoignable → état de la pile inchangé ; joignable → agenda = plan attendu`.

**RG-10.7 : Unicité des blocs** `@Property` [DÉRIVÉE]
- **Réf AC :** [US-10/AC-10.1], [US-10/AC-10.3], RG-G3 (plusieurs appareils)
- **Pré-conditions :** plusieurs appareils ou plusieurs passages peuvent poser des blocs.
- **Post-conditions :** au plus un bloc par élément, au plus un bloc quotidien par jour.
- **État externe requis :** agenda en écriture, appareils actifs.
- **Simulateur nécessaire :** deux appareils posant des blocs concurrents + agenda simulé.
- **Expression formelle :** `∀ e, |blocs(e)| ≤ 1 ; ∀ d, |blocs_quotidiens(d)| ≤ 1`. Voir [AMB-22].

#### Matrice de cas — US-10

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | « Préparer la démo » 2 h mercredi | Nominal | — | créneau libre entre deux réunions | bloc de 2 h, hors réunions | RG-10.1, RG-10.3 |
| 2 | Trois gestes de 10 min | Nominal | — | même jour | un bloc quotidien de 30 min | RG-10.2 |
| 3 | Un geste de 10 min | Edge | — | — | bloc quotidien de 30 min | RG-10.2 |
| 4 | Gestes totalisant 75 min | Edge | — | — | bloc quotidien de 75 min ; seuil [RENVOI-5] | RG-10.2 |
| 5 | Élément de 30 min | Edge | — | — | bloc propre de 30 min | RG-10.1 |
| 6 | Élément fait | Nominal | fait | bloc posé | bloc retiré | RG-10.4 |
| 7 | Un geste de 10 min fait sur 4 | Nominal | fait | bloc quotidien 40 min | bloc quotidien 30 min | RG-10.2, RG-10.4 |
| 8 | Dernier petit geste fait | Edge | fait | bloc quotidien 30 min | [RENVOI-5] | RG-10.2 |
| 9 | Pas de créneau assez long | Edge | 3 h | créneaux de 1 h | [RENVOI-2] | RG-10.1 |
| 10 | Agenda injoignable | Erreur | planification | agenda down | élément planifié, bloc posé à la reprise, sans doublon | RG-10.6 |
| 11 | Événement d'un collègue au même créneau | Erreur | — | événement tiers | jamais modifié | RG-10.5 |
| 12 | Deux appareils posent le bloc | Edge | — | A et B actifs | un seul bloc | RG-10.7 |

### SPEC-US-11 : Montrer à mes collègues que je suis occupé, sans rien révéler
**Réf :** US-11

#### Règles métier formalisées

**RG-11.1 : Titre et statut** `@Invariant`
- **Réf AC :** [US-11/AC-11.1]
- **Expression formelle :** `∀ bloc(e) : statut = occupé ∧ titre = « Focus — » + sujet_affiché(e)` ; `sujet_public(e) défini → sujet_affiché(e) = sujet_public(e)`.

**RG-11.2 : Minimalité du contenu visible** `@Invariant`
- **Réf AC :** [US-11/AC-11.2], RG-1.2
- **Expression formelle :** contenu d'un événement de l'outil visible des collègues = `{titre, début, fin, statut occupé}` ; aucune description, échéance, type, intitulé. Marqueur d'appartenance : [CONFLIT-11].

**RG-11.3 : Sujet public indépendant** `@Invariant`
- **Réf AC :** [US-11/AC-11.3]
- **Expression formelle :** `sujet_public(e)` est un champ distinct de `intitulé(e)`, modifiable seul ; le modifier change le titre du bloc et rien d'autre.

**RG-11.4 : Titre générique du bloc quotidien** `@Invariant`
- **Réf AC :** [US-11/AC-11.4]
- **Expression formelle :** `titre(bloc_quotidien)` est une constante qui ne contient aucun intitulé ni sujet public d'un petit geste.

**RG-11.5 : Pas d'intitulé brut par défaut** `@Invariant`
- **Réf AC :** [US-11] edge
- **Expression formelle :** `sujet_public(e) non défini → sujet_affiché(e) ≠ intitulé(e)`. Valeur par défaut : [RENVOI-4], aucune option ici.

#### Matrice de cas — US-11

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Sujet public défini | Nominal | « négocier l'augmentation de Z », sujet « RH » | — | « Focus — RH », occupé | RG-11.1 |
| 2 | Échéance et type | Erreur | engagement daté avec échéance | — | absents de l'événement | RG-11.2 |
| 3 | Sujet public modifié | Nominal | « RH » → « Admin » | bloc posé | titre mis à jour, rien d'autre | RG-11.3 |
| 4 | Bloc quotidien | Nominal | gestes « appeler Z », « payer X » | — | titre générique sans ces mots | RG-11.4 |
| 5 | Pas de sujet public | Edge | intitulé sensible | — | titre ≠ « Focus — » + intitulé ; défaut [RENVOI-4] | RG-11.5 |

### SPEC-US-12 : Déplacer un bloc dans mon agenda et que la pile suive
**Réf :** US-12, CADRAGE §planning 5

#### Règles métier formalisées

**RG-12.1 : L'agenda fait foi pour le « quand »** `@Property`
- **Réf AC :** [US-12/AC-12.1], [US-12/AC-12.2]
- **Pré-conditions :** le bloc de e se trouve, à la relecture, au jour d' ≠ jour_planifié(e).
- **Post-conditions :** jour_planifié(e) = d' au plus tard au recalcul suivant.
- **État externe requis :** position des blocs dans l'agenda en écriture.
- **Simulateur nécessaire :** simulateur d'agenda avec déplacements manuels.
- **Expression formelle :** `jour(bloc(e)) = d' ≠ jour_planifié(e) ∧ recalcul → jour_planifié(e) := d'`. Déplacement à une autre heure du même jour : aucun effet sur la pile. Bloc supprimé, redimensionné, bloc quotidien déplacé : [RENVOI-3], [RENVOI-5].

**RG-12.2 : Effet limité au jour planifié** `@Invariant`
- **Réf AC :** [US-12/AC-12.3], [US-12/AC-12.4]
- **Expression formelle :** la prise en compte d'un déplacement ne change que `jour_planifié(e)` : `rang(e)`, `durée(e)` et tout champ de tout autre élément sont inchangés.

**RG-12.3 : Débordement causé par un déplacement** `@Property`
- **Réf AC :** [US-12/AC-12.4]
- **Pré-conditions :** après RG-12.1, `déborde(d')`.
- **Post-conditions :** débordement signalé, une question est posée (RG-13.5) ; rien d'autre n'est déplacé.
- **État externe requis :** capacité de d' (agenda).
- **Simulateur nécessaire :** simulateur d'agenda (déplacement + réunions).
- **Expression formelle :** `déborde(d') → question(d') ∧ ∀ e' ≠ e : jour_planifié(e') inchangé`.

**RG-12.4 : Déplacement hors capacité** `@Invariant`
- **Réf AC :** [US-12] edge « week-end ou congé »
- **Expression formelle :** `capacité(d') = 0 → déplacement accepté ∧ signalé « hors capacité »`.

**RG-12.5 : Déplacement après l'échéance** `@Invariant`
- **Réf AC :** [US-12] edge
- **Expression formelle :** `d' > échéance(e) → déplacement accepté ∧ en_retard(e)` (RG-6.3).

#### Matrice de cas — US-12

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Mercredi → jeudi | Nominal | bloc déplacé | jeudi a la place | jour_planifié = jeudi, rang et durée inchangés | RG-12.1, RG-12.2 |
| 2 | Même jour, autre heure | Edge | bloc déplacé de 10h à 15h | — | pile inchangée | RG-12.1 |
| 3 | Jour d'arrivée débordé | Edge | bloc déplacé | jeudi plein | question posée, rien d'autre ne bouge | RG-12.3 |
| 4 | Vers un samedi | Edge | — | — | accepté, « hors capacité » | RG-12.4 |
| 5 | Après l'échéance | Edge | — | échéance mercredi | accepté, en retard | RG-12.5 |
| 6 | Bloc posé sur une réunion | Edge | — | réunion existante | voir CONFLIT-9 | RG-12.1 |
| 7 | Bloc supprimé à la main | Edge | — | — | [RENVOI-3] | — |
| 8 | Bloc redimensionné à la main | Edge | — | — | [RENVOI-3] | — |

### SPEC-US-13 : Planifier la semaine le lundi et recalculer chaque matin
**Réf :** US-13, RG-G6

#### Règles métier formalisées

**RG-13.1 : Placement au premier jour qui suffit** `@Invariant`
- **Réf AC :** [US-13/AC-13.1], [US-13/AC-13.3], edge « plus long que chaque jour »
- **Pré-conditions :** pile, capacités, date du jour ; jours candidats J = jours travaillés de la semaine courante à partir du jour d'exécution ([AMB-5]).
- **Post-conditions :** chaque élément non planifié non urgent est placé ou signalé non placé.
- **Expression formelle :**
  ```
  pour e dans pile, par rang croissant, avec jour_planifié(e) indéfini ∧ ¬urgent(e) :
    d* = min { d ∈ J : capacité(d) − charge(d) ≥ durée(e) }
    si d* existe : jour_planifié(e) := d*   (charge(d*) mise à jour pour les suivants)
    sinon        : e reste non planifié ∧ avertissement(e)
  ```
- **Cas d'erreur :** aucun ; l'absence de place est un avertissement.

**RG-13.2 : L'existant ne bouge pas** `@Invariant`
- **Réf AC :** [US-13/AC-13.3], [US-13/AC-13.5]
- **Expression formelle :** `∀ e, jour_planifié(e) défini avant l'exécution → jour_planifié(e) identique après`, sauf application d'une réponse de l'utilisateur (RG-13.5) ou déplacement de bloc dans l'agenda (RG-12.1).

**RG-13.3 : Urgence** `@Invariant`
- **Réf AC :** [US-13/AC-13.4], edge « échéance avant le premier jour disponible », Hypothèse « urgent »
- **Expression formelle :** `urgent(e) ⇔ marqué_urgent(e) ∨ (échéance(e) définie ∧ (d*(e) indéfini ∨ d*(e) > échéance(e)))`, avec d* tel que défini en RG-13.1. `urgent(e) ∧ jour_planifié(e) indéfini → e n'est pas placé automatiquement ∧ question(e)`.

**RG-13.4 : Recalcul du matin** `@Property`
- **Réf AC :** [US-13/AC-13.2]
- **Pré-conditions :** jour travaillé, heure de recalcul atteinte ([RENVOI-7]).
- **Post-conditions :** agendas relus, capacités à jour (RG-8.5), blocs déplacés pris en compte (RG-12.1), une question par jour en débordement.
- **État externe requis :** agendas, date et heure.
- **Simulateur nécessaire :** simulateur d'agendas + horloge simulée (jours, heures, jours fériés, appareil éteint).
- **Expression formelle :** `recalcul(t) → ∀ d ∈ J : déborde(d) → question(d)`. Placement des éléments créés en cours de semaine par le recalcul : [AMB-6].

**RG-13.5 : Questions** `@Property`
- **Réf AC :** [US-13/AC-13.4], [US-13/AC-13.5], [US-13/AC-13.6], RG-G6
- **Pré-conditions :** situation d'urgence (RG-13.3) ou de débordement (RG-8.4, RG-12.3).
- **Post-conditions :** une question visible, avec au moins deux choix concrets dont l'effet est décrit ; tant qu'elle est sans réponse, rien n'est déplacé pour la résoudre ; la réponse est appliquée immédiatement et ferme la question.
- **État externe requis :** questions ouvertes, réponses dans le temps.
- **Simulateur nécessaire :** simulateur d'utilisateur (répond, ne répond pas, répond tard) + horloge.
- **Expression formelle :** `question q ouverte → visible(q) ∧ ∀ e concerné par q : jour_planifié(e), durée(e) inchangés par l'outil` ; `répondre(q, c) → effet(c) appliqué ∧ q fermée ∧ aucun autre changement`. Ordre et expiration : [RENVOI-6].
- **Cas d'erreur :** réponse à une question déjà fermée → refus explicite, rien modifié [DÉRIVÉE].

**RG-13.6 : Exécution sans ouverture de l'outil** `@Property`
- **Réf AC :** [US-13/AC-13.7], edge « ordinateur éteint »
- **Pré-conditions :** heure de recalcul atteinte, outil non ouvert.
- **Post-conditions :** le recalcul a eu lieu ; si l'appareil était éteint, il a lieu au démarrage suivant ; le résultat est prêt à l'ouverture.
- **État externe requis :** état de l'appareil (allumé, éteint), horloge.
- **Simulateur nécessaire :** horloge simulée + cycles marche/arrêt de l'appareil.
- **Expression formelle :** `∀ jour travaillé j, ∃ recalcul r(j) avant la première ouverture de j, ou au premier démarrage après l'heure prévue`. Faisabilité : [CONFLIT-7], [CONFLIT-8].

**RG-13.7 : Idempotence** `@Invariant` [DÉRIVÉE]
- **Réf AC :** [US-13/AC-13.2], [US-13/AC-13.5]
- **Expression formelle :** `recalcul(recalcul(S)) = recalcul(S)` à entrées égales ; une même situation ne produit jamais deux questions ouvertes. Plusieurs appareils : [AMB-22].

**RG-13.8 : Jour de la planification hebdomadaire** `@Invariant`
- **Réf AC :** [US-13/AC-13.1], edge « lundi férié », Hypothèse « premier jour travaillé »
- **Expression formelle :** `planification_hebdo(semaine) a lieu le premier jour d de la semaine tel que d ∈ jours_travaillés ∧ ¬férié_ou_chômé(d)`. Source de `férié_ou_chômé` : [AMB-7].

#### Matrice de cas — US-13

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Lundi, 3 éléments non planifiés | Nominal | planification hebdo | capacité libre | placés au premier jour qui suffit, par rang | RG-13.1 |
| 2 | Élément plus petit après un gros non placé | Edge | rang 1 : 6 h ; rang 2 : 1 h | lundi libre 2 h, reste plein | rang 1 non placé + avertissement, rang 2 lundi | RG-13.1 |
| 3 | Élément plus long que chaque jour | Edge | 8 h | — | non planifié + avertissement | RG-13.1 |
| 4 | Élément déjà planifié jeudi | Nominal | planification | jeudi plein | ne bouge pas | RG-13.2 |
| 5 | Engagement, échéance avant le premier jour possible | Edge | échéance mardi | premier jour possible mercredi | urgent, question, non placé | RG-13.3 |
| 6 | Marqué urgent | Edge | — | — | question, non placé | RG-13.3 |
| 7 | Réunion ajoutée la veille | Nominal | recalcul mardi | mardi déborde d'1 h | question « repousser X à mercredi, ou accepter ? » | RG-13.4, RG-13.5 |
| 8 | Question sans réponse | Edge | — | 2 jours sans réponse | rien déplacé, question visible ; expiration [RENVOI-6] | RG-13.5 |
| 9 | Réponse « repousser X » | Nominal | choix | question ouverte | X déplacé, question fermée, rien d'autre | RG-13.5 |
| 10 | Réponse « réduire la durée » | Nominal | choix | — | durée fixée (correction) | RG-13.5, RG-7.3 |
| 11 | Lundi férié | Edge | — | lundi chômé | planification mardi | RG-13.8 |
| 12 | Ordinateur éteint à l'heure | Edge | — | éteint | recalcul au démarrage | RG-13.6 |
| 13 | Recalcul lancé deux fois | Edge | — | — | même état, pas de question en double | RG-13.7 |
| 14 | Plusieurs questions | Edge | — | 3 ouvertes | toutes visibles ; ordre [RENVOI-6] | RG-13.5 |

### SPEC-US-14 : Déclarer les invariants de mon dépôt
**Réf :** US-14 ; arbitrage « Familles d'invariants v1 » ; plan §Produit

#### Règles métier formalisées

**RG-14.1 : Fichier versionné** `@Invariant`
- **Réf AC :** [US-14/AC-14.1]
- **Expression formelle :** les invariants de dépôt sont lus dans un fichier d'emplacement conventionnel du dépôt ([À DÉFINIR] au cycle de US-14), dans l'état du code analysé. Version (base ou tête) utilisée pour une modification proposée : [CONFLIT-12].

**RG-14.2 : Structure minimale** `@Invariant`
- **Réf AC :** [US-14/AC-14.2], [US-14/AC-14.4]
- **Expression formelle :** `∀ invariant i : nom(i) non vide ∧ description(i) non vide ∧ règle(i) ∈ familles_v1 ∧ paramètres(règle(i)) valides`. La description figure telle quelle dans chaque rapport de violation. La compréhension par un non-spécialiste (AC-14.4) est un test d'acceptation manuel, non mécanisable.

**RG-14.3 : Fichier mal formé** `@Invariant`
- **Réf AC :** [US-14/AC-14.3]
- **Expression formelle :** `mal_formé(F) → refus du fichier entier ∧ message(nom ou position de l'invariant fautif, raison)`.
- **Cas d'erreur :** syntaxe illisible, champ manquant, famille inconnue, paramètre invalide, nom en double (RG-14.4).

**RG-14.4 : Noms uniques** `@Invariant`
- **Réf AC :** [US-14] edge
- **Expression formelle :** `∀ i ≠ j : nom(i) ≠ nom(j)` ; sinon refus (RG-14.3) qui nomme le doublon.

**RG-14.5 : Invariant sans objet** `@Invariant`
- **Réf AC :** [US-14] edge
- **Expression formelle :** `portée(i) ∩ fichiers(dépôt) = ∅ → avertissement « suspect » ∧ verdict non affecté`.

**RG-14.6 : Familles v1** `@Invariant` [ARB]
- **Réf AC :** [US-14/AC-14.2], arbitrage, plan brique 1
- **Expression formelle :**
  - `frontière_import(S, C)` : `∀ f ∈ S, ∀ import x de f : module(x) ∉ C`. Directs seulement ou transitifs : [AMB-14].
  - `type_domaine(notion, T, P)` : dans P, toute valeur relevant de `notion` est de type T, jamais d'un type primitif substituable (ex. montant : `Money`, jamais `float`). Critère de détection : [AMB-14].
  - `appel_interdit(P, F)` : `∀ f ∈ P : aucun appel à F`.

#### Matrice de cas — US-14

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Facturation ↛ e-mails | Nominal | frontière_import(facturation, emails) | — | accepté | RG-14.6 |
| 2 | Description absente | Erreur | invariant sans description | — | refus, nom + raison | RG-14.2, RG-14.3 |
| 3 | Famille inconnue | Erreur | `regle: nommage` | — | refus, nom + raison | RG-14.3 |
| 4 | Noms en double | Erreur | deux « no-mail » | — | refus, doublon nommé | RG-14.4 |
| 5 | Portée vide | Edge | portée `legacy/` inexistante | — | avertissement « suspect », non bloquant | RG-14.5 |
| 6 | Fichier illisible | Erreur | syntaxe cassée | — | refus avec position | RG-14.3 |

### SPEC-US-15 : Vérifier les invariants à chaque modification, sans IA
**Réf :** US-15 ; plan « @Invariant sans état, bloquant, sans LLM en CI »

#### Règles métier formalisées

**RG-15.1 : Sans IA, sans réseau** `@Invariant` `[CLASSIFICATION À VALIDER]`
- **Réf AC :** [US-15/AC-15.1], [US-15/AC-15.2]
- **Expression formelle :** `vérification(code, invariants)` ne sollicite aucun fournisseur d'IA et aucun service réseau ; même comportement en local (`arbitre diff`) et en chaîne de vérification automatique.
- *Classification à valider : propriété de construction (fonction pure) ; sa preuve passe par un observateur réseau.*

**RG-15.2 : Déterminisme** `@Invariant`
- **Réf AC :** [US-15/AC-15.3]
- **Expression formelle :** `∀ code, invariants : vérification(code, invariants)` donne le même verdict et le même rapport (ordre compris), quels que soient la machine, l'ordre de lecture des fichiers et l'environnement.

**RG-15.3 : Verdict** `@Invariant`
- **Réf AC :** [US-15/AC-15.4], [US-15/AC-15.5]
- **Expression formelle :** `échec ⇔ ∃ violation ∨ fichier d'invariants mal formé` ; `succès` sinon. Chaque violation est rapportée avec : nom de l'invariant, description, fichier, ligne. Périmètre (tout l'état résultant ou seulement les violations introduites) : [CONFLIT-17].

**RG-15.4 : Langage non pris en charge** `@Invariant`
- **Réf AC :** [US-15] edge, Hypothèse « Python d'abord »
- **Expression formelle :** `langage(f) ∉ pris_en_charge → f listé « non vérifié » ∧ verdict non affecté`.

**RG-15.5 : Fichier syntaxiquement invalide** `@Invariant`
- **Réf AC :** [US-15] edge
- **Expression formelle :** `invalide(f) → f listé « non vérifiable »`. Effet sur le verdict : [AMB-15].

**RG-15.6 : Pas de fichier d'invariants** `@Invariant`
- **Réf AC :** [US-15] edge
- **Expression formelle :** `fichier_invariants absent → succès ∧ mention « aucun invariant déclaré »`.

#### Matrice de cas — US-15

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Facturation appelle les e-mails | Erreur | import ajouté | invariant frontière | échec, nom + fichier + ligne | RG-15.3 |
| 2 | Modification conforme | Nominal | — | invariants respectés | succès | RG-15.3 |
| 3 | Deux exécutions | Nominal | même code | — | verdict et rapport identiques | RG-15.2 |
| 4 | Hors ligne | Nominal | — | réseau coupé | même verdict | RG-15.1 |
| 5 | Fichier `.ts` | Edge | — | TypeScript non pris en charge | « non vérifié », verdict inchangé | RG-15.4 |
| 6 | Fichier Python invalide | Edge | — | — | « non vérifiable », verdict [AMB-15] | RG-15.5 |
| 7 | Aucun fichier d'invariants | Edge | — | — | succès + mention | RG-15.6 |
| 8 | Fichier d'invariants mal formé | Erreur | — | — | échec, invariant fautif nommé | RG-15.3, RG-14.3 |
| 9 | Violation préexistante | Edge | modification sans rapport | violation déjà là | voir CONFLIT-17 | RG-15.3 |
| 10 | Usage de `float` pour un montant | Erreur | — | type_domaine(montant, Money) | échec | RG-15.3, RG-14.6 |

### SPEC-US-16 : Lire les décisions prises dans une modification plutôt que son code
**Réf :** US-16 ; arbitrages « Extraction », « Persistance des acceptations »

#### Règles métier formalisées

**RG-16.1 : Liste des décisions** `@Invariant` [ARB]
- **Réf AC :** [US-16/AC-16.1]
- **Expression formelle :** `décisions(M) = décisions_structurelles(M) ∪ décisions_IA(M)`. `décisions_structurelles` est déterministe, sans IA, utilisable sans clé, et couvre les catégories : dépendances, API publique, migrations, modules, configuration [ARB] (déclencheurs précis : [À DÉFINIR] au cycle de US-16). Chaque décision porte : résumé en une phrase, catégorie, origine, ≥ 1 emplacement (fichier, lignes). Taille maximale : [RENVOI-9].

**RG-16.2 : Statut de couverture** `@Invariant`
- **Réf AC :** [US-16/AC-16.2]
- **Expression formelle :** `statut(δ) ∈ {respecte, viole, non couverte}`, calculé uniquement à partir de la vérification déterministe (US-15), y compris pour une décision d'origine IA. Définition exacte : [AMB-18].

**RG-16.3 : Décisions IA marquées et non bloquantes** `@Invariant` [ARB]
- **Réf AC :** [US-16/AC-16.1], arbitrage « Extraction »
- **Expression formelle :** `origine(δ) = IA → marquée « proposé par IA » ∧ n'affecte ni le verdict ni le code de retour` ; `fournisseur = ∅ → décisions_IA = ∅` sans erreur.

**RG-16.4 : Acceptation individuelle et persistance** `@Invariant` [ARB]
- **Réf AC :** [US-16/AC-16.3], arbitrage « Persistance »
- **Expression formelle :** `∀ δ : état_revue(δ) ∈ {à relire, acceptée, rejetée}`, modifiable décision par décision ; l'état est écrit dans le fichier de décisions du dépôt, versionné avec la modification. Effet d'un rejet : [AMB-19]. Réécriture d'historique : [CONFLIT-13].

**RG-16.5 : Fichiers propres à l'outil exclus** `@Invariant` [DÉRIVÉE]
- **Réf AC :** [US-16/AC-16.1], [US-17/AC-17.2]
- **Expression formelle :** les modifications du fichier de décisions ne produisent pas de décision. Voir [CONFLIT-14] ; le fichier d'invariants, lui, relève de [CONFLIT-12].

**RG-16.6 : Modification cosmétique** `@Invariant`
- **Réf AC :** [US-16] edge
- **Expression formelle :** `cosmétique(M) → décisions(M) = ∅ ∧ message « aucune décision »`. Définition de `cosmétique` : [CONFLIT-15].

**RG-16.7 : Affichage sur la page de la modification** `@Property`
- **Réf AC :** [US-16/AC-16.4]
- **Pré-conditions :** modification proposée hébergée (GitHub d'abord).
- **Post-conditions :** la liste des décisions est publiée sur la page de la modification.
- **État externe requis :** hébergeur du dépôt, droits de publication.
- **Simulateur nécessaire :** hébergeur simulé (page de PR, échec d'écriture, droits manquants).
- **Expression formelle :** `publier(M) → page(M) contient décisions(M) avec statut et état de revue`.
- **Cas d'erreur :** hébergeur injoignable ou droits manquants → erreur explicite, liste disponible en local, verdict de vérification inchangé [DÉRIVÉE].

#### Matrice de cas — US-16

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | 40 fichiers, 5 décisions | Nominal | M | — | 5 décisions, emplacements | RG-16.1 |
| 2 | Ajout d'une dépendance | Nominal | M | — | décision « ajoute une dépendance à X », structurelle | RG-16.1 |
| 3 | Rejet d'une décision | Nominal | rejeter δ2 | — | état écrit dans le fichier de décisions | RG-16.4 |
| 4 | Décision qui viole | Erreur | M | invariant violé | statut `viole` | RG-16.2 |
| 5 | Décision IA | Edge | M | fournisseur configuré | marquée « proposé par IA », verdict inchangé | RG-16.3 |
| 6 | Sans fournisseur | Edge | M | fournisseur = ∅ | décisions structurelles seules, pas d'erreur | RG-16.3 |
| 7 | Mise en forme seule | Edge | M | — | aucune décision + message | RG-16.6 |
| 8 | Renommage d'une fonction publique | Edge | M | — | voir CONFLIT-15 | RG-16.6 |
| 9 | M modifie le fichier de décisions | Edge | M | — | pas de décision pour ce fichier | RG-16.5 |
| 10 | GitHub injoignable | Erreur | publier | — | erreur explicite, liste locale | RG-16.7 |
| 11 | Modification très volumineuse | Edge | M | — | [RENVOI-9] | RG-16.1 |

### SPEC-US-17 : Voir ce qui a changé entre deux itérations d'une modification
**Réf :** US-17

#### Règles métier formalisées

**RG-17.1 : Identité de décision** `@Invariant`
- **Réf AC :** [US-17/AC-17.1], edge « historique réécrit »
- **Expression formelle :** `id(δ)` est calculée sur le contenu (catégorie + objet de la décision), indépendante des commits et des numéros de ligne. Composition exacte : [AMB-17].

**RG-17.2 : Écart entre itérations** `@Invariant`
- **Réf AC :** [US-17/AC-17.1]
- **Expression formelle :** pour les itérations n−1 et n :
  `ajoutées = ids(Dₙ) \ ids(Dₙ₋₁)` ; `retirées = ids(Dₙ₋₁) \ ids(Dₙ)` ; `modifiées = { id ∈ ids(Dₙ) ∩ ids(Dₙ₋₁) : substance(δₙ) ≠ substance(δₙ₋₁) }`. Un simple décalage d'emplacement n'est pas une modification [À VALIDER, AMB-17].

**RG-17.3 : Pas de re-relecture de l'acquis** `@Invariant`
- **Réf AC :** [US-17/AC-17.2]
- **Expression formelle :** `acceptée(id) ∧ id ∉ modifiées → état_revue = acceptée` (non présentée à relire) ; `[DÉRIVÉE] id ∈ modifiées → état_revue := à relire`.

**RG-17.4 : Rejet réapparu** `@Invariant`
- **Réf AC :** [US-17/AC-17.3]
- **Expression formelle :** `rejetée(id) à une itération k < n ∧ id ∉ ids(Dₙ₋₁) ∧ id ∈ ids(Dₙ) → signalement explicite`. Définition à confirmer : [AMB-20].

**RG-17.5 : Calcul sur le contenu** `@Invariant`
- **Réf AC :** [US-17] edges
- **Expression formelle :** `écart(n−1, n)` ne dépend que des états de code (base, tête) des deux itérations et des fichiers de décisions ; `n = 1 → toutes ajoutées`.

#### Matrice de cas — US-17

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | 1 retirée, 1 nouvelle | Nominal | itération 2 | itération 1 relue | « 1 retirée, 1 nouvelle », seules à relire | RG-17.2 |
| 2 | Acceptée inchangée | Nominal | itération 2 | δ acceptée | non présentée à relire | RG-17.3 |
| 3 | Acceptée puis modifiée | Edge | itération 2 | δ acceptée | à relire | RG-17.3 |
| 4 | Rejetée qui revient | Edge | itération 3 | δ rejetée en 1, absente en 2 | signalée | RG-17.4 |
| 5 | Lignes décalées seulement | Edge | itération 2 | — | non modifiée [À VALIDER] | RG-17.2 |
| 6 | Push forcé | Edge | itération 2 | historique réécrit | écart sur le contenu | RG-17.5 |
| 7 | Première itération | Edge | itération 1 | — | toutes nouvelles | RG-17.5 |
| 8 | Fichier de décisions perdu au push forcé | Erreur | itération 2 | acceptations absentes | voir CONFLIT-13 | RG-17.3 |

### SPEC-US-18 : Démarrer avec des invariants proposés, preuves à l'appui
**Réf :** US-18 ; plan « Skill d'onboarding », « Piège : inférer fige la dérive »

#### Règles métier formalisées

**RG-18.1 : Invariants candidats** `@Property`
- **Réf AC :** [US-18/AC-18.1]
- **Pré-conditions :** dépôt, fournisseur d'IA configuré.
- **Post-conditions :** liste de candidats, chacun avec nom, description et règle exprimée dans une famille v1 [DÉRIVÉE : un candidat hors famille v1 ne peut pas être vérifié sans IA (AC-18.4)].
- **État externe requis :** réponse du fournisseur d'IA.
- **Simulateur nécessaire :** fournisseur simulé (candidats valides, mal formés, hors famille, aucun).
- **Expression formelle :** `∀ c ∈ candidats : valide_selon_RG-14.2(c)` ; candidat invalide → écarté, non présenté.
- **Cas d'erreur :** réponse du fournisseur inexploitable → message explicite, aucun candidat, rien écrit.

**RG-18.2 : Preuves et contre-exemples calculés sans IA** `@Invariant` [DÉRIVÉE]
- **Réf AC :** [US-18/AC-18.2], [US-18/AC-18.4], edge « candidat déjà violé »
- **Expression formelle :** `∀ c : contre_exemples(c) = violations(vérification(code, {c}))` (US-15) et `preuves(c)` = emplacements conformes dans la portée, comptés de façon déterministe ; ensemble vide → mention « aucun ». L'IA propose, la vérification prouve.

**RG-18.3 : Adoption explicite** `@Invariant`
- **Réf AC :** [US-18/AC-18.3], RG-G6
- **Expression formelle :** `fichier_invariants` n'est modifié que par `adopter(c)` explicite du mainteneur, candidat par candidat ; aucune autre action ne l'écrit.

**RG-18.4 : Un invariant adopté est un invariant comme un autre** `@Invariant`
- **Réf AC :** [US-18/AC-18.4]
- **Expression formelle :** `adopter(c) → c ∈ fichier_invariants ∧ vérifié selon RG-15.*` sans IA.

**RG-18.5 : Fournisseur choisi, et son absence** `@Property`
- **Réf AC :** [US-18/AC-18.5], edge « aucun fournisseur »
- **Pré-conditions :** réglage de fournisseur (US-4).
- **Post-conditions :** la proposition utilise le fournisseur configuré ; sans fournisseur, elle est indisponible avec un message et le reste du module fonctionne.
- **État externe requis :** fournisseur configuré et sa disponibilité.
- **Simulateur nécessaire :** bouchons de fournisseurs (Claude, GPT, Mistral, local, absent).
- **Expression formelle :** `fournisseur = ∅ → proposer() = message « indisponible » ∧ US-14..17 nominales`. Envoi du code au fournisseur : [CONFLIT-16].

**RG-18.6 : Matière insuffisante** `@Invariant`
- **Réf AC :** [US-18] edge « dépôt vide ou minuscule »
- **Expression formelle :** `taille_analysable(dépôt) < seuil → message « pas assez de matière » ∧ aucun candidat`. Seuil : [À DÉFINIR] au cycle de US-18.

#### Matrice de cas — US-18

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | « Aucun appel réseau depuis domaine » | Nominal | proposer | 120 conformes, 0 violation | candidat avec 120 preuves, « aucun » contre-exemple | RG-18.1, RG-18.2 |
| 2 | Adoption | Nominal | adopter(c) | — | ajouté au fichier, vérifié sans IA | RG-18.3, RG-18.4 |
| 3 | Candidat déjà violé | Edge | proposer | Money ×47, float ×3 | 3 contre-exemples = violations de la vérification | RG-18.2 |
| 4 | Pas d'adoption | Edge | proposer, ignorer | — | fichier d'invariants inchangé | RG-18.3 |
| 5 | Candidat hors famille v1 | Erreur | réponse fournisseur | — | écarté | RG-18.1 |
| 6 | Dépôt minuscule | Edge | proposer | 2 fichiers | « pas assez de matière » | RG-18.6 |
| 7 | Sans fournisseur | Erreur | proposer | fournisseur = ∅ | indisponible + message, reste OK | RG-18.5 |
| 8 | Fournisseur en panne | Erreur | proposer | injoignable | erreur explicite, rien écrit | RG-18.5, RG-4.5 |

### Modèle de menace et de contrôle du module agents (itération 3)
**Réf :** arbitrages de la revue avocat du diable du 2026-12-05 [ARB-DA] et modèle de menace de Quentin (`05b_da_specs_v4.md`, sections « Arbitrage… modèle de menace » et « Réponses… itération 2 ») ; fiche de la bande §5 ; RG-G10 à RG-G12. Diagramme : `formal/securite.puml`.

Ce paragraphe fixe le cadre que les SPEC-US-21 à 34 supposent ; les règles elles-mêmes sont numérotées dans chaque SPEC.
- **Modèle de menace.** Les agents sont semi-fiables : ils agissent parfois au nom du pilote, y compris sur des composants sensibles (`.env`, configuration), et ce qu'ils produisent est relu et revu en CI. La sécurité de V1 vise les **erreurs** (go ambigu, go périmé, double exécution, geste fermé à tort, cible qui a changé depuis le go) et la **traçabilité**. Elle ne vise pas un agent malveillant qui tourne sous le même compte système.
- **Risque résiduel assumé** (dit une fois ici, N-1, N-2) : une session sous le même compte peut, si elle le veut, écrire le stockage d'OpenArbitre, piloter l'interface pendant une fenêtre ouverte, modifier ce que l'exécuteur lance sans que l'empreinte le couvre (fichiers ignorés, configuration git, `PATH`), ou lancer elle-même une commande avec des identifiants qu'elle atteint. Aucune règle de ce document ne prétend l'en empêcher. Le filet est la CI et la revue ; la trace (auteur de chaque action, alerte « fait hors exécuteur », RG-23.1) rend l'écart visible.
- **OpenArbitre lance les sessions** [ARB-DA 1], par un **lanceur** (un adaptateur par outil d'exécution, Claude Code d'abord). Une règle qui exige une capacité que l'outil n'offre pas est **surveillée** (constatée et signalée) au lieu d'être **tenue** (RG-26.5). Le bac à sable est **au choix de l'utilisateur, par session** (RG-25.14) : il réduit le risque résiduel, il n'est exigé par aucune règle.
- **Sessions lancées hors d'OpenArbitre** : acceptées. Leurs dépôts sont marqués « déposant non vérifié » (RG-21.10) et peuvent mener à une exécution, toujours par le go du pilote (fenêtre, empreinte).
- **Toute exécution d'un geste « à autoriser » passe par l'exécuteur d'OpenArbitre**, sur la machine exécutante (RG-26.6), dans la copie de travail de la session, après avoir vérifié que la révision et les fichiers suivis n'ont pas changé depuis le go (fichiers ignorés compris tels quels, Q6 (b)), sous un bail exclusif tenu par la commande (RG-25.2, RG-25.4). Une session demande l'exécution ; elle ne lance pas elle-même une commande soumise à autorisation (convention, surveillée par RG-23.1).
- **Les actions du pilote** (liste fermée, RG-25.12) ne sont offertes que par l'interface (PWA servie en local, RG-25.15 ; le téléphone après la synchronisation), et ne sont acceptées que dans une **fenêtre de présence** ouverte par une preuve biométrique, sur le modèle de `sudo` [ARB-DA 2] (RG-25.11, RG-25.13). La fenêtre garde des erreurs et des clics accidentels ; un go sur une cible critique redemande la preuve.
- **Hors de la construction, et dit** : la véracité de la cible, de la portée et de la catégorie déclarées par une session ([AMB-30], [AMB-38]) ; le contenu d'un script du dépôt, fixé par la révision mais non affiché ; le risque résiduel ci-dessus.

### SPEC-US-19 : Un élément commun à tous les modules, et ce qui le bloque
**Réf :** US-19, RG-G2 (version du 2026-12-05), RG-G7 ; arbitrage du 2026-12-05 « le socle porte l'élément générique et la relation bloque » [ARB-12] ; arbitrages 1 et 2 sur la spec formelle. Modèles formels : `formal/graphe.puml`, `formal/geste.puml`. **Périmètre : V1.**

#### Règles métier formalisées

**RG-19.1 : Forme commune de l'élément** `@Invariant` [ARB-12]
- **Réf AC :** [US-19/AC-19.1]
- **Pré-conditions :** création d'un élément par un module, l'utilisateur ou une source.
- **Post-conditions :** l'élément stocké a la forme commune, quel que soit son créateur.
- **Expression formelle :** `∀ e : intitulé(e) non vide ∧ type(e) ∈ {geste, décision en attente, engagement daté, connaissance} ∧ statut_stocké(e) ∈ {actif, fait, supprimé} ∧ origine(e) = (créateur, objet d'origine?) ∧ destinataire(e) ∈ {pilote, agent}` (défaut : pilote, [CONFLIT-22]) avec `créateur ∈ modules ∪ {utilisateur} ∪ sources`. Le quatrième statut, `inconnu`, est dérivé (RG-19.10), jamais stocké. RG-6.1 et RG-6.2 s'appliquent à l'élément du socle. Les champs propres au planning (rang, priorité, durée, jour planifié, urgence, sujet public) sont une extension de l'élément. Le type `connaissance` (ajouté pour US-35, [CONFLIT-28]) a ses propres champs et n'entre dans aucune pile (RG-35.1).
- **Cas d'erreur :**
  - Créateur absent ou inconnu → refus explicite.
  - Forme invalide (RG-6.1) → refus explicite, quel que soit le créateur.

**RG-19.2 : Origine visible** `@Invariant`
- **Réf AC :** [US-19/AC-19.2]
- **Expression formelle :** `∀ e affiché ou listé (toutes surfaces, sortie structurée comprise) : créateur(e) exposé`.

**RG-19.3 : Bloqueurs et jouabilité** `@Invariant`
- **Réf AC :** [US-19/AC-19.3], [US-19/AC-19.4], edge « élément bloquant fait »
- **Pré-conditions :** relation `bloque ⊆ Élément × Élément`, orientée (`b bloque e`).
- **Post-conditions :** la jouabilité est une valeur dérivée, recalculée, jamais saisie.
- **Expression formelle :** `bloqueurs_actifs(e) = { b : b bloque e ∧ statut_stocké(b) = actif }` (un bloqueur `inconnu` est stocké `actif` : **il bloque**) ; `jouable(e) ⇔ statut_stocké(e) = actif ∧ bloqueurs_actifs(e) = ∅ ∧ e ∉ cycle(bloque)`. Un bloqueur fait ou supprimé cesse de bloquer sans que la relation soit effacée.
- **Cas d'erreur :** relation vers un élément introuvable → refus à la création ; relation reçue par synchronisation vers un élément inconnu → conservée, ignorée pour la jouabilité jusqu'à réception de l'élément [DÉRIVÉE].

**RG-19.4 : Ce qu'un élément débloque** `@Invariant`
- **Réf AC :** [US-19/AC-19.3], [US-21/AC-21.4]
- **Expression formelle :** `débloque(e) = |{ x ≠ e : statut_stocké(x) = actif ∧ e →⁺ x dans le sous-graphe de bloque restreint aux éléments actifs }|` (un élément atteint par deux chemins compte une fois). `débloque_direct(e) = |{ x actif : e bloque x }|` est exposé aussi. `partie_de` n'entre pas dans ce calcul.

**RG-19.5 : Boucles** `@Invariant`
- **Réf AC :** [US-19] edge « boucle »
- **Expression formelle :** `C = composantes fortement connexes de bloque, de taille ≥ 2 ou à boucle propre` ; `∀ e ∈ C : ¬jouable(e) ∧ signalé(C)` ; aucune donnée supprimée. Création locale d'une arête qui ferme une boucle → refusée ; boucle reçue par fusion ou d'une source → acceptée et signalée [AMB-23]. Pour en sortir : retirer une arête (RG-19.9).

**RG-19.6 : Désactivation et relations** `@Invariant`
- **Réf AC :** [US-19/AC-19.5], edge « module désactivé », RG-5.2, RG-5.5
- **Expression formelle :** `désactiver(m)` ne supprime ni les éléments créés par `m` ni les relations qui les touchent ; `activer(m)` les rend visibles. Un bloqueur actif invisible continue de bloquer, affiché « bloqué (module désactivé) » [AMB-24].

**RG-19.7 : `partie_de`, un parent sans effet sur la jouabilité** `@Invariant` [arbitrage 2 sur la spec formelle], N-13
- **Réf AC :** [US-19/AC-19.6]
- **Expression formelle :** `parent(e)` est **un champ** de l'élément enfant (au plus un parent par construction). `partie_de` n'a aucun effet sur `jouable` ni sur `débloque`. **Profondeur 1 en V1** : un élément qui a un parent ne peut pas être parent (aucune boucle de parenté possible). Un parent ne passe jamais à `fait` seul : `∀ parent p actif dont tous les enfants non supprimés sont faits : une question « p fait ? » ouverte` (une par parent, RG-13.7).
- **Cas d'erreur :** `parent(e)` vers un élément qui a lui-même un parent → refus.
- **Usage V1 :** le lot de cadrage (RG-21.6), seul producteur, est un élément parent de ses questions. Forêt générale (profondeur quelconque, `bloque` entre ancêtre et descendant) : après V1, quand un producteur l'exigera.

**RG-19.8 : `remplace`** *reporté après la V1 (réponse Q5 de Quentin, itération 2)* `[hors V1]`
- Aucun producteur en V1. Les arêtes V1 sont `bloque` et `partie_de`. Le texte de l'itération 2 (ancien supprimé et récupérable, arêtes reportées, acyclique, pas de résurrection) sera repris quand `remplace` aura un producteur, avec `doublon_de`.

**RG-19.9 : Arête retirée** `@Property`
- **Réf AC :** [US-19/AC-19.6], edge « boucle »
- **État externe requis :** arêtes réaffirmées par une source à chaque lecture.
- **Simulateur nécessaire :** source simulée qui réaffirme ses arêtes.
- **Expression formelle :** `retirer_arête(x)` (action du catalogue, auteur tracé) marque l'arête « retirée » ; une source qui la réaffirme ne la rétablit pas ; seul un auteur non source la rétablit. `[après synchro]` : la marque est collante à la fusion, elle ne cède qu'à un auteur non source, jamais à une réaffirmation plus récente venue d'un autre appareil (N-18).

**RG-19.10 : Statut `inconnu`, dérivé et jamais rassurant** `@Property` [arbitrage 1 sur la spec formelle]
- **Réf AC :** [US-19/AC-19.1], [US-20/AC-20.3], [US-23/AC-23.5]
- **État externe requis :** date de la dernière lecture réussie de la source de chaque élément (champ synchronisé, écrit par l'appareil qui lit la source).
- **Simulateur nécessaire :** source commandable (panne, reprise) + horloge.
- **Expression formelle :** `statut(e) = inconnu ⇔ statut_stocké(e) = actif ∧ e est lu dans une source ∧ (dernière lecture de la source échouée ∨ âge > A_source(s))` ; sinon `statut(e) = statut_stocké(e)`. Un élément `inconnu` : reste dans la pile, marqué ; bloque ses cibles (RG-19.3) ; n'est jamais présenté comme fait ni comme « rien à faire ». Le pilote peut le déclarer fait (RG-25.12) ; une lecture ultérieure qui le dit ouvert le rouvre avec alerte (RG-23.7). `inconnu` remplace la notion « non à jour » d'un élément ; `A_source` : [À DÉFINIR] par source au cycle de US-20. La date de lecture qui fait foi est celle de l'appareil qui lit la source ; en V1, sans synchronisation, c'est la machine locale (N-18).

#### Matrice de cas — US-19

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Geste créé par le module agents | Nominal | élément, créateur = agents | — | forme commune, origine « agents » visible | RG-19.1, RG-19.2 |
| 2 | Débloque par ricochet | Nominal | A bloque B, B bloque C | tous actifs | débloque(A) = 2, débloque_direct(A) = 1 | RG-19.4 |
| 3 | Bloqueur fait | Edge | A → fait | A bloque B, seul bloqueur | B jouable | RG-19.3 |
| 4 | Deux bloqueurs, un fait | Edge | A → fait | A et D bloquent B | B non jouable, attend D | RG-19.3 |
| 5 | Boucle issue d'une fusion | Edge | synchro | A bloque B, B bloque A | A, B non jouables, boucle signalée, rien supprimé | RG-19.5 |
| 6 | Créateur absent | Erreur | élément sans créateur | — | refus | RG-19.1 |
| 7 | Module créateur désactivé | Edge | désactiver agents | gestes actifs | gestes et relations conservés | RG-19.6 |
| 8 | Diamant | Edge | A bloque B et C, B et C bloquent D | actifs | débloque(A) = 3 | RG-19.4 |
| 9 | Bloqueur dont la source tombe | Edge | forge injoignable | revue X bloque « déployer » | X `inconnu`, « déployer » reste non jouable | RG-19.3, RG-19.10 |
| 10 | Parent d'un enfant | Erreur | `parent(L)` = P | L a déjà un parent | refus (profondeur 1) | RG-19.7 |
| 11 | *retirée (itération 3) : `bloque` ancêtre ↔ descendant, après V1* | — | — | — | — | — |
| 12 | Dernier enfant fait | Nominal | C → fait | seul enfant actif de P | une question « P fait ? », P reste actif | RG-19.7 |
| 13 | *retirée (itération 3) : `remplace` après V1* | — | — | — | — | — |
| 14 | Arête retirée, source qui la réaffirme | Edge | relecture de la source | arête retirée par le pilote | arête toujours retirée | RG-19.9 |

### SPEC-US-20 : Brancher des sources externes
**Réf :** US-20, RG-G2, RG-G5, RG-G10 [ARB-12]. **Périmètre : V1.**

#### Règles métier formalisées

**RG-20.1 : Trace de la source** `@Invariant`
- **Réf AC :** [US-20/AC-20.1]
- **Expression formelle :** `∀ e créé par une source s : origine(e) = (s, objet_id)` ; `∀ (s, objet_id) : au plus un élément non supprimé` [DÉRIVÉE].
- **Cas d'erreur :** objet sans identifiant stable → élément refusé et signalé.

**RG-20.2 : Cycle de vie piloté par une source qui lit** `@Property` N-3
- **Réf AC :** [US-20/AC-20.1], [US-20/AC-20.5], cas nominal « forge »
- **État externe requis :** état des objets dans la source.
- **Simulateur nécessaire :** source simulée (création, modification, clôture, réouverture, suppression d'objets).
- **Expression formelle :** pour une source qui lit : `objet créé → élément actif` ; `objet modifié → champs repris` (hors arêtes retirées, RG-19.9) ; `objet supprimé → statut = supprimé, auteur = source, récupérable` [AMB-37] ; `objet clos →` (a) **source tierce** (forge, chaîne d'intégration, outil de suivi, agenda) : `statut = fait, auteur = source` ; (b) **source écrite par un agent** (dépôt par CLI/MCP, liste de tâches de l'outil d'exécution) : `destinataire(e) = pilote → statut = supprimé, « retiré par l'agent », alerte` (jamais `fait`, RG-20.7) ; `destinataire(e) = agent → statut = fait`.

**RG-20.3 : Sources interchangeables** `@Invariant` `[CLASSIFICATION À VALIDER]`
- **Réf AC :** [US-20/AC-20.2]
- **Expression formelle :** `∀ module m, ∀ ensembles de sources S1, S2 : comportement(m) ne dépend que des éléments, pas de l'identité des sources`.

**RG-20.4 : Source injoignable** `@Property`
- **Réf AC :** [US-20/AC-20.3]
- **État externe requis :** joignabilité de la source, horloge.
- **Simulateur nécessaire :** source commandable (panne, lenteur, reprise) + horloge.
- **Expression formelle :** `injoignable(s) → éléments(s) conservés ∧ statut inconnu (RG-19.10) ∧ date de dernière lecture réussie affichée ∧ reste de l'outil nominal`.

**RG-20.5 : Périmètre ouvert** `@Property`
- **Réf AC :** [US-20/AC-20.4], RG-1.2
- **Simulateur nécessaire :** observateur des appels faits à la source.
- **Expression formelle :** `∀ lecture ou écriture de s : objet ∈ périmètre_ouvert(s)`. Étend PROP-2.

**RG-20.6 : Données mal formées** `@Invariant`
- **Réf AC :** [US-20] edge « données mal formées »
- **Expression formelle :** `lot(s) = valides ⊎ invalides → valides pris en compte ∧ ∀ i ∈ invalides : refusé ∧ signalé`.

**RG-20.7 : Une source ne clôt jamais un geste adressé au pilote** `@Invariant` [ARB-DA]
- **Réf AC :** [US-20/AC-20.5], [US-25/AC-25.10], RG-G12
- **Expression formelle :** `destinataire(g) = pilote → statut_stocké(g) := fait seulement par (a) une action du pilote (RG-25.12), (b) l'exécution réussie de son autorisation (RG-25.4), ou (c) une **source tierce** qui lit l'objet principal de g, d'une sorte de `sortes_lisibles` (RG-23.1)`. Une décision ou une autorisation adressée au pilote que sa source clôt (la session qui l'a déposée, ou la tâche qu'elle ferme dans son outil d'exécution, RG-20.2 b) devient **« retiré par l'agent »** (`supprimé`, auteur = source, alerte, récupérable), jamais « répondu » ni « décidé » ; un retrait ne transmet rien (RG-25.6). Un geste dont le destinataire est un agent (renvoyé, RG-24.4) peut être déclaré fait par une session de son chantier. Pendant `En exécution`, le retrait par la session est refusé (RG-25.4).
- **Cas d'erreur :** une session déclare fait ou tranche un geste adressé au pilote → refus explicite ; retrait pendant l'exécution → refus « en cours d'exécution ».

#### Matrice de cas — US-20

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Relecture à relire | Nominal | forge : modification à relire | — | un élément, origine (forge, id) | RG-20.1 |
| 2 | Fusion à la forge | Nominal | objet clos | élément actif | élément fait, auteur = source | RG-20.2 |
| 3 | Double lecture | Edge | même objet lu deux fois | élément existant | aucun doublon | RG-20.1 |
| 4 | Forge en panne | Erreur | lecture échoue | éléments connus | conservés, `inconnu` + date | RG-20.4, RG-19.10 |
| 5 | Un objet mal formé sur dix | Erreur | lot | — | 9 pris en compte, 1 refusé et signalé | RG-20.6 |
| 6 | Deux sources, même objet | Edge | — | — | [RENVOI-10] | — |
| 7 | Agent clôt sa propre décision | Erreur | dépôt « a : fusionner / b : attendre », puis « fait » par la CLI | geste au pilote | refus | RG-20.7 |
| 8 | Session retire son geste | Nominal | retrait | geste au pilote | « retiré par l'agent », alerte, aucune réponse transmise | RG-20.7 |
| 9 | Tâche fermée par l'agent | Erreur | tâche marquée terminée dans l'outil d'exécution | décision au pilote déposée par cette tâche | « retiré par l'agent », alerte, jamais « décidé » | RG-20.2, RG-20.7 |

### SPEC-US-35 : Une mémoire partagée par projet, que chaque session lit et nourrit
**Réf :** US-35 (besoin B12), RG-G2, RG-G5, RG-G6, RG-G7, RG-G10 ; « Arbitrages de Quentin sur la mémoire partagée (2026-12-05) » dans `01_story.md` [ARB-K] ; modèle de menace et de contrôle du module agents (agents semi-fiables : la mémoire vise les erreurs et la traçabilité, pas une session qui mentirait exprès). Modèles formels : `formal/connaissance.puml`, `formal/connaissance-cycle.puml`. **Périmètre : V1 (RG-35.1 à RG-35.15) ; RG-35.16 après la V1.** Branchement sur les sessions lancées : RG-26.7 (module agents).

#### Règles métier formalisées

**RG-35.1 : Une connaissance est un élément du socle, hors de la pile** `@Invariant` [ARB-K], [CONFLIT-28]
- **Réf AC :** [US-35/AC-35.1], [US-35/AC-35.2]
- **Pré-conditions :** affirmation par une session, l'utilisateur ou son assistant.
- **Post-conditions :** un élément de type `connaissance` est stocké, avec la forme commune (RG-19.1) et ses champs propres.
- **Expression formelle :** `∀ k : type(k) = connaissance ⇒ classes(k) ≠ ∅ ∧ énoncé(k) non vide ∧ portée_k(k) définie (RG-35.2) ∧ |attestations(k)| ≥ 1 (RG-35.3) ∧ statut_stocké(k) ∈ {actif, supprimé}` (`fait` n'a pas de sens ; « retiré » = `supprimé`, RG-35.15). Une connaissance n'est **jamais** dans une pile, n'est ni jouable ni bloquée, n'entre ni dans `débloque` (RG-19.4) ni dans le score (RG-9.6) ; plus généralement, toute règle ou vue qui compte ou parcourt les éléments actifs (« où en étions-nous », AC-27.3, compteurs de l'interface) exclut les connaissances, sauf mention contraire. `bloque` et `partie_de` ne touchent jamais une connaissance ; les relations entre connaissances sont des **arêtes typées** `(nom, de, vers, attestation, retirée)` dont le nom est libre (RG-35.9).
- **Forme commune (RG-19.1) :** `intitulé` = énoncé ; `origine` = (auteur de la première attestation, aucun objet) ; `destinataire` = sans objet (hors pile).
- **Cas d'erreur :** énoncé vide, aucune classe → refus explicite ; arête `bloque` ou `partie_de` vers ou depuis une connaissance → refus explicite.

**RG-35.2 : Portée = projet et environnement** `@Invariant` [ARB-K], [MANQUE-11]
- **Réf AC :** [US-35/AC-35.2], [US-35/AC-35.3]
- **Pré-conditions :** projet déclaré par le pilote : `projet = (nom, environnement ∈ {employeur, personnel}, dépôts)` ; un dépôt appartient à au plus un projet [Q-K1].
- **Expression formelle :** `portée_k(k) = (projet, environnement(projet))`, fixée à la création, jamais modifiée ; l'environnement est **copié** sur la connaissance (clé de l'isolation B11, V2). `∀ arête typée a : portée_k(de(a)) = portée_k(vers(a))`. La portée cloisonne l'**ABox** seule ; la TBox n'a pas de portée (RG-35.8, Q-K6).
- **Cas d'erreur :** projet absent ou inconnu → refus ; arête entre deux portées → refus explicite.

**RG-35.3 : Provenance par attestation** `@Invariant` [ARB-K]
- **Réf AC :** [US-35/AC-35.2], [US-35/AC-35.8]
- **Expression formelle :** `attestation = (auteur ∈ sessions ∪ {utilisateur, assistant}, vérifiée : bool, outil_d'exécution?, révision?, date)`. Une affirmation crée la première attestation, une confirmation en ajoute une (RG-35.14) ; une attestation n'est jamais modifiée. `vérifiée ⇔ auteur = session lancée portant son identité (RG-21.10)` ou auteur = utilisateur ; sinon « provenance non vérifiée », affichée. La **révision** d'une attestation de session lancée est la tête de sa copie de travail, lue par OpenArbitre au moment de l'écriture, jamais déclarée par la session (RG-26.7) ; pour un auteur non vérifié, elle est déclarée et marquée comme telle ; elle peut manquer (affirmation hors de tout dépôt). La révision est gardée pour information : la fraîcheur ne s'en sert pas (RG-35.13). Les **empreintes** d'une attestation : `empreintes(att) = { p ↦ empreinte du contenu de p }` pour chaque `p ∈ chemins(k)` (RG-35.13), lues par OpenArbitre au moment de l'écriture dans la copie de travail de l'auteur, modifications non commitées comprises (empreinte d'un dossier = celle de son contenu) ; pour un auteur non vérifié, dans la copie qu'il nomme (RG-21.10), sinon absentes ; chemin inexistant → empreinte « absent ». La date est celle de la machine locale. **Auteur distinct** : une session vérifiée par son identité, l'utilisateur, ou, pour un auteur non vérifié, le couple `(outil, identifiant déclaré)`, marqué non vérifié.
- **Cas d'erreur :** affirmation au nom d'une autre session lancée → refus (même règle que RG-21.10).

**RG-35.4 : Affirmer** `@Invariant` [ARB-K]
- **Réf AC :** [US-35/AC-35.1], AC-1.4
- **Pré-conditions :** portée valide (RG-35.2) ; cibles des arêtes existantes dans la même portée, ou localisateurs (RG-35.5).
- **Post-conditions :** connaissance et arêtes stockées en une écriture ; trouvables par toute recherche de la portée dès que l'écriture est confirmée à l'auteur (AC-1.4) ; aucune validation par la TBox ne bloque l'écriture (RG-35.9).
- **Expression formelle :** `affirmer(portée, classes, énoncé, concerne*, arêtes*) → k` avec `concerne` résolu en arêtes `concerne(k, x)` vers des individus à clé (RG-35.5).
- **Cas d'erreur :** cible d'arête introuvable ou d'une autre portée → refus de toute l'affirmation, rien d'écrit ; disque plein → RG-1.7.

**RG-35.5 : Individus à clé (fichier/composant, session)** `@Invariant` [ARB-K], [Q-K4]
- **Réf AC :** [US-35/AC-35.1], edge « connaissance sur un dépôt entier »
- **Expression formelle :** un individu de classe `fichier/composant` a pour clé `(dépôt, chemin)` (chemin d'un fichier ou d'un dossier ; chemin vide = dépôt entier) ; un individu `session` a pour clé l'identité de la session. `∀ portée, ∀ clé : au plus un individu actif`. Nommer un localisateur dans `concerne` (ou dans `classer`) trouve l'individu ou le crée ; un individu créé ainsi a pour énoncé sa clé et pour attestation celle de l'écriture qui le crée. Un individu `session` suit le rattachement des sessions (RG-27) : une session reprise sous un nouvel identifiant garde l'individu de la session rattachée. Un individu à clé **cumule** les classes qu'on lui affirme : `classer(portée, localisateur, C)` écrit une arête `a_classe(individu, C)` (cible = nom de classe, libre, RG-35.9) avec sa propre attestation, retirable comme toute arête ; `classes(individu) = {classe de clé} ∪ { C : a_classe(individu, C) active }`. Une connaissance non clé a ses classes fixées à la création.
- **Cas d'erreur :** dépôt hors des dépôts du projet → refus.

**RG-35.6 : Chercher et lire** `@Invariant` [ARB-K]
- **Réf AC :** [US-35/AC-35.3], edge « recherche sans projet »
- **Expression formelle :** `chercher(portée, mots?, classes?, concerne?, états?) ⊆ { k : portée_k(k) = portée }` — **une seule portée par recherche**, obligatoire ; plein texte sur l'énoncé et les noms, sans IA (RG-G5) ; les connaissances retirées n'apparaissent que si on le demande. Chaque résultat expose `classes`, `énoncé`, provenance (dernière attestation, vérifiée ou non) et les états dérivés `non typée` (RG-35.9), `contredite` (RG-35.12), `à revérifier` (RG-35.13), `confirmée` (RG-35.14). `lire(k)` rend en plus toutes ses attestations et ses arêtes.
- **Cas d'erreur :** portée absente → refus avec la liste des projets ; aucune correspondance → résultat vide, jamais une erreur.

**RG-35.7 : Surfaces** `@Invariant` [ARB-K]
- **Réf AC :** [US-35/AC-35.4], RG-3.1, RG-4.1, RG-25.12
- **Expression formelle :** `{chercher, lire, vocabulaire, affirmer, classer, confirmer, corriger, retirer, rétablir} ⊆ catalogue(CLI) ∩ catalogue(MCP)`, sans dépendance à un outil d'exécution (RG-G10) ; aucune n'est dans `actions_pilote`. `vocabulaire()` rend la TBox courante (classes, relations avec domaine, codomaine et contraintes, entrées gelées marquées) et les noms refusés ; lecture seule, sans portée (Q-K6). Répondre à une question de promotion ou de contradiction se fait par « choisir une option » (action du pilote, RG-25.12) ; déclarer un projet et son environnement est un réglage du pilote (RG-25.12 amendée, [CONFLIT-30]) ; modifier ou retirer une entrée de la TBox aussi (RG-35.8).

**RG-35.8 : TBox de départ, gelée, et versions** `@Invariant` [ARB-K], [AMB-41]
- **Réf AC :** [US-35/AC-35.5], [US-35/AC-35.6]
- **Expression formelle :** `TBox = (classes, relations, contraintes, version)` avec `relation = (nom, domaine, codomaine)` et `contraintes ⊆ {une_seule_valeur(r), disjointes(C1, C2)}`. **Une seule TBox pour l'installation, sans clé d'environnement ni de projet** [Q-K6] : elle ne porte que des définitions de types `(nom, sorte, domaine, codomaine, contraintes)`, jamais un fait de l'ABox (énoncé, clé, exemple). **TBox de départ** (version 1, présente dès l'installation) : classes `constat, décision, piège, convention, fichier/composant, session`, **sans contrainte `disjointes`** de départ (une étiquette `piège` sur un fichier n'est pas une contradiction ; le motif (c) ne vient que de contraintes promues) ; relations `a_classe (fichier/composant ou session → nom de classe)`, `concerne (connaissance → fichier/composant)`, `contredit (connaissance → connaissance)`, `confirme (connaissance → connaissance)`, `dérivé_de (connaissance → connaissance)`, `provenance (attestation → session, une_seule_valeur)` ; arêtes du socle décrites : `bloque (élément → élément)`, `partie_de (élément → élément, une_seule_valeur)`. Les entrées de départ et celles du socle sont **gelées** en V1 : ni retirées, ni modifiées. Toute modification crée la version `n+1` (date, auteur = pilote, différence) ; les versions passées restent consultables ; `version` croît strictement. La TBox change par une promotion acceptée (RG-35.10) ou par une action du pilote [Q-M3] : **modifier** une entrée non gelée (domaine, codomaine, contraintes) ou la **retirer** (le nom passe dans les noms refusés, plus jamais proposé). **Effet sur l'ABox : aucune réécriture.** Tout est dérivé de la TBox courante : les connaissances et arêtes qui emploient un nom retiré, ou qui sortent du nouveau domaine ou codomaine, deviennent « non typées » (RG-35.9) ; les contradictions sont recalculées (RG-35.11) : une question devenue sans objet est « levée par le pilote » (RG-35.12), les nouvelles sont groupées sous le parent de la version `n+1`. Les paires déclarées compatibles restent compatibles.
- **Cas d'erreur :** tentative de retirer ou de modifier une entrée gelée → refus explicite ; domaine ou codomaine inconnu de la TBox → refus explicite, TBox inchangée.

**RG-35.9 : Non typé, dérivé, jamais bloquant** `@Invariant` [ARB-K]
- **Réf AC :** [US-35/AC-35.5]
- **Expression formelle :** `non_typée(k, T) ⇔ ∃ c ∈ classes(k) : c ∉ classes(T) ∨ ∃ arête a de k : nom(a) ∉ relations(T) ∨ (nom(a) ∈ relations(T) ∧ (classes(de(a)) ∩ domaine = ∅ ∨ classes(vers(a)) ∩ codomaine = ∅))` [Q-K5]. Valeur **dérivée** de la TBox courante, jamais stockée : une promotion acceptée rend typées, sans réécriture, les connaissances qui employaient le nom. `affirmer` et `classer` ne sont jamais refusés pour une raison de typage ; `a_classe(i, C)` avec `C ∉ classes(T)` rend `i` non typé.

**RG-35.10 : Proposer une promotion** `@Property` [ARB-K]
- **Réf AC :** [US-35/AC-35.6]
- **État externe requis :** connaissances et arêtes actives de la portée, TBox courante, noms refusés, questions ouvertes.
- **Simulateur nécessaire :** sessions simulées qui affirment avec des noms hors TBox ; pilote simulé qui répond.
- **Expression formelle :** `candidat(n) ⇔ n ∉ T ∧ n ∉ refusés ∧ ∃ portée P : |{ auteur(att) : att attestation active, dans P, d'une connaissance ou arête employant n ; auteur vérifié ou utilisateur }| ≥ N_promo` (auteurs distincts, RG-35.3, **comptés dans une portée**, puisqu'aucun fait ne traverse les portées, [AMB-42]) ; `candidat(n) ∧ aucune question ouverte pour n → une question « ajouter n au vocabulaire ? »` (élément `décision en attente`, créateur = socle, destinataire = pilote ; **au plus une question ouverte par nom, toutes portées confondues**, puisque la TBox est unique ; RG-13.7). La question ne stocke que la définition proposée `(nom, sorte, domaine, codomaine, contraintes)` [Q-K6] : le domaine et le codomaine observés (classes les plus fréquentes des extrémités) et `une_seule_valeur` si aucun sujet n'a jamais eu deux valeurs distinctes (RG-35.11 b). **Exemples [Q-M1]** : calculés à l'affichage depuis l'ABox des portées de l'environnement où le pilote consulte la question ; jamais stockés dans la question, la TBox ni sa trace ; aucun exemple si aucune portée de cet environnement n'emploie `n`. Options : **accepter** (domaine, codomaine et contraintes modifiables) → TBox `n+1` ; **refuser** → `n ∈ refusés`, plus jamais proposé ; laisser ouverte. Si plus aucune portée n'atteint le seuil avant la réponse (connaissances retirées), la question devient « sans objet » et est retirée, avec trace. La version `n+1` ne garde que la définition acceptée.
- **Cas d'erreur :** acceptation avec un domaine ou un codomaine inconnu de la TBox → refus explicite, question ouverte.

**RG-35.11 : Contradictions, fonction de l'ABox et de la TBox** `@Invariant` [ARB-K]
- **Réf AC :** [US-35/AC-35.7]
- **Expression formelle :** sur les connaissances et arêtes **actives** d'une portée, `contradictions(A, T)` est l'ensemble des paires non ordonnées `{x, y}` avec un motif : (a) `contredit(x, y)` ; (b) `une_seule_valeur(r) ∈ T ∧ r(s, v1) ∧ r(s, v2) ∧ valeur(v1) ≠ valeur(v2)` (la paire est celle des deux arêtes), avec `valeur(v)` = clé pour un individu à clé, énoncé normalisé (minuscules, espaces réduits) sinon : deux arêtes de même valeur sont un **accord**, valent confirmation l'une de l'autre et ne forment jamais une contradiction ; (c) `disjointes(C1, C2) ∈ T ∧ a_classe(i, C1) ∧ a_classe(i, C2)` actives sur un même individu à clé (la paire est celle des deux arêtes `a_classe` ; la classe de clé n'entre pas dans le motif). Moins les paires que le pilote a déclarées compatibles pour ce motif. Fonction pure : mêmes entrées, même ensemble, indépendant de l'ordre d'arrivée. Aucun raisonnement au-delà de ces trois motifs (pas d'inférence, pas de raisonneur).

**RG-35.12 : Contradiction → une question** `@Property` [ARB-K], [CONFLIT-31]
- **Réf AC :** [US-35/AC-35.7], edges « affirmations simultanées », « contrainte ajoutée sur des données existantes »
- **État externe requis :** questions ouvertes, contradictions courantes.
- **Simulateur nécessaire :** sessions concurrentes qui affirment et retirent ; changement de TBox ; pilote simulé.
- **Expression formelle :** `∀ c ∈ contradictions : exactement une question ouverte de clé (paire, motif)` (RG-13.7) ; les contradictions nées d'une même version de TBox sont groupées sous un parent (`partie_de`, profondeur 1, RG-19.7). `contredite(k) ⇔ k ∈ une paire d'une question ouverte` (dérivé, montré à toute lecture). Options : **garder x** (y retiré, connaissance ou arête, auteur = pilote), **garder y**, **les deux tiennent** (paire déclarée compatible pour ce motif, plus jamais reproposée), laisser ouverte. Si la contradiction disparaît sans le pilote (l'un des deux retiré ou corrigé par une session), la question devient **« levée par <auteur> »** : retirée, alerte, jamais « tranchée ». Une contradiction qui disparaît par un changement de TBox (RG-35.8) donne « levée par le pilote ».
- **Cas d'erreur :** réponse à une question déjà levée → refus « contradiction levée », rien n'est retiré.

**RG-35.13 : Fraîcheur liée au code, dérivée** `@Property` [ARB-K], [Q-K2]
- **Réf AC :** [US-35/AC-35.8], edges « révision disparue », « dépôt entier »
- **État externe requis :** empreintes retenues par les attestations ; contenu des fichiers vu par le lecteur.
- **Simulateur nécessaire :** dépôt simulé (commits, squash, réécriture d'historique, branche supprimée, modifications non commitées).
- **Expression formelle :** `att(k)` = attestation la plus récente de k ; `chemins(k) = { chemin(x) : concerne(k, x) actif, x fichier/composant, chemin(x) non vide }`. Pour un lecteur `L` : `à_revérifier(k, L) ⇔ chemins(k) ≠ ∅ ∧ ∃ p ∈ chemins(k) : empreintes(att(k))(p) manquante ∨ empreintes(att(k))(p) = absent ∨ empreintes(att(k))(p) ≠ empreinte(p, L)` (RG-35.3 ; un dossier change si un fichier sous lui change) ; `empreinte(p, L) = absent` (chemin supprimé ou renommé) ⇒ à revérifier. `empreinte(p, L)` se lit **dans le dépôt de p** : copie de travail du lecteur, modifications non commitées comprises, si c'est une session lancée sur ce dépôt ; tête de la branche par défaut du clone local sinon [Q-K2]. Ne dépend d'aucun commit : squash, branche supprimée, historique réécrit ou copie rendue n'y changent rien tant que le contenu est le même ; la révision de l'attestation n'est qu'informative. Jamais stockée ; jamais « à jour » quand elle n'est pas calculable. Une connaissance sans chemin (dépôt entier, convention) n'est jamais rendue « à revérifier » par le code.
- **Cas d'erreur :** dépôt illisible → `à revérifier`, avec la raison.

**RG-35.14 : Confirmer, corriger** `@Property` [ARB-K], [Q-K3]
- **Réf AC :** [US-35/AC-35.8]
- **État externe requis :** révision du lecteur, connaissances existantes.
- **Simulateur nécessaire :** dépôt simulé + sessions.
- **Expression formelle :** `confirmer(k)` ajoute une attestation, avec les empreintes courantes de `chemins(k)` vues par l'auteur (RG-35.3) ⇒ `att(k)` avance et `à_revérifier` est recalculé. `corriger(k, énoncé')` = en une écriture : `affirmer(k')` avec `dérivé_de(k', k)` (mêmes classes et `concerne` par défaut) ∧ `retirer(k)`, auteur tracé ; aucune question au pilote (seules deux connaissances **actives** qui se contredisent en produisent une). `confirmée(k) ⇔ attestations de k par au moins deux auteurs distincts` (dérivé). La relation `confirme(k2, k1)` (un constat indépendant qui en appuie un autre) reste une arête ordinaire.
Une session qui corrige une connaissance portant une attestation de l'utilisateur déclenche une **alerte au pilote** [Q-M4] (RG-35.15).
- **Cas d'erreur :** confirmer ou corriger une connaissance retirée → refus « retirée » ; confirmer une connaissance dont un chemin concerné est absent chez l'auteur → refus « chemin absent », renvoi vers `corriger`.

**RG-35.15 : Retirer, rétablir, jamais effacer** `@Invariant` [ARB-K], RG-G7
- **Réf AC :** [US-35/AC-35.9]
- **Expression formelle :** `retirer(k)` : `statut_stocké(k) = supprimé`, auteur et date tracés, arêtes et attestations conservées ; `rétablir(k)` le remet `actif`, tracé. Tout auteur de la portée peut retirer ou rétablir (agents semi-fiables : trace, pas permission) ; quand une session retire une connaissance ou une arête portant une attestation de l'utilisateur, le pilote reçoit une **alerte** [Q-M4]. Aucune action n'efface physiquement une connaissance ; l'export intégral (AC-1.3) les comprend toutes.

**RG-35.16 : Doublons et recherche par le sens** `[hors V1]` (après la V1, [ARB-K])
- Doublons détectés et fusion proposée au pilote (connaissance fusionnée = retirée avec `dérivé_de` vers la survivante, arêtes reportées) ; recherche par plongements en plus du plein texte. Spécifiées quand elles entreront dans le périmètre.

#### Matrice de cas — US-35

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Constat partagé entre audits | Nominal | session 4 affirme `constat` concerne `src/auth.rs` ; session 12 cherche « authentification » | même projet | session 12 trouve le constat, provenance vérifiée, révision de la session 4 | RG-35.4, RG-35.6 |
| 2 | Convention du pilote | Nominal | pilote affirme `convention` concerne dépôt entier | — | trouvée par toute session du projet ; jamais « à revérifier » | RG-35.4, RG-35.13 |
| 3 | Recherche d'un autre projet | Erreur | chercher(projet B) depuis une session du projet A | — | refus (session lancée bornée à sa portée) | RG-35.6, RG-26.7 |
| 4 | Recherche sans portée en CLI | Erreur | `chercher` sans projet | 2 projets | refus avec la liste des projets | RG-35.6 |
| 5 | Classe hors TBox | Edge | affirmer classes = {`dette`} | `dette` ∉ T | acceptée, « non typée » | RG-35.9 |
| 6 | Promotion proposée | Nominal | 3e auteur distinct emploie `dette` | N_promo = 3 | une question « ajouter dette ? » avec exemples | RG-35.10 |
| 7 | Promotion acceptée | Nominal | pilote accepte `dette` | TBox v1 | TBox v2 ; les connaissances `dette` deviennent typées sans réécriture | RG-35.8, RG-35.9 |
| 8 | Promotion refusée | Edge | pilote refuse ; 10e usage ensuite | — | jamais reproposée | RG-35.10 |
| 9 | `contredit` explicite | Nominal | session affirme `contredit(k2, k1)` | k1, k2 actifs | une question ; k1, k2 « contredites » à la lecture | RG-35.11, RG-35.12 |
| 10 | Relation à une seule valeur violée | Edge | `version_min(k_s, k_a)` puis `version_min(k_s, k_b)`, énoncés de k_a « 1.2 », de k_b « 1.4 » | `une_seule_valeur(version_min)` | une question | RG-35.11 |
| 11 | Affirmations simultanées contraires | Edge | deux sessions, même instant | — | une seule question | RG-35.12 |
| 12 | Contrainte ajoutée sur l'existant | Edge | promotion avec `une_seule_valeur` | 7 paires déjà en violation | une question parente, 7 enfants | RG-35.12 |
| 13 | Contradiction levée par une session | Edge | session corrige k2 | question ouverte (k1, k2) | question « levée par session », alerte, jamais « tranchée » | RG-35.12, RG-35.14 |
| 14 | « Les deux tiennent » | Nominal | pilote choisit | question (k1, k2, a) | paire compatible, plus de question pour ce motif | RG-35.11, RG-35.12 |
| 15 | Fichier modifié | Nominal | lecture | contenu de `src/auth.rs` différent de l'empreinte de att(k) | « à revérifier » | RG-35.13 |
| 16 | Confirmation | Nominal | session confirme k | k à revérifier | attestation ajoutée, k à jour, « confirmée » si 2e auteur | RG-35.14 |
| 17 | Révision disparue | Edge | lecture | révision de att(k) introuvable (squash, branche supprimée), contenu de `src/auth.rs` inchangé | « à jour » (empreintes égales) | RG-35.13 |
| 18 | Retrait puis rétablissement | Nominal | retirer(k), rétablir(k) | — | k consultable, trace des deux | RG-35.15 |
| 19 | Arête entre deux projets | Erreur | `concerne(k, x)` x d'un autre projet | — | refus, rien d'écrit | RG-35.2, RG-35.4 |
| 20 | Session non lancée par OpenArbitre | Edge | affirmer par MCP sans identité | — | acceptée, « provenance non vérifiée », révision déclarée marquée | RG-35.3 |
| 21 | Retirer une classe de départ | Erreur | modification de TBox | `constat` | refus (gelée) | RG-35.8 |
| 22 | `bloque` vers une connaissance | Erreur | arête `bloque(geste, k)` | — | refus | RG-35.1 |
| 23 | Individu à deux classes disjointes | Edge | `classer(src/db, déprécié)` par une session, `classer(src/db, maintenu)` par une autre | `disjointes(déprécié, maintenu)` promue | une question (motif c) sur les deux arêtes `a_classe` ; « garder déprécié » retire l'arête `maintenu` | RG-35.5, RG-35.11, RG-35.12 |
| 24 | Étiquette sur un fichier | Nominal | `classer(src/migrations, piège)` | TBox de départ | aucune question | RG-35.8, RG-35.11 |
| 25 | Même valeur affirmée deux fois | Edge | deux sessions : `version_min(k_s, k_1)`, `version_min(k_s, k_2)`, énoncés « 1.4 » et « 1.4 » | `une_seule_valeur(version_min)` | valeurs égales : aucune question (accord) | RG-35.11 |
| 26 | Modifications non commitées | Edge | session affirme sur `src/a.rs` modifié non commité ; lecture par une sœur à la même tête, sans la modification | — | « à revérifier » pour la sœur, « à jour » pour l'auteur | RG-35.3, RG-35.13 |
| 27 | Chemin supprimé | Edge | lecture puis `confirmer(k)` | `src/auth.rs` absent chez le lecteur | « à revérifier » ; confirmer refusé « chemin absent » | RG-35.13, RG-35.14 |
| 28 | Promotion sans fuite | Nominal | `dette` atteint N_promo dans un projet employeur ; pilote ouvre la question depuis l'environnement personnel | — | définition seule, aucun exemple ; acceptée → TBox v n+1 sans énoncé | RG-35.8, RG-35.10 |
| 29 | Même nom dans deux portées | Edge | `dette` atteint N_promo dans P1 puis dans P2 | question ouverte pour `dette` | toujours une seule question | RG-35.10 |
| 30 | Entrée promue retirée | Nominal | pilote retire `dépend_de` | 7 questions (motif b) ouvertes | TBox n+1 ; arêtes `dépend_de` non typées ; 7 questions « levées par le pilote » ; `dépend_de` refusé | RG-35.8, RG-35.12 |
| 31 | Retirer une entrée gelée | Erreur | pilote retire `concerne` | — | refus (gelée) | RG-35.8 |
| 32 | Session corrige une convention du pilote | Edge | session corrige k, attestée par l'utilisateur | — | k retirée, k' dérivée, alerte au pilote | RG-35.14, RG-35.15 |
| 33 | Lire le vocabulaire | Nominal | session lancée : `vocabulaire()` | `dette` refusé | TBox courante et `dette` dans les refusés | RG-35.7 |

### SPEC-US-21 : Voir dans ma pile ce que mes agents attendent de moi, quel que soit leur outil
**Réf :** US-21, RG-G10, RG-G11 ; arbitrage QD-2 [ARB-12]. Modèle formel : `formal/geste.puml`. **Périmètre : V1.**

#### Règles métier formalisées

**RG-21.1 : Un geste est un élément du socle** `@Invariant`
- **Réf AC :** [US-21/AC-21.1]
- **Expression formelle :** `∀ geste g : g est un élément (RG-19.1) ∧ créateur(g) = agents ∧ origine(g) ∋ (outil d'exécution, session, chantier)`. « à autoriser » et « à la main » → type `geste` ; « décision » → `décision en attente` [AMB-26].

**RG-21.2 : Aucune dépendance à un outil d'agents** `@Invariant` [ARB-12 QD-2]
- **Réf AC :** [US-21/AC-21.2], RG-G10
- **Expression formelle :** `le module agents est complet avec sources_agents = {dépôt par CLI/MCP}` (sans Claude Code) ; `|sources_agents prises en charge| ≥ 2` dès la première story. Le dépôt par CLI/MCP passe par les surfaces du socle (RG-3.1, RG-4.1). Pour un outil sans lanceur, les règles qui exigent le lancement sont surveillées (RG-26.5).

**RG-21.3 : Intitulé en clair** `@Invariant`
- **Réf AC :** [US-21/AC-21.3]
- **Expression formelle :** `intitulé(g)` tient sur une ligne et n'est pas réduit à des identifiants (critère décidable : [À DÉFINIR] au cycle de US-21, par ex. « pas seulement `#\d+`, codes et nombres »). Le dépôt et l'objet sont portés par le champ typé `objets(g)` (RG-22.7) et affichés à côté de l'intitulé ; leur exactitude n'est pas décidable par l'outil [AMB-30].
- **Cas d'erreur :** intitulé réduit à un identifiant (ex. « #1094 ») → geste refusé et rendu à la session.

**RG-21.4 : Ce que le geste débloque, et qui l'attend** `@Invariant`
- **Réf AC :** [US-21/AC-21.4]
- **Expression formelle :** `∀ geste affiché : débloque(g)` (RG-19.4) `∧ session(g)` exposés.

**RG-21.5 : Compte rendu sans bruit** `@Invariant`
- **Réf AC :** [US-21/AC-21.5], douleur 3
- **Expression formelle :** `rendre_compte(s, points)` ajoute `|{ p ∈ points : reste(p) ∨ bloque(p) }|` éléments, un par point ; `rendre_compte(s, ∅ restant) → +0`. Rejouer le même compte rendu n'ajoute rien : identifiant déterministe par **(chantier, point)**, stable à la reprise d'une session sous un nouvel identifiant (RG-27.2). Identité d'un point : la clé fournie par la session, sinon le condensé de son intitulé normalisé ; deux sessions d'un même chantier qui rendent le même point sans clé sont donc fusionnées (N-13).

**RG-21.6 : Questions de cadrage en un lot** `@Invariant`
- **Réf AC :** [US-21/AC-21.6], douleur 5
- **Expression formelle :** les questions rendues par une session en fin de phase forment un lot unique `L(chantier, phase)`, élément parent de ses questions (RG-19.7), présenté comme une unité ; une question posée en direct par un agent reste isolée.

**RG-21.7 : Un geste fait quitte la pile dans la minute** `@Property`
- **Réf AC :** [US-21/AC-21.7], RG-6.2
- **Simulateur nécessaire :** horloge + source d'agents simulée.
- **Expression formelle :** `statut(g) := fait à t → g ∉ pile active à t + 60 s ∧ g ∈ historique`.

**RG-21.8 : Session introuvable** `@Property`
- **Réf AC :** [US-21] edge « session n'existe plus »
- **État externe requis :** sessions connues de l'outil d'exécution (RG-26.1).
- **Simulateur nécessaire :** outil d'exécution simulé (sessions qui disparaissent).
- **Expression formelle :** `session(g) introuvable → g conservé ∧ alerte « session introuvable »` ; une réponse donnée alors reste en alerte « réponse non délivrée » jusqu'à rattachement (RG-27.2) ; jamais de suppression silencieuse (RG-G7).

**RG-21.9 : Geste sans forme reconnue** `@Invariant`
- **Réf AC :** [US-21] edge « sans forme reconnue »
- **Expression formelle :** `forme(g) ∉ {à autoriser, à la main, décision} → refusé` ; le refus reste visible au pilote dans la liste des alertes (« refusé : raison »), hors de la pile, et est rendu à la session quand l'outil d'exécution offre un canal retour. Vaut pour tout refus à l'entrée (RG-21.3, RG-22.x, RG-24.x, RG-25.2).

**RG-21.10 : Identité du déposant** `@Invariant` [ARB-DA 1], [MANQUE-10]
- **Réf AC :** [US-21/AC-21.1], [US-26/AC-26.5]
- **Expression formelle :** une session lancée par OpenArbitre reçoit au lancement une identité de session propre ; `dépôt portant cette identité → session(g) vérifiée` ; tout autre dépôt → `g` marqué « déposant non vérifié », affiché comme tel, y compris sur l'écran du go. Un déposant non vérifié est **accepté** pour les trois formes : son « à autoriser » peut être exécuté, toujours après le go du pilote (RG-25.13) ; sans chantier connu, il nomme son dépôt et sa **copie de travail** (chemin absolu), affichée sur l'écran du go et soumise aux mêmes contrôles que celle d'une session (RG-25.2) ; la révision est la tête de cette copie. Un dépôt au nom d'une autre session lancée → refus (erreur de routage).

#### Matrice de cas — US-21

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Trois sessions, deux attentes | Nominal | comptes rendus | — | deux lignes, objet et débloque ; rien pour la troisième | RG-21.4, RG-21.5 |
| 2 | Sans Claude Code | Nominal | geste déposé en CLI | Claude Code absent | geste dans la pile, « déposant non vérifié » si session non lancée | RG-21.2, RG-21.10 |
| 3 | Intitulé « PR #33 » | Erreur | — | — | refusé, alerte, rendu à la session | RG-21.3, RG-21.9 |
| 4 | Compte rendu rejoué après reprise | Edge | même rapport ×2, nouvel id de session | — | aucun doublon | RG-21.5 |
| 5 | Lot de cadrage | Nominal | 4 questions fin de phase | — | un lot parent, une unité | RG-21.6 |
| 6 | Session disparue | Edge | — | geste actif | alerte, conservé | RG-21.8 |
| 7 | Forme inconnue | Erreur | forme absente | — | refusé, visible en alerte | RG-21.9 |
| 8 | Dépôt au nom d'une autre session | Erreur | identité de s1 utilisée par s2 | sessions lancées | refus | RG-21.10 |

### SPEC-US-22 : Des gestes de trois formes, sans remplissage
**Réf :** US-22, RG-G11, RG-G12 ; fiche de la bande §5. **Périmètre : V1.**

#### Règles métier formalisées

**RG-22.1 : Forme « à autoriser »** `@Invariant` [ARB-DA 5]
- **Réf AC :** [US-22/AC-22.1]
- **Expression formelle :** `forme(g) = à autoriser ⇒ commande(g) non vide ∧ portée_exécution(g) ∈ {brouillon, préproduction, fusion, production} ∧ cible(g) déclarée` ; portée absente → `production` ; cible absente → le dépôt du geste. `portée = fusion ⇒ sorte(principal(g)) = revue de code` (N-15). `portée ∈ {brouillon, préproduction} ⇒ commande(g) ∈ opérations_engageantes` (réglage du pilote, RG-25.12) ; sinon refus, rendu à un agent (douleur 10). `critique(cible(g)) ⇒ portée = production`, avec `critique(c) ⇔ c ∈ cibles_critiques` (réglage du pilote ; un sous-ensemble de la production).
- **Cas d'erreur :** commande vide → refus ; portée inconnue → refus (jamais rabattue sur une portée plus faible) ; brouillon hors opérations engageantes → refus ; cible critique avec portée ≠ production → refus ; portée fusion dont l'objet principal n'est pas une revue → refus. La véracité de la portée et de la cible n'est pas vérifiée ([AMB-30], [AMB-38]).

**RG-22.2 : Forme « à la main »** `@Invariant`
- **Réf AC :** [US-22/AC-22.2], edges « une étape ou plus de quatre », « adresse en http »
- **Expression formelle :** `forme(g) = à la main ⇒ 2 ≤ |étapes(g)| ≤ 4 ∧ adresse(g) présente` ; adresse non conforme à RG-22.6 → geste affiché sans adresse, avec alerte. Action hors web : [AMB-27].
- **Cas d'erreur :** `|étapes| < 2 ∨ > 4` → refusé et signalé à la session productrice.

**RG-22.3 : Forme « décision »** `@Invariant`
- **Réf AC :** [US-22/AC-22.3]
- **Expression formelle :** `forme(g) = décision ⇒ question non vide ∧ |options| ≥ 2 ∧ lettres(options) distinctes, consécutives depuis a`.

**RG-22.4 : Rien que ce qui sert à agir** `@Invariant`
- **Réf AC :** [US-22/AC-22.4], douleur 14
- **Expression formelle :** `contenu_affiché(g) ⊆ { commande | étapes | question + options, portée_exécution, cible, objets (RG-22.7), catégorie (RG-24.3), une ligne « débloque », adresse }` ; aucun champ libre de justification ou d'interprétation n'existe dans la forme d'un geste.

**RG-22.5 : Commande courte** `@Invariant`
- **Réf AC :** [US-22/AC-22.5], douleur 17
- **Expression formelle :** `forme(g) = à autoriser ⇒ commande(g) tient sur une ligne ∧ |commande(g)| ≤ L_max`. Proposition : `L_max = 200` caractères [À DÉFINIR] au cycle de US-22. Un script remplaçant une commande longue est couvert par l'empreinte (RG-25.2).
- **Cas d'erreur :** commande trop longue ou multiligne → geste refusé, la session doit la remplacer par un script court validé dans le dépôt (la révision signée le fixe, RG-25.2).

**RG-22.6 : Adresse stricte et texte propre** `@Invariant`
- **Réf AC :** [US-22/AC-22.6]
- **Expression formelle :** `adresse valide ⇔ schéma = https ∧ hôte = nom de domaine valide ∧ sans identifiants ni port inattendu ∧ sans caractère de contrôle ni espace` ; `∀ texte affiché : caractères de contrôle retirés`, sauf la commande d'un geste « à autoriser », jamais retouchée : un caractère de contrôle la fait refuser [CONFLIT-20].

**RG-22.7 : Objets typés** `@Invariant` [ARB-DA], F-7
- **Réf AC :** [US-22/AC-22.7], [US-23/AC-23.1], [US-25/AC-25.5]
- **Expression formelle :** `objets(g) = [(sorte, localisateur, version_vue?)]`, le premier étant l'**objet principal** ; `sorte ∈ sortes_lisibles ∪ {autre}` où `sortes_lisibles` = sortes qu'une source branchée sait lire (V1 : revue de code, exécution de chaîne d'intégration). `vérifiable(g) ⇔ objets(g) ≠ [] ∧ sorte(principal(g)) ∈ sortes_lisibles`. Obligatoire pour « à autoriser » de portée fusion ou production, et pour toute approbation (RG-25.5).
- **Cas d'erreur :** localisateur mal formé pour sa sorte → refus ; « à autoriser » fusion ou production sans objet principal → refus.

#### Matrice de cas — US-22

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Secret dans une console | Nominal | adresse https + 3 étapes | — | accepté | RG-22.2 |
| 2 | Autoriser sans commande | Erreur | commande vide | — | refusé | RG-22.1 |
| 3 | Portée absente | Edge | commande, pas de portée | — | portée = production | RG-22.1 |
| 4 | Une seule étape | Erreur | 1 étape | — | refusé, signalé à la session | RG-22.2 |
| 5 | Adresse en http | Edge | http://… | — | affiché sans adresse + alerte | RG-22.2, RG-22.6 |
| 6 | Décision à une option | Erreur | 1 option | — | refusé | RG-22.3 |
| 7 | Commande de 600 caractères | Erreur | — | — | refusé, script demandé | RG-22.5 |
| 8 | Caractère de contrôle dans l'intitulé | Edge | ESC dans le texte | — | retiré à l'affichage | RG-22.6 |
| 9 | Caractère de contrôle dans une commande | Erreur | — | — | geste refusé (CONFLIT-20) | RG-22.6 |
| 10 | Go brouillon « fermer la PR » | Erreur | portée brouillon | hors opérations engageantes | refusé, rendu à un agent | RG-22.1 |
| 11 | Cible critique en préproduction | Erreur | — | cible ∈ cibles_critiques | refusé | RG-22.1 |
| 12 | Fusion sans objet | Erreur | `gh pr merge 36`, objets vides | — | refusé | RG-22.7 |
| 13 | « Fermer la PR » déclaré fusion | Erreur | `gh pr close 36`, portée fusion, principal = exécution de CI | — | refusé (principal d'une fusion = revue) | RG-22.1 |

### SPEC-US-23 : Une pile juste, rapprochée de la réalité
**Réf :** US-23, RG-G7, RG-G12 ; fiche §5 « lecture périmée jamais rassurante ». **Périmètre : V1.**

#### Règles métier formalisées

**RG-23.1 : Rapprochement par la source** `@Property`
- **Réf AC :** [US-23/AC-23.1], douleur 6
- **État externe requis :** état des objets dans les outils de référence (forge, chaîne d'intégration).
- **Simulateur nécessaire :** outils de référence simulés (objets faits, non faits, illisibles, injoignables) + horloge + compteur d'appels.
- **Expression formelle :** `∀ g vérifiable : principal(g)` est relu par sa source au plus tous les `A_source(s)`, dans un budget d'appels par source ; `fait_selon_outil(principal(g)) → statut(g) = fait (auteur = source) ∧ g ∉ affichage` ; une lecture plus vieille que `A_source` rend `g` `inconnu` (RG-19.10). Aucun affichage n'attend un rapprochement ; avant d'accepter une action du pilote sur `g`, la machine exécutante relit `principal(g)` (RG-25.10). `forme(g) = à autoriser ∧ fait par la source ∧ aucune prise de g par l'exécuteur → alerte « fait hors exécuteur »` (traçabilité, N-20) ; une lecture reçue pendant `En exécution` est différée jusqu'à l'issue (RG-25.4), sans cette alerte.

**RG-23.2 : Une seule question « déjà fait ? »** `@Invariant`
- **Réf AC :** [US-23/AC-23.2]
- **Expression formelle :** `N = { g actif adressé au pilote : ¬vérifiable(g) ∧ candidat(g) }` ; `N ≠ ∅ → exactement une question « déjà fait ? » ouverte, portant sur N entier` ; jamais une question par geste. `[après synchro]` : une seule, quel que soit le nombre d'appareils (règle d'AMB-22). `candidat` : [AMB-28]. Répondre est une action du pilote (RG-25.12).

**RG-23.3 : Objet clos purgé** `@Invariant`
- **Réf AC :** [US-23/AC-23.3], douleur 7
- **Expression formelle :** `clos(o) → ∀ g actif avec o ∈ objets(g), o ≠ principal(g) : g signalé` ; `principal(g) clos → statut(g) = fait` (RG-23.1), donc jamais geste courant ni en tête.

**RG-23.4 : « Fait » du pilote = fait** `@Invariant`
- **Réf AC :** [US-23/AC-23.4], douleur 8
- **Expression formelle :** `forme(g) = à la main ∧ pilote déclare fait → statut(g) = fait immédiatement`, sans réserve affichée ni contre-vérification.

**RG-23.5 : Âge de lecture toujours visible** `@Invariant`
- **Réf AC :** [US-23/AC-23.5], fiche §5
- **Expression formelle :** `∀ affichage de la pile : âge de la plus ancienne lecture de source affiché` ; `pile = ∅ ∧ ∃ source s : âge(s) > A_source(s) → « non à jour »`, jamais « rien à faire ». L'âge est une information : il ne motive aucun refus sur l'appareil qui affiche (RG-25.10).

**RG-23.6 : Outil de référence injoignable** `@Property`
- **Réf AC :** [US-23] edge « injoignable »
- **Simulateur nécessaire :** outil de référence commandable + horloge.
- **Expression formelle :** `injoignable(outil) → gestes concernés affichés ∧ inconnu (RG-19.10) ∧ heure de dernière vérification réussie affichée`.

**RG-23.7 : Geste rouvert** `@Property`
- **Réf AC :** [US-23] edge « rouvert »
- **Simulateur nécessaire :** outil de référence qui rouvre un objet.
- **Expression formelle :** `statut(g) = fait ∧ rouvert_selon_outil(principal(g)) → g actif ∧ alerte`, auteur = source [CONFLIT-21]. Même élément, aucun remplacement.

#### Matrice de cas — US-23

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Matin après des fusions | Nominal | affichage | 8 gestes, 4 objets principaux fusionnés | 4 faits, non affichés ; 2 non vérifiables en une question | RG-23.1, RG-23.2 |
| 2 | Fait à la main | Nominal | « fait » | geste à la main | clos, sans réserve | RG-23.4 |
| 3 | Objet secondaire fusionné | Edge | fusion | geste qui le cite en objet secondaire | signalé | RG-23.3 |
| 4 | Pile vide, lecture vieille | Edge | affichage | âge 5 min > A_source | « non à jour » | RG-23.5 |
| 5 | Forge injoignable | Erreur | affichage | — | gestes affichés, `inconnu` + heure | RG-23.6 |
| 6 | Objet rouvert | Edge | réouverture | geste fait | geste revient + alerte | RG-23.7 |
| 7 | Quota de la forge | Edge | affichage chaque seconde | 50 gestes | appels bornés par le budget, aucun affichage bloqué | RG-23.1 |
| 8 | Question sur deux appareils `[après synchro]` | Edge | synchro | N non vérifiables | une seule question | RG-23.2 |
| 9 | Fusion faite par l'agent lui-même | Edge | revue fusionnée dans la forge | « à autoriser » fusion, jamais exécuté par l'exécuteur | fait, alerte « fait hors exécuteur » | RG-23.1 |

### SPEC-US-24 : Ne recevoir que ce que moi seul peux faire
**Réf :** US-24, RG-G11. **Périmètre : V1.**

#### Règles métier formalisées

**RG-24.1 : Catégories du pilote** `@Invariant`
- **Réf AC :** [US-24/AC-24.1], [US-24/AC-24.2], douleur 10
- **Expression formelle :** `destinataire(g) = pilote ⇒ catégorie(g) ∈ {console tierce, authentification forte, valeur secrète, approbation engageante, décision réelle}`. L'outil vérifie présence et cohérence (RG-24.2), pas la véracité [AMB-30].
- **Cas d'erreur :** catégorie absente ou hors liste → refus avec la raison, geste rendu à une session d'agent (RG-21.9).

**RG-24.2 : Cohérence forme / catégorie** `@Invariant` [DÉRIVÉE]
- **Réf AC :** [US-24/AC-24.1], [US-22]
- **Expression formelle :** `à autoriser ⇒ approbation engageante` (avec la restriction de portée de RG-22.1) ; `décision ⇒ décision réelle` ; `à la main ⇒ catégorie ∈ {console tierce, authentification forte, valeur secrète, approbation engageante}`. Toute autre combinaison est refusée.

**RG-24.3 : Catégorie affichée** `@Invariant`
- **Réf AC :** [US-24/AC-24.3]
- **Expression formelle :** `∀ g adressé au pilote, affiché : catégorie(g) exposée`.

**RG-24.4 : Renvoi à un agent** `@Invariant`
- **Réf AC :** [US-24/AC-24.4]
- **Expression formelle :** `renvoyer(g)` (action du pilote) `→ destinataire(g) = agent ∧ statut_stocké(g) = actif ∧ g ∉ pile du pilote ∧ g conservé`. Pile du pilote = éléments actifs dont il est destinataire [CONFLIT-22]. Le geste renvoyé se ferme par une session de son chantier (RG-20.7) ; il continue de bloquer ses cibles tant qu'il est actif.

**RG-24.5 : Geste mixte scindé** `@Invariant`
- **Réf AC :** [US-24] edge « geste mixte »
- **Expression formelle :** `mixte(g) → g_pilote, g_agent distincts ∧ g_pilote bloque g_agent ∧ seul g_pilote adressé au pilote`.

#### Matrice de cas — US-24

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Mot de passe en console | Nominal | à la main, valeur secrète | — | adressé au pilote, catégorie affichée | RG-24.1, RG-24.3 |
| 2 | Fermer une modification obsolète | Erreur | catégorie absente | — | refusé, rendu à un agent | RG-24.1 |
| 3 | Décision marquée « console tierce » | Erreur | — | — | refusé (incohérence) | RG-24.2 |
| 4 | Renvoi par le pilote | Nominal | renvoyer | geste dans la pile | hors pile du pilote, actif, conservé | RG-24.4 |
| 5 | Geste mixte | Edge | — | — | deux gestes, la part pilote bloque l'autre | RG-24.5 |
| 6 | Geste renvoyé, fait par l'agent | Nominal | « fait » par une session du chantier | destinataire = agent | fait | RG-24.4, RG-20.7 |

### SPEC-US-25 : Autoriser et répondre depuis la vue, sans ambiguïté
**Réf :** US-25, RG-G3, RG-G12 ; fiche §5 ; [ARB-DA 2, 3, 5]. Modèles formels : `formal/geste.puml`, `formal/securite.puml`. **Périmètre : V1** (ordinateur ; téléphone après V1).

#### Règles métier formalisées

**RG-25.1 : Agir depuis la vue** `@Invariant`
- **Réf AC :** [US-25/AC-25.1], douleur 16
- **Expression formelle :** `{ouvrir l'adresse, autoriser, déclarer fait, choisir une option, geste suivant}` sont disponibles depuis la vue du geste dans l'interface, sans recopie de texte. Les actions du pilote parmi elles suivent RG-25.12.

**RG-25.2 : Empreinte de ce qui sera exécuté** `@Invariant` [ARB-DA], F-2, N-11
- **Réf AC :** [US-25/AC-25.2], fiche §5
- **Expression formelle :** `empreinte(g) = H(commande, portée_exécution, cible, dépôt, copie, révision, répertoire relatif, version_vue(principal(g)))`, où `copie` est la copie de travail de la session (ou celle que nomme un déposant non vérifié, RG-21.10) et `révision` est **figée au dépôt du geste** : la tête de `copie` à cet instant. L'exécuteur lance **dans la copie de travail de la session** (Q6 (b)), fichiers ignorés compris (`.env`, `node_modules`, caches), après avoir vérifié juste avant le lancement que sa tête vaut `révision` et que les fichiers suivis n'y sont pas modifiés. Le contenu de tout fichier suivi, scripts compris, est donc celui de la révision ; un fichier ignoré modifié entre le go et l'exécution relève du risque résiduel assumé. Tête déplacée ou fichier suivi modifié → autorisation caduque. Une commande qui donne un chemin explicite vers un exécutable hors du dépôt → refus ; un exécutable résolu par le `PATH` (`gh`, `kubectl`) est permis. Le pilote voit l'empreinte ; `exécuter(g) ⇒ empreinte vérifiée dans copie, juste avant le lancement (tête = révision ∧ fichiers suivis non modifiés) = empreinte signée`.
  - **Dépôt :** `dépôt(g) refusé ⇐ copie absente ∨ fichiers suivis modifiés dans copie ∨ révision déclarée ≠ tête(copie)` ; refus à l'entrée, rendu à la session (RG-21.9). Aucun geste voué à l'échec n'est présenté au pilote (N3-3).
  - **Révision dépassée :** au go ou à la prise, `tête(copie) ≠ révision ∨ fichier suivi modifié` → refus « révision dépassée », autorisation caduque, `g` Jouable, session avertie (RG-25.6). La session **redépose** `g` depuis sa nouvelle tête (`révision` refigée, mêmes contrôles qu'au dépôt) ; le pilote redonne un go sur la nouvelle empreinte. Jamais de refigeage automatique (réponse Q1, itération 3).
- **Cas d'erreur :** commande, portée, cible, révision ou version de l'objet modifiées après l'autorisation → autorisation caduque, geste repasse à autoriser ; révision introuvable dans le dépôt → refus ; chemin explicite hors du dépôt → refus ; copie absente au go ou à la prise → refus, autorisation caduque.

**RG-25.3 : Portée production** `@Invariant`
- **Réf AC :** [US-25/AC-25.3], fiche §5
- **Expression formelle :** `portée_exécution(g) = production ⇒ confirmation complète dans l'interface (action dédiée, objet nommé, commande complète affichée, aucun raccourci) ∧ t_réception(go) − t_dernière_modification(g) ≥ 30 s`, les deux instants mesurés par l'horloge de la machine exécutante.
- **Cas d'erreur :** raccourci → refus explicite ; geste modifié il y a moins de 30 s → refus explicite avec le temps restant. La fenêtre de présence dispense de la preuve biométrique, jamais de cet écran de confirmation (N-14). L'écran indique si `révision` est sur la branche protégée du dépôt (sinon : « révision d'une branche de travail ») ; c'est une information, jamais un refus (N3-10).

**RG-25.4 : Exécution exclusive, consommation, retrait** `@Property` [ARB-DA 5], F-3, N-4
- **Réf AC :** [US-25/AC-25.4], [US-25/AC-25.11], douleur 11
- **État externe requis :** demandes d'exécution concurrentes, processus qui meurent ou survivent à l'exécuteur, horloge.
- **Simulateur nécessaire :** exécuteur commandable (réussite, échec, blocage, arrêt brutal de l'exécuteur avec commande survivante) + plusieurs sessions du chantier + horloge.
- **Expression formelle :**
  - **Qui :** toute session du chantier de `g`, ou le pilote, peut demander l'exécution ; pour un geste sans chantier (déposant non vérifié), toute demande qui cite `g`, ou le pilote. Seul l'exécuteur de la machine exécutante (RG-26.6) l'exécute, sans nouvelle autorisation tant que l'empreinte est inchangée.
  - **Bail :** `prendre(g)` est atomique : `Autorisé → En exécution` ; au plus une prise active par geste ; une autre demande pendant la prise → refus « déjà en cours ». **Le bail est tenu par le groupe de processus de la commande**, pas par l'exécuteur : il tient tant qu'un processus du groupe vit ; au redémarrage, l'exécuteur cherche le groupe survivant et reprend son bail avant toute conclusion. La commande est lancée sans entrée (aucune invite possible). Durée maximale `D_exec(portée)` : au-delà, le groupe est arrêté et l'issue est `inconnue` ; groupe disparu sans issue rapportée → `inconnue`. Proposition : `D_exec = 30 min` [À DÉFINIR] au cycle de US-25.
  - **Issue :** `réussite → autorisation consommée ∧ statut(g) = fait`. `échec ∨ inconnue →` sur cible **critique** : `autorisation consommée ∧ g Jouable ∧ alerte` (le pilote tranche : déclarer fait ou redonner un go) ; sur cible non critique : `g Autorisé ∧ alerte` (relançable sans le pilote, réponse Q2). Une autorisation ne sert qu'à son geste, jamais à un autre de même commande.
  - **Jouable à la prise :** `prendre(g) ⇒ jouable(g)` ; sinon refus « bloqué depuis le go », bloqueurs affichés, rien n'est exécuté, l'autorisation est gardée et `g` reste `Autorisé` en attente (N3-2). La prise vérifie aussi la copie (RG-25.2).
  - **Pendant `En exécution` :** aucune sortie d'`Actif`. Une lecture de source qui clôt ou rouvre `principal(g)` est notée et appliquée après l'issue ; retrait par la session (RG-20.7), « fait » et option du pilote sont refusés. L'exécution va à son issue, sauf `interrompre(g)` ; le bail garde son geste (N3-4).
  - **Copie après l'issue :** l'exécuteur refait le contrôle de RG-25.2 ; tête ou fichiers suivis changés → issue marquée « copie modifiée pendant l'exécution » et alerte, sans autre effet (N3-5).
  - **Interrompre :** `interrompre(g)` (action du pilote, RG-25.12) : groupe de processus arrêté, issue `inconnue`, puis la règle d'issue ci-dessus (cible critique : le pilote tranche) (réponse Q3, itération 3).
  - **Retrait :** `retirer(g)` (action du pilote) : `Autorisé → Jouable` ; refusé pendant `En exécution` (interrompre d'abord).
- **Cas d'erreur :** deux demandes simultanées → une seule prise ; demande d'une session d'un autre chantier → refus ; geste devenu non jouable depuis le go → prise refusée.

**RG-25.5 : Approbation objet par objet** `@Invariant`
- **Réf AC :** [US-25/AC-25.5], douleur 13
- **Expression formelle :** `approuver(g)` porte sur `principal(g) = (sorte, localisateur, version_vue)` ; désignation par numéro de liste → refus ; `version_courante(principal(g)) ≠ version_vue → refus` (vérifié par la machine exécutante, RG-25.10).

**RG-25.6 : Réponse à la session porteuse** `@Property`
- **Réf AC :** [US-25/AC-25.6], douleur 12
- **Simulateur nécessaire :** plusieurs sessions simulées, outils d'exécution avec et sans canal retour.
- **Expression formelle :** `réponse(g) → livrée à session(g) seule`, par la capacité `envoyer_réponse` du lanceur quand elle existe, sinon lisible par cette session seule via la CLI/MCP (lecture de la réponse à son geste, identité RG-21.10) ; aucune autre session ne reçoit de tâche de vérification. Session introuvable → RG-21.8.

**RG-25.7 : Mêmes règles sur tous les appareils** `@Invariant` `[après synchro]`
- **Réf AC :** [US-25/AC-25.7], RG-G3
- **Expression formelle :** `∀ appareils d1, d2 disposant de l'interface : action_pilote_d1(x) ≡ action_pilote_d2(x)` ; l'acceptation est décidée par la machine exécutante seule (RG-25.13), quel que soit l'appareil d'origine.

**RG-25.8 : Geste bloqué** `@Invariant`
- **Réf AC :** [US-25/AC-25.8]
- **Expression formelle :** `¬jouable(g) → autoriser(g), fait(g), prendre(g) refusés ∧ bloqueurs_actifs(g) affichés` (un bloqueur `inconnu` compte, RG-19.3). Une autorisation déjà donnée est gardée (RG-25.4).

**RG-25.9 : Réponses concurrentes** `@Property` [arbitrage 4 sur la spec formelle] `[après synchro]`
- **Réf AC :** [US-25] edge « deux appareils »
- **Simulateur nécessaire :** deux appareils + relais + machine exécutante.
- **Expression formelle :** les réponses sont des événements ajoutés, pas des champs écrasés ; `deux réponses r1, r2 au même geste → la machine exécutante applique la première reçue, refuse et signale l'autre ∧ exécutions(g) ≤ 1` [CONFLIT-23]. En V1 (une machine), un second go sur un geste déjà autorisé est sans effet (RG-25.13).

**RG-25.10 : Lecture périmée, vérifiée à l'exécution** `@Property` F-13
- **Réf AC :** [US-25] edge « lecture qui n'est plus à jour », RG-G12
- **État externe requis :** version courante de l'objet principal dans l'outil de référence.
- **Simulateur nécessaire :** outil de référence dont les objets changent + relais avec délai.
- **Expression formelle :** à la réception d'une action du pilote sur `g`, la machine exécutante relit `principal(g)` (si vérifiable) et recalcule l'empreinte ; `version_courante ≠ version_vue ∨ empreinte ≠ empreinte signée → refus ∧ raison affichée`. Le délai entre l'affichage et le go n'est jamais un motif de refus en soi : un go donné sur un affichage vieux de 60 s est accepté si rien n'a changé.
- **Cas d'erreur :** outil de référence injoignable à la relecture → refus « non vérifiable maintenant », jamais acceptation par défaut.

**RG-25.11 : Fenêtre de présence** `@Property` [ARB-DA 2], F-1, N-1
- **Réf AC :** [US-25/AC-25.9]
- **État externe requis :** horloge de la machine exécutante, verrouillage de l'écran.
- **Simulateur nécessaire :** horloge + authentificateur simulé (présence prouvée, refusée) + signal de verrouillage.
- **Expression formelle :** `ouvrir_fenêtre()` exige une **preuve de présence** : une assertion d'un authentificateur enrôlé, avec vérification biométrique de l'utilisateur (Touch ID, passkey), sur un défi émis par la machine exécutante. `fenêtre ouverte ⇔ preuve valide ∧ t − t_ouverture < W ∧ ¬verrouillage depuis l'ouverture ∧ ¬fermée par le pilote`, sur l'horloge de la machine exécutante, qui tient l'état de la fenêtre en mémoire seulement (il ne survit pas à son redémarrage, RG-27.1) ; `W` = 15 min par défaut, réglable (RG-25.12). Dans une fenêtre ouverte, une action du pilote se donne d'un clic, sur son écran (RG-25.3 pour la production) ; **sur une cible critique, chaque go exige une nouvelle preuve de présence portant sur `(g, empreinte)`**. Le premier authentificateur est enrôlé par le pilote au premier lancement de l'interface ; les suivants par les réglages de sécurité (RG-25.12). La fenêtre garde des erreurs et des clics accidentels ; elle ne prétend pas arrêter un agent malveillant du même compte (modèle de menace).
- **Cas d'erreur :** aucune fenêtre ouverte → action refusée, l'interface propose d'en ouvrir une ; preuve refusée → fenêtre non ouverte.

**RG-25.12 : Actions du pilote, liste fermée** `@Invariant` [arbitrage 6 sur la spec formelle], [ARB-DA 3], F-5
- **Réf AC :** [US-25/AC-25.10], RG-G12
- **Expression formelle :** `actions_pilote = { autoriser (go), retirer une autorisation, interrompre une exécution (RG-25.4), approuver un objet, déclarer fait, choisir une option (dont valider ou renvoyer une phase), répondre à « déjà fait ? », renvoyer à un agent, rattacher une session, accorder le rendu d'une ressource non sauvegardée, libérer une ressource tenue (US-29), amender les phases d'un chantier, modifier une déclaration de rôle, modifier ou retirer une entrée non gelée de la TBox (RG-35.8), modifier les réglages (cibles critiques, opérations engageantes, durée W, authentificateurs enrôlés, bac à sable par défaut, cycle par défaut des chantiers, `D_exec`, `N_sessions`, projets et leur environnement [CONFLIT-30]) }`. `actions_pilote ∩ (catalogue(CLI) ∪ catalogue(MCP)) = ∅` ; elles ne sont offertes que par l'interface [CONFLIT-26], [CONFLIT-27]. Toute action hors de cette liste n'est pas réservée (lancer une session, créer un chantier, déposer, retirer son propre geste, demander l'exécution d'un geste autorisé, déplacer, appliquer l'ordre proposé, retirer une arête), et suit RG-3.1 et RG-4.1.

**RG-25.13 : Ce que vérifie la machine exécutante** `@Property` [ARB-DA 2], F-1, N-1, N-13
- **Réf AC :** [US-25/AC-25.9], [US-25/AC-25.10]
- **État externe requis :** fenêtre de présence, version courante de l'objet principal.
- **Simulateur nécessaire :** horloge + authentificateur simulé + outil de référence dont les objets changent.
- **Expression formelle :** `accepter(action a sur g) ⇔ a ∈ actions_pilote ∧ a reçue par l'interface (RG-25.15) ∧ fenêtre ouverte (RG-25.11) ∧ a porte (g, empreinte, version_vue) ∧ (a = go ∧ critique(cible(g)) ⇒ preuve de présence fraîche sur (g, empreinte)) ∧ RG-25.3 ∧ RG-25.8 ∧ RG-25.10 ∧ (a = go ⇒ copie conforme, RG-25.2)`. Seule l'interface produit une action du pilote ; la CLI et le MCP n'en offrent aucune (RG-25.12). Un même go reçu deux fois (double clic, deux onglets) n'est appliqué qu'une fois : sur un geste déjà autorisé, il est sans effet.
- **Cas d'erreur :** fenêtre fermée, preuve critique absente, `(g, empreinte, version_vue)` qui ne correspond plus → refus ∧ raison affichée.

**RG-25.14 : Bac à sable au choix, par session** `@Invariant` [réponse Q1 de Quentin], N-1, N-2
- **Réf AC :** [US-26/AC-26.5]
- **Expression formelle :** `lancer(…, bac_à_sable ∈ {oui, non})` : choix de l'utilisateur pour chaque session (défaut : réglage, RG-25.12 ; une session lancée par une autre hérite du choix de sa parente). `bac_à_sable(s)` est affiché avec la session. `bac_à_sable = oui ∧ restreindre ∉ capacités(lanceur) → lancement refusé` : jamais de session lancée sans le bac à sable demandé. Ce que le bac à sable restreint est l'affaire de l'outil d'exécution ; aucune règle de ce document n'en dépend (modèle de menace).
- **Cas d'erreur :** bac à sable demandé, outil sans `restreindre` → refus explicite, aucune session fantôme.

**RG-25.15 : Exposition du serveur local de l'interface** `@Invariant` N-7
- **Réf AC :** [US-25/AC-25.10], AC-3.1
- **Expression formelle :** le serveur qui sert l'interface écoute sur l'adresse de bouclage seulement ; `requête acceptée ⇒ en-tête Host = adresse de bouclage et port de l'interface ∧ (requête d'écriture ⇒ en-tête Origin = origine de l'interface)` ; aucune écriture par une requête `GET` ; les pages de l'interface refusent d'être encadrées par une autre origine. Garde contre les pages web ouvertes dans le navigateur du pilote (rebinding DNS, requête intersite, encadrement du « go ») ; un processus local du même compte relève du risque résiduel.
- **Cas d'erreur :** Host ou Origin inattendu, écriture par `GET` → refus, journalisé.

#### Matrice de cas — US-25

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Session A bloquée, B demande | Nominal | go, puis B demande l'exécution | A bloquée, copie de A inchangée depuis le dépôt | exécuteur prend le bail pour B, sans redemander, dans la copie de A | RG-25.4, RG-25.2 |
| 2 | Commande modifiée après autorisation | Erreur | — | autorisé | autorisation caduque | RG-25.2 |
| 3 | Script modifié dans la copie après le go | Edge | `./run.sh` réécrit, non validé | autorisé | refus « révision dépassée » (fichier suivi modifié), autorisation caduque ; la session redépose | RG-25.2 |
| 4 | Autorisation reprise dans un autre chantier | Erreur | demande depuis le chantier c2 | g de c1 | refus | RG-25.4 |
| 5 | Production par raccourci | Erreur | raccourci | portée production | refus | RG-25.3 |
| 6 | Production modifiée il y a 10 s | Erreur | confirmation complète | — | refus, 20 s restantes | RG-25.3 |
| 7 | « go pour 2 » | Erreur | numéro de liste | — | refus | RG-25.5 |
| 8 | Tête déplacée depuis la relecture | Erreur | approuver | version changée | refus | RG-25.5, RG-25.10 |
| 9 | Geste bloqué | Erreur | autoriser | bloqueur actif ou inconnu | refus, bloqueur affiché | RG-25.8 |
| 10 | Deux appareils `[après synchro]` | Edge | deux réponses | hors ligne | première reçue appliquée, l'autre signalée, une exécution | RG-25.9 |
| 11 | Go sur un affichage vieux de 60 s | Edge | go | rien n'a changé | accepté | RG-25.10 |
| 12 | Deux demandes simultanées | Edge | A et B demandent | autorisé | une prise, l'autre « déjà en cours » | RG-25.4 |
| 13 | Exécuteur redémarré, commande vivante | Edge | redémarrage | en exécution | bail repris par le groupe survivant, aucune seconde prise | RG-25.4 |
| 14 | Échec sur cible critique | Edge | migration échoue | cible critique | autorisation consommée, nouveau go exigé | RG-25.4 |
| 15 | Échec sur cible non critique | Edge | fusion échoue | — | reste Autorisé, alerte | RG-25.4 |
| 16 | Retrait par le pilote | Nominal | retirer | autorisé | Jouable | RG-25.4 |
| 17 | Sans fenêtre ouverte | Erreur | go | fenêtre expirée | refus, ouverture proposée | RG-25.11 |
| 18 | Go critique dans une fenêtre ouverte | Nominal | go | cible critique | nouvelle preuve demandée | RG-25.11 |
| 19 | *retirée (itération 3) : écriture directe en base par un agent = risque résiduel accepté (modèle de menace)* | — | — | — | — | — |
| 20 | Agent appelle le go par MCP | Erreur | — | — | action absente du catalogue | RG-25.12 |
| 21 | Double clic sur go | Edge | même go deux fois | — | appliqué une fois | RG-25.13 |
| 22 | Écran verrouillé | Edge | verrouillage | fenêtre ouverte | fenêtre fermée | RG-25.11 |
| 23 | Session qui continue après son dépôt | Edge | commit dans sa copie | autorisé | refus « révision dépassée », autorisation caduque, session avertie ; elle redépose depuis sa nouvelle tête, nouveau go | RG-25.2 |
| 24 | Commande qui attend une saisie | Edge | invite `ssh` | en exécution | entrée fermée ; `D_exec` dépassée → groupe arrêté, issue inconnue | RG-25.4 |
| 25 | Issue inconnue, cible non critique | Edge | groupe disparu sans issue | — | Autorisé, alerte, relançable sans le pilote | RG-25.4 |
| 26 | Issue inconnue, cible critique | Edge | `D_exec` dépassée | cible critique | autorisation consommée, Jouable, le pilote tranche | RG-25.4 |
| 27 | Page web tierce qui appelle le serveur | Erreur | requête d'écriture, Origin étrangère | — | refus | RG-25.15 |
| 28 | Rebinding DNS | Erreur | Host = nom étranger | — | refus | RG-25.15 |
| 29 | Écriture par GET | Erreur | `GET /go?…` | — | refus | RG-25.15 |
| 30 | Exécutable par chemin hors du dépôt | Erreur | `~/bin/deploy.sh` | — | refus ; `gh pr merge` accepté | RG-25.2 |
| 31 | Bloqueur rouvert après le go | Erreur | une session demande l'exécution | relecture rouverte, ou devenue `inconnu` | prise refusée « bloqué depuis le go », bloqueurs affichés ; Autorisé gardé | RG-25.4, RG-25.8 |
| 32 | Dépôt sur copie modifiée | Erreur | dépôt | fichier suivi modifié dans la copie | refus à l'entrée, rendu à la session | RG-25.2, RG-21.9 |
| 33 | Révision déclarée ≠ tête | Erreur | dépôt avec révision nommée | tête ailleurs | refus à l'entrée | RG-25.2 |
| 34 | Fusion vue par la forge pendant l'exécution | Edge | lecture de source | en exécution | appliquée après l'issue ; aucune alerte « fait hors exécuteur » | RG-25.4, RG-23.1 |
| 35 | Session qui retire son geste pendant l'exécution | Erreur | retrait | en exécution | refus « en cours d'exécution » | RG-25.4, RG-20.7 |
| 36 | Copie modifiée pendant l'exécution | Edge | commit de la session en plein `make deploy` | en exécution | issue marquée « copie modifiée pendant l'exécution », alerte | RG-25.4 |
| 37 | Copie absente à la prise | Erreur | demande d'exécution | copie supprimée | refus, autorisation caduque | RG-25.2 |
| 38 | Interrompre | Nominal | interrompre (pilote) | en exécution, cible critique | groupe arrêté, issue inconnue, consommée, le pilote tranche | RG-25.4, RG-25.12 |
| 39 | Production depuis une branche de travail | Edge | go | révision hors branche protégée | écran « révision d'une branche de travail », go accepté | RG-25.3 |
| 40 | Go sur révision dépassée | Erreur | go | tête de la copie déplacée depuis le dépôt | refus « révision dépassée », la session doit redéposer | RG-25.2 |

### SPEC-US-26 : Voir l'état réel de chaque session, et les lancer
**Réf :** US-26, RG-G10 ; [ARB-DA 1]. Modèle formel : `formal/session.puml`. **Périmètre : V1.**

#### Règles métier formalisées

**RG-26.1 : État rapporté et frais, jamais déduit** `@Invariant` F-10
- **Réf AC :** [US-26/AC-26.1], edge « outil qui n'expose pas l'état », douleur 9
- **Expression formelle :** `état(s) = valeur du dernier rapport de l'outil d'exécution si âge(rapport) ≤ A_session, sinon inconnu`, avec `état ∈ {active, attente de permission, inactive, arrêtée, introuvable, inconnu}` (plus `attente de limite` avec US-31). L'état est **une fonction du rapport, pas une machine** : toute valeur rapportée est acceptée, de n'importe quelle valeur précédente. Pas de rapport, ou rapport sans état → `inconnu`, jamais `active`. « Attend le pilote » est une valeur dérivée (`∃ g actif adressé au pilote avec session(g) = s`), affichée à côté de l'état. Proposition : `A_session = 30 s` [À DÉFINIR] au cycle de US-26.

**RG-26.2 : Blocage signalé en moins d'une minute** `@Property`
- **Réf AC :** [US-26/AC-26.2]
- **Simulateur nécessaire :** outil d'exécution simulé (session d'arrière-plan qui passe en attente de permission) + horloge.
- **Expression formelle :** `état(s) passe à attente de permission à t → pilote averti avant t + 60 s`, arrière-plan compris.

**RG-26.3 : Chantier, rôle, modèle** `@Invariant`
- **Réf AC :** [US-26/AC-26.3], [US-30/AC-30.2]
- **Expression formelle :** `∀ session listée : chantier(s), rôle(s), modèle_assigné(s), modèle_effectif(s)` exposés (effectif : `inconnu` si l'outil ne le rapporte pas).

**RG-26.4 : Session arrêtée encore présente** `@Property`
- **Réf AC :** [US-26/AC-26.4]
- **Simulateur nécessaire :** machine simulée (sessions arrêtées non nettoyées).
- **Expression formelle :** `arrêtée(s) ∧ présente_sur_machine(s) → listée « arrêtée »`. Une session `introuvable` reste listée tant qu'un geste ou une ressource la référence.

**RG-26.5 : Lanceur par outil d'exécution, règles tenues ou surveillées** `@Invariant` [ARB-DA 1], F-11
- **Réf AC :** [US-26/AC-26.5]
- **Expression formelle :** une session est lancée par `lancer(chantier, rôle, modèle, réflexion, copie de travail, bac_à_sable)` à travers le lanceur de l'outil d'exécution choisi ; chaque lanceur déclare ses capacités parmi `{lancer, lire_état, envoyer_réponse, restreindre (bac à sable de l'outil, RG-25.14), arrêter, reprendre}`. `∀ règle ρ exigeant une capacité κ, ∀ outil o : κ ∉ capacités(o) → ρ surveillée pour o ∧ affiché au pilote`. Au moins un lanceur en V1 (Claude Code) ; aucune règle du module ne nomme un outil d'exécution (RG-G10). Le lancement n'est pas une action du pilote : une session peut en lancer une autre, dans les limites de RG-32.2 et d'un plafond `N_sessions` de sessions vivantes par chantier (réglage, RG-25.12 ; N-19).
- **Cas d'erreur :** lancement refusé par l'outil d'exécution → erreur explicite, aucune session fantôme listée ; plafond `N_sessions` atteint → refus explicite.

**RG-26.6 : Machine exécutante** `@Invariant` F-3, [CONFLIT-24], sur-spécification (itération 3)
- **Réf AC :** [US-25/AC-25.4], [US-26/AC-26.5]
- **Expression formelle :** en V1 (sans synchronisation), la machine exécutante est **l'ordinateur local** : exécution des gestes, prise des baux, vérification des actions du pilote et attribution des ressources y sont décidées. `[après synchro]` : une machine exécutante par chantier, fixée à sa création ; les autres appareils voient et proposent.

**RG-26.7 : Une session lancée reçoit la mémoire de son projet** `@Invariant` [ARB-K]
- **Réf AC :** [US-26/AC-26.6], [US-35/AC-35.4]
- **Expression formelle :** `lancer(c, …)` donne à la session, sans réglage, l'accès aux actions de mémoire (RG-35.7) bornées à `portée(projet(dépôt(c)))`, et son identité de session (RG-21.10), avec le vocabulaire (TBox courante et noms refusés, RG-35.7) ; toute action de mémoire de cette session hors de cette portée est refusée ; ses attestations portent la tête de sa copie de travail, lue par OpenArbitre (RG-35.3). Un lanceur qui ne sait pas brancher la mémoire dans l'outil d'exécution rend cette règle **surveillée** et affichée (RG-26.5) ; la session garde l'accès par la ligne de commande.
- **Cas d'erreur :** dépôt du chantier rattaché à aucun projet → lancement accepté sans mémoire, signalé au pilote (« aucun projet pour ce dépôt »).

#### Matrice de cas — US-26

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Permission en arrière-plan | Nominal | rapport « attente de permission » | outil la dit occupée | averti < 60 s | RG-26.1, RG-26.2 |
| 2 | Outil muet | Edge | aucun rapport | — | « inconnu » | RG-26.1 |
| 3 | Rapport « active » de trois heures | Edge | — | âge > A_session | « inconnu » | RG-26.1 |
| 4 | Saut de « permission » à « inactive » | Edge | rapport | — | « inactive » accepté | RG-26.1 |
| 5 | Session arrêtée présente | Edge | — | — | listée « arrêtée » | RG-26.4 |
| 6 | Liste des sessions | Nominal | — | 3 sessions | chantier, rôle, modèles | RG-26.3 |
| 7 | Lancer une session de relecture | Nominal | lancer(c, relecteur) | Claude Code | session lancée avec le modèle du rôle, copie de travail, identité | RG-26.5, RG-30.2 |
| 8 | Bac à sable demandé, outil sans `restreindre` | Erreur | lancer(…, bac_à_sable = oui) | — | refus explicite | RG-25.14, RG-26.5 |
| 9 | Go donné depuis un autre appareil `[après synchro]` | Edge | go | c lancé sur l'ordinateur pro | vérifié et exécuté sur l'ordinateur pro seulement | RG-26.6 |
| 10 | Session sans bac à sable | Nominal | lancer(…, bac_à_sable = non) | — | lancée, « sans bac à sable » affiché | RG-25.14 |
| 11 | Boucle de lancements | Erreur | une session lance la n+1-ième | `N_sessions` atteint | refus | RG-26.5 |
| 12 | Mémoire au lancement | Nominal | lancer(c, auditeur) | dépôt de c dans le projet P | la session cherche et affirme dans la mémoire de P seulement, attestations vérifiées | RG-26.7, RG-35.3 |
| 13 | Dépôt sans projet | Edge | lancer(c, …) | dépôt de c hors de tout projet | lancée sans mémoire, signalé | RG-26.7 |

### SPEC-US-27 : Reprendre où on en était après un redémarrage
**Réf :** US-27, US-1 (RG-1.6). **Périmètre : V1.**

#### Règles métier formalisées

**RG-27.1 : Rien de perdu au redémarrage** `@Property`
- **Réf AC :** [US-27/AC-27.1], AC-1.4
- **Simulateur nécessaire :** arrêt brutal à instant arbitraire (celui de PROP-3).
- **Expression formelle :** `état après redémarrage ⊇ { pile, autorisations confirmées, baux, dernier état connu des sessions }`, sans saisie. Une autorisation retrouvée reste soumise à RG-25.2 et RG-25.10 ; un bail retrouvé suit RG-25.4 (groupe survivant → bail repris, sinon issue inconnue) ; les fenêtres de présence ne survivent pas au redémarrage de la machine exécutante.

**RG-27.2 : Session reprise rattachée** `@Invariant`
- **Réf AC :** [US-27/AC-27.2], edge « sans lien retrouvable »
- **Expression formelle :** `lien(s_ancienne → s_nouvelle) connu → gestes(s_ancienne) ∪ chantier(s_ancienne) rattachés à s_nouvelle`. Le lien vient du lanceur (capacité `reprendre`) ; sans lien → gestes en alerte « session introuvable » (RG-21.8), rattachables par le pilote (RG-25.12) ; les réponses non délivrées sont alors livrées (RG-25.6) [AMB-31].

**RG-27.3 : « Où en étions-nous »** `@Invariant`
- **Réf AC :** [US-27/AC-27.3]
- **Expression formelle :** `où_en_étions_nous() = { éléments actifs, inconnus compris } ∪ { attentes du pilote }`, sans aucun élément fait ; action du catalogue, sur toutes les surfaces.

#### Matrice de cas — US-27

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Redémarrage en journée | Nominal | redémarrage | 3 gestes, 2 sessions | tout retrouvé, fenêtre à rouvrir | RG-27.1 |
| 2 | Reprise, nouvel identifiant | Nominal | lien du lanceur | — | gestes rattachés | RG-27.2 |
| 3 | Reprise sans lien | Edge | — | — | alerte, rattachement par le pilote | RG-27.2 |
| 4 | Où en étions-nous | Nominal | demande | 5 faits, 3 actifs | 3 actifs seulement | RG-27.3 |

### SPEC-US-28 : Savoir ce que chaque chantier a créé, et le rendre à sa fin
**Réf :** US-28, RG-G6, RG-G7 ; arbitrage QD-3 [ARB-12]. Modèles formels : `formal/ressource.puml`, `formal/chantier.puml`. **Périmètre : V1.**

#### Règles métier formalisées

**RG-28.0 : Attribution par marqueur** `@Invariant` F-14
- **Réf AC :** [US-28/AC-28.1], [US-28/AC-28.4]
- **Expression formelle :** `chantier(r) = c ⇔ r porte un marqueur de c posé à sa création` (étiquette, nom préfixé, chemin sous le répertoire du chantier) ; sinon `r` est orpheline (RG-28.4). **Sortes V1** (réponse Q2, itération 3) : copie de travail (chemin, posé par le lanceur), session (identité, posée par le lanceur), **projet Docker Compose lancé depuis une copie de travail du chantier**, rattaché par son nom de projet (celui de la copie). Images, volumes, caches et autres ressources Docker : après la V1, comme nouvelles sortes, jamais attribuées en V1.

**RG-28.1 : Inventaire par chantier** `@Property`
- **Réf AC :** [US-28/AC-28.1]
- **État externe requis :** ressources des sortes V1 présentes sur la machine (copies de travail, sessions, projets Docker Compose, RG-28.0).
- **Simulateur nécessaire :** machine simulée (création et disparition de ressources marquées ou non, tailles).
- **Expression formelle :** `∀ chantier c : ressources(c) = { r : chantier(r) = c }` (RG-28.0) et `espace(c) = Σ taille(r)` affichés.

**RG-28.2 : Rendu d'office de ce qui est récupérable** `@Property` [ARB-12 QD-3], F-18
- **Réf AC :** [US-28/AC-28.2]
- **État externe requis :** état git de la copie et de sa branche distante, état de la revue dans la forge, état des sessions, au moment du rendu.
- **Simulateur nécessaire :** machine simulée + forge simulée (fusion par squash comprise).
- **Expression formelle :** `récupérable(r) ⇔ ∀ règle ρ ∈ règles(sorte(r)) : ρ(r)`, évalué au moment du rendu. `fin(c) → ∀ r ∈ ressources(c) : récupérable(r) → rendue ; sinon → dans une seule question groupée`. Règles par sorte paramétrables, une nouvelle sorte s'ajoute sans toucher au cœur [ARB-12]. Défauts : copie de travail = `aucune modification non validée ∧ revue associée fusionnée selon la forge ∧ (HEAD local = tête de cette revue selon la forge ∨ HEAD local ancêtre de cette tête)` : une fusion par squash compte, et la branche distante peut avoir été supprimée (N-9) ; session = `arrêtée ∧ conversation archivée` ; projet Compose = toujours (le rendre arrête et retire ses conteneurs et réseaux, jamais ses volumes ni ses images). Une copie de travail référencée par un geste `Autorisé` n'est pas récupérable ; une copie dont un geste est `En exécution` n'est jamais rendue, accord du pilote compris, avant l'issue (N3-5).
- *Amendement ST-39 (2026-12-06) :* règle (e) ajoutée au défaut de la copie : **aucune session vivante n'y est rattachée** (retirer une copie sous une session en marche n'est jamais sûr) ; « conversation archivée » se lit « arrêtée, jamais purgée par OpenArbitre » : la conversation reste sous la rétention propre de Claude Code, récupérable un temps après la fusion, puis disparaît d'elle-même (réponse de Quentin du 2026-12-06 à A-1) ; le port `Repo` n'a pas de force : une copie avec modification ou fichier non suivi n'est jamais retirée (A-2) (`.ctdd/stories/ST-39/02_specs.md`, RG-ST39-4.1 à 4.4).

**RG-28.3 : Jamais de travail non sauvegardé rendu sans accord** `@Invariant` (bloquant)
- **Réf AC :** [US-28/AC-28.3], RG-G7
- **Expression formelle :** `non_sauvegardé(r) → rendre(r) exige l'accord explicite du pilote (RG-25.12)` ; `règles(sorte(r)) = ∅ → ¬récupérable(r)`. La conversation d'une session non archivée est un travail non sauvegardé.

**RG-28.4 : Hors chantier** `@Invariant`
- **Réf AC :** [US-28/AC-28.4]
- **Expression formelle :** `chantier(r) indéfini → r listée à part ∧ jamais rendue d'office`.

**RG-28.5 : Espace affiché** `@Invariant`
- **Réf AC :** [US-28/AC-28.5]
- **Expression formelle :** espace total des ressources des chantiers, et `libéré(c) = Σ taille(r rendue à fin(c))`, affichés.

**RG-28.6 : Ressource partagée** `@Invariant`
- **Réf AC :** [US-28] edge « partagée par deux chantiers »
- **Expression formelle :** `rendue(r) ⇒ ∀ c ∈ chantiers(r) : terminé(c) ∨ abandonné(c)`.

**RG-28.7 : Chantier inactif** `@Property` `[hors V1]` (sur-spécification, itération 3)
- **Réf AC :** [US-28] edge « abandonné sans fin déclarée »
- **Simulateur nécessaire :** horloge + activité des sessions.
- **Expression formelle :** `inactivité(c) > D_inactif → signalé ∧ question au pilote ∧ rien rendu`. `D_inactif` : [À DÉFINIR] au cycle de US-28, proposition 7 jours.

#### Matrice de cas — US-28

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Fin par fusion squash | Nominal | fin(c) | 2 copies propres, revue fusionnée en squash, projet Compose de la copie, sessions arrêtées archivées | tout rendu, « 6 Go libérés » | RG-28.2, RG-28.5 |
| 2 | Copie avec travail non poussé | Edge | fin(c) | 1 commit local | dans la question | RG-28.3 |
| 3 | Sorte sans règle | Edge | fin(c) | nouvelle sorte | dans la question | RG-28.3 |
| 4 | Projet Compose sous un autre nom | Edge | — | lancé depuis la copie avec un nom de projet différent | non attribué, listé à part | RG-28.0, RG-28.4 |
| 5 | Partagée | Edge | fin(c1) | c2 en cours | gardée | RG-28.6 |
| 6 | Poussé entre fin et rendu | Edge | — | état change | réévalué au rendu | RG-28.2 |
| 7 | Chantier dormant `[hors V1]` | Edge | — | 10 jours sans activité | question, rien rendu | RG-28.7 |
| 8 | Session arrêtée non archivée | Edge | fin(c) | — | dans la question | RG-28.2, RG-28.3 |
| 9 | Fusion squash, branche supprimée | Nominal | fin(c) | copie propre, HEAD = tête de la revue fusionnée, branche distante supprimée par la forge | rendue | RG-28.2 |
| 10 | Fusionner puis déployer | Edge | fin(c) par fusion | go de déploiement donné sur la copie, ou en exécution | copie gardée (question si Autorisé, jamais rendue avant l'issue si en exécution) | RG-28.2 |

### SPEC-US-29 : Un seul écrivain par ressource partagée
**Réf :** US-29. Modèle formel : `formal/ressource.puml`. **Périmètre : RG-29.1 en V1** (arbitrage « un worktree par session », itération 2) ; RG-29.2 à RG-29.5 après V1, ébauche [ARB-DA 6], leurs INV et PROP marqués `[hors V1]` dans la synthèse.

#### Règles métier formalisées

**RG-29.1 : Une copie de travail par session** `@Invariant` (V1)
- **Réf AC :** [US-29/AC-29.1], douleur 19
- **Expression formelle :** `∀ s1 ≠ s2 lancées sur le même dépôt : copie(s1) ≠ copie(s2)` (tenue au lancement, RG-26.5).

**RG-29.2 : Écrivain unique** `@Property` F-18
- **Réf AC :** [US-29/AC-29.2], douleur 20
- **Simulateur nécessaire :** sessions concurrentes qui demandent la même ressource + horloge.
- **Expression formelle :** `∀ ressource partagée r, ∀ t : |écrivains(r, t)| ≤ 1` ; `demander(r) par s2 alors que s1 tient r → attente ou refus explicite`. Limité aux ressources dont l'accès passe par l'outil [AMB-32] ; décidé par la machine exécutante (RG-26.6).

**RG-29.3 : Qui tient quoi** `@Invariant`
- **Réf AC :** [US-29/AC-29.3]
- **Expression formelle :** `∀ r tenue : (détenteur, ressource, depuis, raison)` affichés.

**RG-29.4 : Détenteur arrêté** `@Property`
- **Réf AC :** [US-29/AC-29.4]
- **Simulateur nécessaire :** sessions qui s'arrêtent en tenant une ressource.
- **Expression formelle :** `arrêtée(détenteur(r)) → signalé ∧ libération par une action du pilote seule (RG-25.12)` ; jamais de libération automatique.

**RG-29.5 : Tenue trop longue** `@Property`
- **Réf AC :** [US-29] edge
- **Simulateur nécessaire :** horloge.
- **Expression formelle :** `durée_tenue(r) > D_tenue → signalé ∧ rien libéré`. `D_tenue` : [À DÉFINIR].

#### Matrice de cas — US-29

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Deux sessions, un dépôt | Nominal | — | — | deux copies | RG-29.1 |
| 2 | Fichier d'état partagé | Nominal | s2 demande | s1 tient | s2 attend, visible | RG-29.2, RG-29.3 |
| 3 | Détenteur arrêté | Edge | — | s1 arrêtée | signalé, libérable par le pilote | RG-29.4 |
| 4 | Tenue de 3 h | Edge | — | seuil dépassé | signalé, rien libéré | RG-29.5 |

### SPEC-US-30 : Un modèle par rôle, posé une fois
**Réf :** US-30, RG-G5 ; arbitrage QD-4 [ARB-12] ; [ARB-DA 1, 6]. **Périmètre : V1** (replis : US-31).

#### Règles métier formalisées

**RG-30.1 : Déclaration par rôle** `@Invariant` [ARB-12 QD-4]
- **Réf AC :** [US-30/AC-30.1]
- **Expression formelle :** `déclaration(rôle) = (modèle, niveau de réflexion)` ; une seule déclaration par rôle, valable pour toutes les sessions ; la modifier est une action du pilote (RG-25.12). Les replis ordonnés s'y ajoutent avec US-31.

**RG-30.2 : Le modèle est choisi au lancement** `@Invariant` [ARB-DA 6]
- **Réf AC :** [US-30/AC-30.2]
- **Expression formelle :** `lancer(c, rôle, …)` (RG-26.5) passe `modèle_assigné(s) = modèle(déclaration(rôle))` à l'outil d'exécution ; aucun réglage propre à la session. Tenue par le lanceur ; pour une session non lancée par OpenArbitre, surveillée (RG-30.3).

**RG-30.3 : Écart signalé** `@Invariant`
- **Réf AC :** [US-30/AC-30.3]
- **Expression formelle :** `modèle_effectif(s) connu ∧ ≠ modèle_assigné(s) → signalé`.

**RG-30.4 : Réflexion ajustée par tâche** `@Invariant`
- **Réf AC :** [US-30/AC-30.4]
- **Expression formelle :** `ajuster_réflexion(tâche, n)` ne modifie pas `déclaration(rôle)`.

**RG-30.5 : Plusieurs fournisseurs, clés de l'utilisateur** `@Invariant` [ARB-12 QD-4] `[hors V1]` (le seul lanceur V1 ne lance que les modèles de son fournisseur)
- **Réf AC :** [US-30/AC-30.5], RG-G5
- **Expression formelle :** les modèles déclarés peuvent appartenir à des fournisseurs distincts, avec des clés fournies par l'utilisateur, propres à l'appareil, jamais synchronisées ni exportées [AMB-33].

**RG-30.6 : Rôle sans déclaration** `@Invariant`
- **Réf AC :** [US-30] edge
- **Expression formelle :** `déclaration(rôle(s)) absente → modèle par défaut de l'outil d'exécution, affiché comme tel ∧ pilote averti`.

#### Matrice de cas — US-30

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Nouvelle session de relecture | Nominal | lancer | relecteur déclaré | lancée avec le modèle des relecteurs | RG-30.2 |
| 2 | Modèle effectif différent | Erreur | rapport | — | signalé | RG-30.3 |
| 3 | Réflexion haute pour une tâche | Nominal | ajustement | — | déclaration inchangée | RG-30.4 |
| 4 | Rôle non déclaré | Edge | lancer | — | défaut affiché, averti | RG-30.6 |
| 5 | Agent change la déclaration par MCP | Erreur | — | — | action absente du catalogue | RG-25.12 |

### SPEC-US-31 : Voir venir les limites, et que le travail continue sans moi
**Réf :** US-31 ; arbitrage QD-4 [ARB-12]. Modèle formel : `formal/session.puml`. **Périmètre : juste après V1** [ARB-DA 6] ; INV et PROP marqués `[hors V1]`.

#### Règles métier formalisées

**RG-31.1 : Consommation face aux limites** `@Property`
- **Réf AC :** [US-31/AC-31.1]
- **État externe requis :** consommation et limites par fournisseur.
- **Simulateur nécessaire :** fournisseur simulé + horloge.
- **Expression formelle :** `∀ fournisseur f, ∀ limite connue l : (conso(f, l), plafond(l), échéance_estimée)` affichés ; méthode d'estimation : [À DÉFINIR] au cycle de US-31.

**RG-31.2 : Avertir avant** `@Property`
- **Réf AC :** [US-31/AC-31.2]
- **Simulateur nécessaire :** idem RG-31.1.
- **Expression formelle :** `conso(f, l) / plafond(l) ≥ θ → avertissement, une fois par limite et par période`. Proposition : `θ = 80 %` [À DÉFINIR].

**RG-31.3 : Bascule vers un repli déclaré, sinon attente** `@Property` [ARB-12 QD-4], F-18
- **Réf AC :** [US-31/AC-31.3]
- **Simulateur nécessaire :** fournisseur simulé (limite atteinte, levée) + horloge.
- **Expression formelle :** `limite atteinte pour modèle(s) → modèle(s) := premier repli disponible de déclaration(rôle(s)) ; sinon état(s) := attente de limite, reprise à la levée` (capacités `changer de modèle` et `reprendre` du lanceur, sinon surveillée). Jamais de bascule vers un modèle non déclaré pour le rôle. Retour au modèle principal : [AMB-34].

**RG-31.4 : Bascules visibles** `@Invariant`
- **Réf AC :** [US-31/AC-31.4]
- **Expression formelle :** `∀ bascule ou attente : (session, modèle avant, modèle après, jusqu'à quand)` affichés et conservés.

**RG-31.5 : Attente longue sans repli** `@Property`
- **Réf AC :** [US-31] edge
- **Simulateur nécessaire :** horloge.
- **Expression formelle :** `aucun repli ∧ levée lointaine → session attend ∧ pilote averti une seule fois`.

**RG-31.6 : Limite non exposée** `@Invariant`
- **Réf AC :** [US-31] edge
- **Expression formelle :** `limite(f) inconnue → consommation affichée sans estimation, marquée comme telle`.

#### Matrice de cas — US-31

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | 80 % atteints | Nominal | — | — | averti une fois | RG-31.2 |
| 2 | Limite, codeurs avec repli | Nominal | limite | 2 codeurs | bascule sur le repli, visible | RG-31.3, RG-31.4 |
| 3 | Limite, décideur sans repli | Nominal | limite | — | attente, reprise à la levée | RG-31.3 |
| 4 | Levée dans 3 jours | Edge | — | sans repli | attend, une alerte | RG-31.5 |
| 5 | Fournisseur muet | Edge | — | — | conso sans estimation, marquée | RG-31.6 |

### SPEC-US-32 : Un cycle C-TDD imposé et suivi pour chaque chantier
**Réf :** US-32, RG-G11 ; arbitrage 5 sur la spec formelle ; [ARB-DA 6]. Modèle formel : `formal/chantier.puml`. **Périmètre : V1.**

#### Règles métier formalisées

**RG-32.1 : Phases ordonnées, propres au chantier, stockées dans OpenArbitre** `@Invariant` [arbitrage 5 sur la spec formelle], N-6
- **Réf AC :** [US-32/AC-32.1]
- **Expression formelle :** `phases(c)` est une suite ordonnée, propre au chantier, **stockée dans OpenArbitre** et fixée à sa création : le cycle par défaut réglé par le pilote (RG-25.12, réglable par dépôt), sinon celui d'US-32 (besoin, spécifications, avocat du diable, plan, code, revue). Elle n'est **jamais lue dans un fichier de la branche du chantier** ; créer un chantier n'est pas réservé, mais la liste qu'il reçoit l'est. Chaque phase porte `rôles(p)` (rôles autorisés à y travailler) et `exige_pilote(p)` (vrai par défaut). État ∈ {fermée, en cours, à valider, validée} ; phase courante et états passés affichés [CONFLIT-25].

**RG-32.2 : Une phase ne s'ouvre qu'après la précédente** `@Invariant`
- **Réf AC :** [US-32/AC-32.2]
- **Expression formelle :** `démarrer(c, p_{k+1}) ⇒ état(p_k) = validée` ; sinon refus avec la raison. Points où le refus est **tenu** [AMB-35] : (a) au lancement, `lancer(c, rôle) ⇒ rôle ∈ rôles(phase courante de c)` ; (b) à l'acceptation du go, un geste de portée `fusion` du chantier n'est accepté que si **toutes les phases de `phases(c)` sont validées** (N-8).
- *Amendement ST-39 (2026-12-06) :* « portée `fusion` » = le mot `merge` de ST-33 (les autres portées ne sont pas tenues, arbitrage A-4) ; un geste est lié à **chaque** chantier auquel il peut se rattacher (celui de la session déposante vérifiée, celui du marqueur de sa copie, celui qu'il déclare) et le refus tient pour chacun ayant un enregistrement ; le contrôle est refait à la prise par l'exécuteur ; une phase qui redevient non validée retire les go de fusion non exécutés du chantier (`.ctdd/stories/ST-39/02_specs.md`, RG-ST39-2.1, 2.2, 1.9).

**RG-32.3 : Validation par geste** `@Invariant`
- **Réf AC :** [US-32/AC-32.3]
- **Expression formelle :** `exige_pilote(p) ∧ état(p) = à valider → un geste « décision » {a : valider, b : reprendre cette phase, puis une option par phase antérieure : y renvoyer}` adressé au pilote (catégorie : décision réelle). Renvoyer à `p_j` applique RG-32.5. `¬exige_pilote(p)` → la phase est validée quand une session d'un rôle de `p` rend le travail.

**RG-32.4 : Mesures par phase** `@Property` `[hors V1]` (sur-spécification, itération 3)
- **Réf AC :** [US-32/AC-32.4]
- **Simulateur nécessaire :** horloge + consommation simulée.
- **Expression formelle :** `∀ p validée : durée(p)` conservée par chantier, et `consommation(p)` quand l'outil d'exécution la rapporte (sinon marquée inconnue).

**RG-32.5 : Retour arrière** `@Invariant`
- **Réf AC :** [US-32] edge « retour arrière »
- **Expression formelle :** `rouvrir(c, p_k) → état(p_k) = en cours ∧ ∀ j > k : état(p_j) = fermée` (à revalider), historique conservé.

**RG-32.6 : Amender les phases** `@Invariant` [arbitrage 5 sur la spec formelle], F-15, sur-spécification (itération 3)
- **Réf AC :** [US-32/AC-32.5]
- **Expression formelle :** `amender(c, L)` est une action du pilote (RG-25.12) : elle **remplace la suite des phases non validées** de `c` par `L` (chaque phase avec ses `rôles` et son `exige_pilote`) ; les phases validées et l'historique sont inchangés ; la première phase de `L` passe `en cours`, les autres `fermée`. Revenir sur une phase validée passe par RG-32.5. Insertion fine, retrait d'une phase validée : après V1.
- **Cas d'erreur :** `L` vide alors qu'aucune phase n'est validée → refus.

**RG-32.7 : Fin du chantier** `@Property` F-15
- **Réf AC :** [US-32/AC-32.6], [US-28/AC-28.2]
- **État externe requis :** état de la revue principale du chantier dans la forge.
- **Simulateur nécessaire :** forge simulée (fusion par l'outil, fusion externe).
- **Expression formelle :** `terminé(c) ⇔ toutes les phases de phases(c) validées ∧ (c n'a pas de revue principale ∨ revue principale fusionnée)`. Revue fusionnée alors qu'une phase n'est pas validée → `terminé (hors cycle)` ∧ alerte « cycle contourné ». Dormance et réouverture d'un chantier abandonné : après V1 (RG-28.7).

#### Matrice de cas — US-32

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Codeur lancé avant plan validé | Erreur | lancer(c, codeur) | plan à valider | refus ; geste « valider le plan » | RG-32.2, RG-32.3 |
| 2 | Suite nominale | Nominal | valider chaque phase | — | phases ouvertes dans l'ordre | RG-32.1, RG-32.2 |
| 3 | Revue renvoie aux specs | Edge | option « renvoyer aux spécifications » | revue à valider | specs en cours, suivantes fermées, historique gardé | RG-32.3, RG-32.5 |
| 4 | Mesures `[hors V1]` | Nominal | — | phase validée | durée conservée, conso si rapportée | RG-32.4 |
| 5 | Go de fusion avant la revue | Erreur | go fusion | revue non validée | refus | RG-32.2 |
| 6 | Chantier sans phase « revue » | Nominal | dernière phase validée, revue fusionnée | phases amendées | terminé | RG-32.6, RG-32.7 |
| 7 | Agent retire l'avocat du diable | Erreur | amender par MCP | — | action absente du catalogue | RG-25.12, RG-32.6 |
| 8 | Fusion externe avant la revue | Edge | fusion dans la forge | code en cours | terminé (hors cycle), alerte | RG-32.7 |
| 9 | Amender les phases restantes | Nominal | amender(c, [code, revue]) | specs et plan validés, avocat du diable en cours | avocat du diable retiré, code en cours, revue fermée | RG-32.6 |
| 10 | Agent retire une phase de son fichier de cycle | Edge | commit qui modifie un fichier de cycle dans la branche | chantier en cours | phases(c) inchangées (jamais lues dans la branche) | RG-32.1 |
| 11 | Go de fusion, revue validée | Nominal | go fusion | toutes les phases validées | accepté | RG-32.2 |

**US-33 (compilateur C-TDD)** : hors V1 [ARB-DA 6] ; QD-5 est répondu (source externe, US-20). Non spécifiée tant que le compilateur n'a pas de dépôt [MANQUE-9].

### SPEC-US-34 : Traiter mes gestes un par un *(partie B, numéro provisoire)*
**Réf :** arbitrage QD-1 [ARB-12] ; douleurs 1, 2, 3, 5 ; US-9, US-13. L'US n'est pas encore écrite dans `01_story.md` [MANQUE-7] : règles dérivées des douleurs, toutes `[DÉRIVÉE]`. **Périmètre : V1.**

#### Règles métier formalisées

**RG-34.1 : Un seul geste courant** `@Invariant` [DÉRIVÉE]
- **Réf AC :** douleur 1
- **Expression formelle :** `courant = premier élément jouable de la pile du pilote, dans l'ordre de la pile (RG-9.1)` ; la vue de traitement n'en présente qu'un. Une insertion ne le déplace pas, sauf urgence (RG-9.7). Pile sans jouable → « n éléments attendent X ». L'ordre proposé n'agit qu'à travers RG-9.7 [CONFLIT-19].

**RG-34.2 : Question épinglée** `@Invariant` [DÉRIVÉE]
- **Réf AC :** douleurs 1, 5
- **Expression formelle :** au plus une question affichée à la fois ; une question ouverte (RG-13.5, geste « décision », lot de RG-21.6, « déjà fait ? ») reste épinglée jusqu'à sa réponse ; une arrivée ne la remplace pas. Elle ne masque jamais un élément urgent (RG-13.3) : celui-ci est présenté avec elle et annoncé (RG-34.4). Laquelle épingler : [RENVOI-6].

**RG-34.3 : Pile entière à la demande** `@Invariant` [DÉRIVÉE]
- **Réf AC :** douleur 2, RG-9.5
- **Expression formelle :** depuis la vue de traitement, la pile entière triée est consultable, sans troncature, avec le détail du score de chaque élément (RG-9.6).

**RG-34.4 : Saut de file annoncé** `@Property` [DÉRIVÉE]
- **Réf AC :** douleur 2
- **État externe requis :** arrivées d'éléments, réordonnancements, urgences.
- **Simulateur nécessaire :** flux d'éléments simulé + horloge.
- **Expression formelle :** `courant(t+) ≠ courant(t) sans action du pilote sur courant(t) → annonce explicite (quoi, pourquoi)` ; jamais de changement silencieux du geste courant. Les variations du score n'en provoquent pas hors insertion (RG-9.7).

**RG-34.5 : Seulement ce qui reste** `@Invariant` [DÉRIVÉE]
- **Réf AC :** douleur 3
- **Expression formelle :** la vue de traitement ne montre aucun élément fait ; ils restent dans l'historique. Le récapitulatif du soir est hors de ce cahier (B10).

#### Matrice de cas — US-34

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Plusieurs comptes rendus en parallèle | Nominal | 3 arrivées | question ouverte | question toujours épinglée | RG-34.2 |
| 2 | Urgence qui passe devant | Edge | élément urgent | courant = A, question épinglée | annonce, urgent présenté avec la question | RG-34.2, RG-34.4 |
| 3 | Rien de jouable | Edge | — | tout bloqué | « n attendent X » | RG-34.1 |
| 4 | Pile entière | Nominal | demande | — | pile triée complète, détail des scores | RG-34.3 |
| 5 | Geste fait | Nominal | fait | — | disparaît de la vue | RG-34.5 |
| 6 | Temps disponible qui baisse | Edge | 14 h → 14 h 05 | scores changent | aucun rang ni courant ne change, aucune annonce | RG-9.7, RG-34.4 |

## Dépendances identifiées

| Dépendance | Type | Description | Impact |
|-----------|------|-------------|--------|
| Stockage local durable (SQLite natif) [ARB] | Interne | Stockage transactionnel, résistant à l'arrêt brutal (RG-1.6), refus propre si disque plein (RG-1.7) | Bloquant (tout le cadre) |
| Stockage dans le navigateur (SQLite WASM + OPFS) [ARB] | Externe | Nécessaire pour l'usage hors ligne sur téléphone en PWA (RG-1.1, C-2.9) ; à valider par spike | Bloquant pour US-2 côté téléphone |
| Horloge par champ [ARB] | Interne | Estampilles totalement ordonnées, tie-break par appareil, causalité (CONFLIT-4, CONFLIT-5) | Bloquant pour US-2, RG-1.4 |
| Relais auto-hébergé | Externe (opéré par l'utilisateur) | Recopie des écritures chiffrées ; aucune lecture (RG-2.7, RG-2.8) | Bloquant pour US-2 seulement |
| Secret de chiffrement de l'utilisateur | Interne | Rend les données illisibles sur le relais ; partage entre appareils à définir | Bloquant pour US-2 |
| Google Calendar puis CalDAV [ARB] | Externe | Lecture d'occurrences datées (plusieurs agendas) ; écriture des blocs (un agenda) ; statut de réponse ; marqueur d'appartenance | Bloquant pour US-8, US-10 à US-13 |
| Adaptateur d'agenda (occurrences seulement) [ARB] | Interne | Le socle ne voit jamais une règle de récurrence | Bloquant pour US-8 |
| Protocole MCP | Externe | Surface assistant (RG-4.1) | Bloquant pour US-4 |
| Adaptateur de fournisseurs d'IA | Interne | Claude, GPT, Mistral, modèle local, derrière un seul réglage (RG-4.2, RG-4.3) | Bloquant pour US-18 ; non bloquant ailleurs |
| Planificateur système sur l'ordinateur | Externe | Exécuter le recalcul sans ouverture de l'outil (RG-13.6) | Bloquant pour AC-13.7 (CONFLIT-7) |
| Source des jours fériés | Externe ou agenda | RG-13.8 (AMB-7) | Non bloquant |
| Analyseurs syntaxiques (tree-sitter, parseur de Ruff) | Externe | Analyse Python déterministe, hors ligne (RG-15.1, RG-16.1) | Bloquant pour US-15, US-16 |
| Hébergeur de dépôt (GitHub d'abord) | Externe | Chaîne de vérification automatique (AC-15.1), page de la modification (RG-16.7) | Bloquant pour AC-15.1 (CI) et AC-16.4 ; non bloquant pour l'usage local |
| Fichier de décisions dans le dépôt [ARB] | Interne | Persistance des états de revue partagée entre relecteurs (RG-16.4) | Bloquant pour US-17 |
| Moteur de vérification (US-15) | Interne | Vérité terrain pour statut de couverture (RG-16.2) et preuves (RG-18.2) | Bloquant pour US-16, US-18 |
| Détection de secrets (pre-commit + protection à l'envoi) | Externe | RG-G9 ; protection côté hébergeur encore à activer | Non bloquant (geste de configuration) |
| Outil d'exécution d'agents (Claude Code d'abord, état réel par `claude agents --json --all`) | Externe | Lanceur à capacités déclarées (RG-26.5) : lancement avec modèle et copie, état réel, canal retour, bac à sable au choix ; une source parmi d'autres (RG-G10) | Bloquant pour US-26, US-30, US-32 ; non bloquant pour US-21 (dépôt par CLI/MCP, QD-2) |
| Authentificateur avec présence biométrique (Touch ID, passkey) [ARB-DA 2] | Externe (appareil du pilote) | Preuve de présence qui ouvre la fenêtre et confirme les go critiques (RG-25.11, RG-25.13) | Bloquant pour toute action du pilote (US-25) |
| Interface Leptos/WASM (PWA) servie en local par l'ordinateur [ARB-DA 3] | Interne | Seule surface des actions du pilote (RG-25.12), exposée sur l'adresse de bouclage seulement (RG-25.15) ; à avancer dans le plan, avant la synchronisation et le téléphone (au Planner) | Bloquant pour US-25 et pour toute la V1 du module agents |
| Exécuteur sur la machine exécutante | Interne | Exécution des gestes autorisés dans la copie de travail de la session, après contrôle de tête et de fichiers suivis (Q6 (b)), bail tenu par le groupe de processus de la commande, vérification des actions du pilote (RG-25.2, RG-25.4, RG-25.13, RG-26.6) | Bloquant pour US-25 |
| Dépôt de gestes par CLI/MCP [ARB-12 QD-2] | Interne | Seconde source dès la première story (RG-21.2) | Bloquant pour US-21 |
| Outils de référence (forge, chaîne d'intégration) | Externe | Rapprochement par la source (RG-23.1) ; version de l'objet relue à l'acceptation (RG-25.10) ; revue fusionnée, squash compris (RG-28.2, RG-32.7) | Bloquant pour US-23, US-25 (objets vérifiables) ; non bloquant ailleurs |
| Inventaire de la machine (git, Docker Compose, sessions) | Externe | Ressources par chantier, faits de récupérabilité (RG-28.1, RG-28.2) | Bloquant pour US-28, US-29 |
| Consommation et limites des fournisseurs | Externe | Peut ne pas être exposée (RG-31.6, RG-32.4) | Bloquant pour US-31 (hors V1) |
| Compilateur C-TDD de l'utilisateur | Externe (pas encore de dépôt) | US-33, source externe (QD-5 répondu) | Hors V1 |
| Recherche plein texte du stockage local (SQLite) [ARB-K] | Interne | Recherche sans IA dans la mémoire (RG-35.6) ; plongements après la V1 | Bloquant pour US-35 |
| Lecture git des dépôts locaux | Externe (sur la machine) | Tête d'une copie de travail ; empreinte du contenu d'un chemin dans une copie de travail (non commité compris) et à la tête d'une branche (RG-35.3, RG-35.13) | Bloquant pour la fraîcheur (AC-35.8) |
| Lanceur capable de brancher un serveur d'outils dans la session | Externe | Mémoire par défaut dans chaque session lancée (RG-26.7) ; sinon surveillée | Non bloquant (repli : ligne de commande) |

## Conflits et ambiguïtés

### Conflits

| # | Règles en conflit | Description | Résolution proposée |
|---|-------------------|-------------|---------------------|
| [CONFLIT-1] | RG-2.1 vs RG-6.1 | La fusion champ par champ peut produire un élément invalide : A passe un geste en engagement daté avec échéance, B efface l'échéance plus tard → engagement sans échéance. | Après fusion, revalider l'élément ; s'il est invalide, conserver l'état fusionné, le marquer invalide et poser une question à l'utilisateur (RG-G6), les valeurs écartées restant récupérables (RG-G7). |
| [CONFLIT-2] | RG-2.1 vs RG-9.1 | Deux réordonnancements concurrents fusionnés champ par champ peuvent donner deux éléments au même rang, ou un ordre qui ne reflète aucune intention. | Exiger que l'ordre reste total après fusion (départage déterministe des égalités) et signaler le conflit d'ordre comme tout conflit de synchronisation. |
| [CONFLIT-3] | RG-2.3 vs RG-2.1 | « La plus récente l'emporte, suppression ou modification » : la suppression porte sur la donnée, les estampilles sur les champs. Il faut fixer à quoi on compare l'estampille de suppression. | Comparer à l'estampille la plus récente parmi les champs de la donnée (RG-2.3). Une donnée « ressuscitée » retrouve ses effets dérivés (bloc). À valider. |
| [CONFLIT-4] | RG-2.1 (horloge) | « Dernière écriture » selon des horloges d'appareils décalées : une modification faite après en avoir vu une autre peut perdre si l'horloge de l'appareil retarde. | Exiger de l'horloge qu'une écriture faite en connaissance d'une autre soit estampillée après elle (causalité), avec départage par appareil. Choix de l'horloge renvoyé à l'architecture. |
| [CONFLIT-5] | AC-2.6 vs RG-2.1 | « L'utilisateur voit le résultat retenu » suppose de distinguer un conflit d'un écrasement normal ; comparer des estampilles ne suffit pas. | Définir le conflit comme deux écritures dont aucune n'a vu l'autre ; seuls ces cas sont signalés. Les écrasements séquentiels vont aux versions écartées sans signalement. |
| [CONFLIT-6] | AC-5.4 vs US-3 edge | AC-5.4 : un module désactivé n'apparaît pas en ligne de commande ; edge US-3 : un message explicite « module non activé ». | Absent de l'aide, de la complétion et du catalogue MCP ; si on l'appelle explicitement en ligne de commande, message « module non activé » et code d'échec (RG-3.7). |
| [CONFLIT-7] | AC-13.7 vs Hors-scope (application installable) et AC-2.4 | Le cahier ne couvre que l'usage par navigateur. Une PWA fermée ne peut pas lancer de recalcul. Le relais ne peut pas recalculer : il ne fait que recopier et ne lit rien. | Faire tourner le recalcul par le socle natif sur l'ordinateur (commande planifiée par le système), et au démarrage suivant si l'ordinateur était éteint. **À trancher par Quentin.** |
| [CONFLIT-8] | AC-1.2 vs AC-13.7 | AC-1.2 : agenda et IA ne sont contactés « qu'au moment où l'utilisateur les sollicite » ; le recalcul automatique lit l'agenda et y pose des blocs sans sollicitation. | Considérer la connexion d'un agenda comme une sollicitation durable pour la lecture et la pose de blocs lors des recalculs. Ne jamais solliciter un fournisseur d'IA automatiquement. À valider. |
| [CONFLIT-9] | AC-10.4 vs AC-12.1 | L'utilisateur peut glisser un bloc sur une réunion ; l'agenda fait foi, mais AC-10.4 interdit tout chevauchement. | Appliquer AC-10.4 aux seuls blocs placés par l'outil ; une position choisie par l'utilisateur est respectée et le chevauchement signalé. |
| [CONFLIT-10] | US-9 (cas nominal) vs AC-13.3 | « Remonte un sujet… voit son planning de la semaine se mettre à jour » alors que rien de planifié ne doit bouger. | Un réordonnancement n'agit que sur le placement des éléments non planifiés (au prochain placement) ; il ne déplace jamais un élément planifié. |
| [CONFLIT-11] | AC-10.6, AC-8.6 vs AC-11.2 | Reconnaître ses propres événements demande un marqueur ; un marqueur visible des collègues serait une information de plus. | Marqueur opaque, qui ne porte aucune information sur l'élément, placé si possible dans un champ invisible des invités. |
| [CONFLIT-12] | US-14/US-15 vs RG-G6 | Si la vérification lit le fichier d'invariants de la tête, un agent peut retirer ou affaiblir un invariant dans sa propre PR et passer la vérification. | Toute modification du fichier d'invariants est remontée comme décision structurelle à relire, quelle que soit la version lue. Version lue (base ou tête) : **à trancher par Quentin.** |
| [CONFLIT-13] | Arbitrage « persistance dans le dépôt » vs US-17 edge « historique réécrit » et RG-G7 | Les acceptations vivent dans la branche de la PR ; un push forcé de l'agent peut les effacer sans bruit. | Si le fichier de décisions de la tête perd des états de revue présents à l'itération précédente, le signaler explicitement. **À trancher par Quentin** (signalement seul, ou reconstitution). |
| [CONFLIT-14] | Arbitrage « persistance dans le dépôt » vs AC-16.1 | Le fichier de décisions, commité avec la PR, fait partie du diff et deviendrait lui-même une décision. | Exclure ce fichier de l'extraction et de la vérification (RG-16.5). |
| [CONFLIT-15] | US-16 edge « renommage cosmétique » vs RG-16.1 (catégorie API publique) | Renommer une fonction publique est un changement d'API, pas un geste cosmétique. | Cosmétique = mise en forme, commentaires, renommage de symboles non exportés. Un renommage d'API publique est une décision. À valider. |
| [CONFLIT-16] | Plan (« le code ne sort jamais ») vs AC-18.5 / AC-1.2 | Avec un fournisseur distant, la proposition d'invariants envoie le code au fournisseur. Le cadrage ne dit rien ; AC-1.2 l'autorise sur sollicitation. | AC-1.2 s'applique (envoi permis sur sollicitation) ; prévenir le mainteneur avant le premier envoi du code à un fournisseur distant. Le plan reste vrai avec un modèle local. À valider. |
| [CONFLIT-17] | AC-15.4 (« une modification qui viole ») vs AC-15.3 et US-18 edge (« adopter et doit alors corriger ») | Le verdict porte-t-il sur tout l'état résultant (les violations préexistantes font échouer) ou seulement sur les violations introduites ? | Verdict sur tout l'état résultant, ce qui va avec AC-15.3 (même code, même verdict) et avec l'edge US-18. **À trancher par Quentin.** |
| [CONFLIT-18] | US-19, RG-G2 (2026-12-05) vs `03_archi.md` | L'architecture place l'élément dans le planning (`plan::item`) et ne connaît que les modules `plan` et `diff` ; US-19 met l'élément et « bloque » au socle et ajoute le module agents. | Phase architecture : déplacer élément et relation dans le socle, ajouter le module `agents`. Aucun module ne lit l'espace d'un autre (RG-5.3 inchangé : l'élément est une donnée du socle). |
| [CONFLIT-19] | Fiche de la bande §3 (« jouables d'abord, puis ceux qui débloquent le plus ») vs RG-9.1 (ordre par rang de l'utilisateur), RG-G6 | Deux ordres : celui de la bande, automatique, et celui de la pile, choisi par l'utilisateur. | La pile fait foi : la vue de traitement prend les jouables dans l'ordre du rang ; « débloque » est affiché, jamais utilisé pour reclasser en silence. Un élément bas qui débloque beaucoup peut donner lieu à une question. **Tranché le 2026-12-05** (arbitrage 3 sur la spec formelle, [ARB-DA 4]) : ordre proposé par score (RG-9.6), qui ne change le rang qu'à l'insertion et sur « appliquer » (RG-9.7). |
| [CONFLIT-20] | AC-22.6 (caractères de contrôle retirés de tout texte affiché) vs AC-25.2 (on autorise exactement ce qui est affiché) | Retirer des caractères d'une commande fait différer ce qui est affiché de ce qui serait exécuté. | La commande d'un geste « à autoriser » n'est jamais retouchée : si elle contient un caractère de contrôle, le geste est refusé. Le retrait vaut pour les autres textes. |
| [CONFLIT-21] | US-23 edge « geste rouvert » vs RG-6.2 et [AMB-10] | Le retour de `fait` à `actif` n'est pas défini. | Autoriser `fait → actif` quand l'auteur est la source qui détient l'état de l'objet, avec alerte et trace ; le retour par l'utilisateur reste [AMB-10]. |
| [CONFLIT-22] | AC-24.4 (geste renvoyé à un agent, hors de la pile du pilote) vs RG-9.1 (pile = tous les éléments actifs) | Un geste renvoyé reste actif mais ne doit plus être dans la pile du pilote. | Ajouter un destinataire à l'élément : pile du pilote = éléments actifs dont il est destinataire. Les éléments existants ont le pilote pour destinataire. |
| [CONFLIT-23] | US-25 edge « la première réponse appliquée fait foi » vs arbitrage « dernière écriture gagne » (CONFLIT-4/5) | Deux réponses hors ligne sur deux appareils : la fusion par champ garde la dernière, l'US veut la première, et une seule exécution. | Les réponses sont des événements ajoutés, pas des champs écrasés ; l'appareil qui exécute (celui des sessions) applique la première qu'il reçoit, signale l'autre. **Tranché le 2026-12-05** (arbitrage 4) : RG-25.9, machine exécutante RG-26.6. |
| [CONFLIT-24] | AC-29.2 (un seul écrivain) vs synchronisation sans coordination (RG-2.1) | Deux appareils déconnectés peuvent chacun accorder la même ressource. | Les ressources sont locales à la machine des sessions : seule cette machine accorde et libère ; les autres appareils voient. Retenue : machine exécutante du chantier (RG-26.6). |
| [CONFLIT-25] | US-32 (besoin → spécifications → avocat du diable → plan → code → revue) vs le cycle pratiqué dans ce dépôt (architecture, plan, puis avocat du diable sur le plan ; squelette ; revue) | La liste d'US-32 ne correspond pas au cycle effectivement suivi. | Liste paramétrable par chantier, défaut = cycle du dépôt. **Tranché le 2026-12-05** (arbitrage 5, réponse Q4) : RG-32.1 (liste stockée dans OpenArbitre, défaut réglé par le pilote), amendement par le pilote RG-32.6, fin RG-32.7. |
| [CONFLIT-26] | INV-10 (`catalogue(GUI) ⊆ catalogue(CLI) ⊆ catalogue(MCP)`) et QD-2 (les agents déposent par CLI/MCP) vs RG-G12 (seul le pilote autorise) | Si « autoriser » est une action du catalogue, un agent peut s'autoriser lui-même par MCP ou CLI. | Classe d'actions « réservées au pilote » (autoriser, approuver, déclarer fait, trancher, libérer une ressource, accord de rendu) absentes du catalogue MCP et refusées à la CLI hors confirmation que l'agent ne peut pas produire. **Tranché le 2026-12-05** (arbitrage 6, [ARB-DA 2, 3]) : liste fermée RG-25.12, interface seule, vérification par la machine exécutante RG-25.13. |
| [CONFLIT-27] | RG-25.12 (actions du pilote par l'interface seule) vs INV-10, AC-3.1, AC-4.1 et le contrat de parité gelé en ST-04 (CONTRIBUTING, « Frozen contract ») | Des actions de l'interface absentes de la CLI violent la parité. | **Amendement du socle** : `catalogue(GUI) \ actions_pilote ⊆ catalogue(CLI) ⊆ catalogue(MCP)` (RG-3.1, RG-4.1, AC-3.1, AC-4.1 amendés). Le test de parité générique et la note du contrat gelé sont à amender par le Planner. |
| [CONFLIT-28] | RG-19.1 (types d'élément), RG-9.1 (pile = éléments actifs), RG-19.4, RG-9.6 vs US-35 (une connaissance est une nouvelle sorte d'élément, [ARB-K]) | Une connaissance active entrerait dans la pile, le score et `débloque`. | RG-19.1 amendée (type `connaissance`) ; une connaissance n'entre dans aucune pile, ni dans `jouable`, `débloque` ou le score ; `bloque` et `partie_de` ne la touchent pas (RG-35.1). |
| [CONFLIT-29] | RG-19.1 (arêtes `bloque`, `partie_de` du socle) vs RG-35.8 (arêtes du socle décrites dans la TBox) | La TBox décrit des arêtes que le socle traite par ses propres règles. | En V1, la TBox **décrit** `bloque` et `partie_de` (gelées) sans rien changer à RG-19.3 à RG-19.9 ; aucune arête typée de la mémoire n'a d'effet sur la jouabilité. L'unification des deux graphes vient après la V1. |
| [CONFLIT-30] | RG-25.12 (réglages du pilote, liste fermée) vs RG-35.2 (projets et environnement) | La clé d'environnement fonde l'isolation future (B11) ; une session pourrait déplacer un dépôt d'environnement. | « Projets et leur environnement » ajoutés aux réglages de RG-25.12 (action du pilote). |
| [CONFLIT-31] | RG-20.7 (une source ne clôt jamais une question adressée au pilote) vs RG-35.12 (une session qui corrige ou retire fait disparaître la contradiction) | Une session lève, indirectement, une question du pilote. | La question devient « levée par <auteur> » (retirée, alerte), jamais « tranchée » : même régime que « retiré par l'agent » ; la trace suffit dans le modèle de menace. |

### Ambiguïtés

| # | Règles concernées | Description | Résolution proposée |
|---|-------------------|-------------|---------------------|
| [AMB-1] | RG-8.2, Hypothèse « journée entière » | Un événement « journée entière » qui n'est pas une absence (anniversaire, rappel) ramènerait la capacité à 0. | Ne mettre à 0 que les journées entières marquées occupé ou absence. À valider. |
| [AMB-2] | RG-8.1 | Statuts « peut-être », « sans réponse », événements marqués « disponible » : comptés ou non ? | [À DÉFINIR] au cycle de US-8. |
| [AMB-3] | RG-8.3 vs RG-10.2 | Un geste de 10 min compte 10 min de charge, mais réserve 30 min dans l'agenda. | Charge = durées des éléments (lecture littérale d'AC-8.3). |
| [AMB-4] | RG-8.3 | Un élément fait dans la journée sort-il de la charge du jour ? | Oui (seuls les actifs comptent). À valider. |
| [AMB-5] | RG-13.1 | Jours candidats : le jour d'exécution inclus ? jusqu'au vendredi seulement ? | Du jour d'exécution au vendredi inclus. |
| [AMB-6] | RG-13.4 | Le recalcul du matin place-t-il les éléments créés en cours de semaine ? AC-13.2 ne le dit pas. | Oui, selon RG-13.1, sur les jours restants de la semaine. À valider. |
| [AMB-7] | RG-13.8 | D'où vient la connaissance d'un lundi férié ? | Uniquement de l'agenda (absence, journée entière) dans ce cycle ; pas de calendrier national. À valider. |
| [AMB-8] | RG-8.2, RG-6.3 | Fuseau horaire et limites de jour (voyage, heure d'été). | Fuseau local de l'utilisateur au jour considéré. À valider. |
| [AMB-9] | RG-7.5 | Les durées proposées des éléments existants sont-elles recalculées après une correction ? (AC-7.3 dit « éléments suivants ».) | Non : une durée proposée, une fois attribuée, ne change pas en silence. |
| [AMB-10] | RG-6.2, RG-G7 | Un élément fait peut-il redevenir actif ? Une suppression faite par l'utilisateur est-elle récupérable ? | [À DÉFINIR] au cycle de US-6. |
| [AMB-11] | RG-4.6 | « Déplacer » = changer le jour planifié, le rang, ou les deux ? Comment reconnaître l'assistant quand il passe par la ligne de commande ? | Les deux ; l'auteur « assistant » = action reçue par la surface MCP. |
| [AMB-12] | RG-5.2 | L'activation d'un module est-elle propre à l'appareil ou synchronisée ? Les données d'un module désactivé continuent-elles à se synchroniser ? | Activation propre à l'appareil ; données toujours synchronisées. À valider. |
| [AMB-13] | RG-4.5 | Délai au-delà duquel un modèle est « trop lent ». | [À DÉFINIR] au cycle de US-4. |
| [AMB-14] | RG-14.6 | Frontière d'import directe ou transitive ? Comment reconnaître une « valeur qui relève d'une notion » en Python non annoté ? | Directe en v1 (cas nominal « directement ») ; critère de type du domaine [À DÉFINIR] au cycle de US-14. |
| [AMB-15] | RG-15.5 | Un fichier invalide qui tombe dans la portée d'un invariant pourrait cacher une violation. | Échec si le fichier est dans la portée d'au moins un invariant, simple mention sinon. À valider. |
| [AMB-16] | RG-3.5, RG-15.3 | Une violation et une erreur d'outil (fichier d'invariants mal formé) ont-elles le même code de retour ? | Codes distincts, pour que la CI distingue « code non conforme » de « outil cassé ». |
| [AMB-17] | RG-17.1, RG-17.2 | Composition de l'identité d'une décision ; un décalage de lignes compte-t-il comme une modification ? | [À DÉFINIR] au cycle de US-17 ; le décalage seul ne compte pas. |
| [AMB-18] | RG-16.2 | Définition de « respecte » / « viole » / « non couverte » pour une décision. | `viole` si une violation tombe sur ses emplacements ; `respecte` si un invariant couvre ses emplacements sans violation ; `non couverte` sinon. À valider. |
| [AMB-19] | RG-16.4 | Le rejet d'une décision a-t-il un effet (bloquer la fusion, faire échouer la CI) ou n'est-il qu'un signal ? | [À DÉFINIR] au cycle de US-16. |
| [AMB-20] | RG-17.4 | « Rejetée qui réapparaît » : après une absence, ou toujours présente ? | Après une absence (RG-17.4) ; une décision rejetée restée présente garde l'état « rejetée ». |
| [AMB-21] | RG-1.6 | « Confirmée » = l'outil a dit à l'utilisateur que la modification est faite, quelle que soit la surface. | Retenue telle quelle. |
| [AMB-22] | RG-10.7, RG-13.7 | Plusieurs appareils peuvent recalculer, poser des blocs et créer des questions en parallèle → doublons. | Au plus un bloc par élément, un bloc quotidien par jour, une question par situation, quel que soit l'appareil. |
| [AMB-23] | RG-19.5 | Création locale d'une arête qui ferme une boucle : refusée ou acceptée et signalée ? | Refusée à la création locale, acceptée et signalée si elle vient d'une fusion ou d'une source. Retenue (RG-19.5). `partie_de` en V1 est de profondeur 1, donc sans boucle (RG-19.7) ; `remplace` après V1. |
| [AMB-24] | RG-19.6, RG-5.4 | Un bloqueur actif d'un module désactivé, invisible, bloque-t-il encore ? | Oui : on ne présente jamais comme jouable un élément réellement bloqué ; affiché « bloqué (module désactivé) ». À valider. |
| [AMB-25] | RG-20.3 | Retrait d'une source : que deviennent ses éléments ? | Conservés, marqués « source retirée », non à jour (RG-G7). À valider. |
| [AMB-26] | RG-21.1 | Correspondance forme du geste → type d'élément. | « à autoriser » et « à la main » → `geste` ; « décision » → `décision en attente`. À valider. |
| [AMB-27] | RG-22.2 | Adresse obligatoire pour une action « à la main » hors web (messagerie, e-mail, cités par la fiche §1) ? | Obligatoire comme le dit AC-22.2 ; à confirmer pour les actions hors web. |
| [AMB-28] | RG-23.2 | Quels gestes non lisibles entrent dans la question « déjà fait ? » ? Tous les gestes « à la main » y tomberaient dès leur création. | Seuls les gestes non lisibles déjà présentés au pilote lors d'une vue précédente (reportés). À valider. |
| [AMB-29] | RG-25.4 | Une exécution échouée consomme-t-elle l'autorisation ? | **Tranché le 2026-12-05** [ARB-DA 5] : un échec consomme l'autorisation seulement sur une cible critique. Issue inconnue (réponse Q2, itération 2) : sur cible non critique, relançable sans le pilote ; sur cible critique, consommée, le pilote tranche (RG-25.4). |
| [AMB-30] | RG-24.1, RG-G11 | L'outil vérifie la présence et la cohérence de la catégorie, pas sa véracité : une session peut déclarer « console tierce » à tort. | Le renvoi par le pilote (RG-24.4) corrige ; le taux de renvoi par session est mesuré et affiché. À valider. |
| [AMB-31] | RG-27.2 | D'où vient le lien entre une session reprise et l'ancienne ? | Du lanceur (capacité `reprendre`), sinon d'un rattachement par le pilote (RG-27.2). |
| [AMB-32] | RG-29.2, RG-G11 | L'exclusion ne vaut que pour ce qui passe par l'outil ; un agent qui écrit directement un fichier la contourne. | Limiter RG-29.2 aux ressources dont l'accès passe par l'outil (copies de travail créées par lui, verrous demandés) ; lister les autres comme non protégées. À valider. |
| [AMB-33] | RG-30.5, RG-1.3, RG-2.8 | Clés des fournisseurs (BYOK) : propres à l'appareil ou synchronisées ? Incluses dans l'export intégral (AC-1.3) ? | Propres à l'appareil, jamais synchronisées, exclues de l'export. À valider. |
| [AMB-34] | RG-31.3 | Après une bascule, la session revient-elle au modèle principal à la levée de la limite ? | Oui, à la frontière de tâche suivante, et le retour est visible (RG-31.4). |
| [AMB-35] | RG-32.2, RG-G11 | Où s'exerce le refus d'une phase non ouverte : au démarrage d'une session de rôle « codeur », à l'écriture dans la copie de travail, à la proposition de modification ? | Tenu au lancement (rôle hors de la phase courante refusé) et à l'exécution d'un geste de fusion (RG-32.2). |
| [AMB-36] | Glossaire | « Portée » désigne déjà les fichiers couverts par un invariant de dépôt. | Le module agents dit « portée d'exécution ». |
| [AMB-37] | RG-20.2 | Objet supprimé à la source (pas clos) : élément `fait` ou `supprimé` ? | `supprimé`, auteur = source, récupérable (RG-G7). Retenu dans RG-20.2. |
| [AMB-38] | RG-22.1, RG-25.4, RG-25.11 | La cible et la portée sont déclarées par la session (un `gh pr close` déclaré `fusion`, N-15) : une session peut déclarer « préproduction » pour une commande qui touche la production, et échapper au régime critique. | L'outil ne vérifie pas la véracité (comme [AMB-30]) : commande et cible sont affichées et signées ensemble ; une commande qui nomme une cible critique connue (nom de contexte, de projet) est rattachée d'office à cette cible. À valider au cycle de US-25. |
| [AMB-39] | Glossaire, RG-35.2, RG-35.8 | « Portée » désigne déjà les fichiers d'un invariant ([AMB-36]) et le niveau d'effet d'un geste ; le vocabulaire des ontologies dit « range ». | La mémoire dit « portée » pour `(projet, environnement)` et « codomaine » pour le range d'une relation. |
| [AMB-40] | RG-35.13 | Révision de référence de la fraîcheur pour qui lit sans copie de travail (pilote, assistant). | Tête de la branche par défaut du clone local, dans le dépôt du chemin ([Q-K2] tranchée, RG-35.13). |
| [AMB-41] | RG-35.8, B11 | Une TBox pour toute l'installation, par environnement, ou par projet ? Des noms de classes peuvent porter des informations de l'employeur. | **Tranchée par [Q-K6]** : une seule TBox, commune à tous les environnements ; l'ABox reste cloisonnée par portée ; une promotion ne porte que la définition du type (RG-35.8, RG-35.10). |
| [AMB-42] | RG-35.10 | Seuil `N_promo` et ce qu'on compte (auteurs distincts ou usages). | Auteurs distincts vérifiés ou utilisateur (RG-35.3), comptés dans une portée ; `N_promo` = 3 proposé ; à fixer au cycle de la story. |

### Manques (absents du cahier, présents dans le plan ou nécessaires)

| # | Source | Description | Résolution proposée |
|---|--------|-------------|---------------------|
| [MANQUE-1] | Plan, brique 2 | Harnais d'évals (PR d'agents, violations = labels, rappel et précision de l'extracteur, 30–50 cas annotés) : aucune US. | Outil de développement, pas fonction produit : au Planner de l'inscrire comme tâche de la partie C. À confirmer par Quentin. |
| [MANQUE-2] | Plan, « Multi-repo : extends dès le départ » | Héritage d'un dépôt de règles d'organisation : aucune US. | Hors v1 ; à confirmer : « dès le départ » vise-t-il seulement la forme du fichier d'invariants ? |
| [MANQUE-3] | Plan, « Skill d'onboarding » | Les 5 à 8 questions triées par impact absentes d'US-18. | À ajouter à US-18 ou à écarter, par Quentin. |
| [MANQUE-4] | Plan, Risques | Filtrage du bruit de l'extracteur (frontières, types du domaine) et mesure de précision : aucune AC. | Lié à MANQUE-1. |
| [MANQUE-5] | US-7 edge | Valeurs des durées par défaut par type. | [À DÉFINIR] au cycle de US-7. |
| [MANQUE-6] | US-2 edge | Le cahier protège la lecture sur le relais, pas l'intégrité (altération ou rejeu par un tiers). | Exiger qu'une donnée altérée sur le relais soit rejetée par les appareils. À valider. |
| [MANQUE-7] | QD-1 [ARB-12] | L'US de la partie B « traiter mes gestes un par un » n'est pas écrite dans `01_story.md`. | Règles provisoires en SPEC-US-34, toutes [DÉRIVÉE] ; écrire l'US (et lui donner son numéro) au cycle de la première story du module agents. |
| [MANQUE-8] | Priorités du 2026-12-05 | Le graphe des dépendances est « plus riche que la seule relation bloque » ; les autres sortes d'arêtes ne sont pas définies. | **Clos** : `bloque` et `partie_de` en V1 (arbitrage 2, `remplace` reporté par la réponse Q5), règles RG-19.7 et RG-19.9. |
| [MANQUE-9] | QD-5 | US-33 (compilateur C-TDD) : question ouverte non reformulée. | QD-5 répondu (source externe) ; US-33 hors V1 [ARB-DA 6], spécifiée quand le compilateur aura un dépôt. |
| [MANQUE-10] | QD-2, US-21 | Identité de celui qui dépose un geste par CLI/MCP : rien n'empêche un agent de déposer au nom d'une autre session. | **Clos** : identité donnée au lancement, sinon « déposant non vérifié » (RG-21.10). |
| [MANQUE-11] | US-35, AC-26.6 | Le cahier n'avait pas de notion de projet ; la mémoire en a besoin pour sa portée. | Projet déclaré par le pilote (RG-35.2) ; forme à trancher par [Q-K1]. |

### Renvois au cycle de chaque story (aucune option proposée)

| # | Question | Story |
|---|----------|-------|
| [RENVOI-1] | Élément plus long qu'une journée | US-7, US-10, US-13 |
| [RENVOI-2] | Créneau insuffisant (capacité suffisante, aucun créneau continu) | US-10 |
| [RENVOI-3] | Bloc supprimé ou redimensionné à la main dans l'agenda | US-12 |
| [RENVOI-4] | Sujet public par défaut | US-11 |
| [RENVOI-5] | Bloc des petits gestes (heure, taille maximale ; bloc vide ; bloc déplacé à la main) | US-10, US-12 |
| [RENVOI-6] | Ordre et expiration des questions | US-13 |
| [RENVOI-7] | Heure du recalcul et de la planification hebdomadaire | US-13 |
| [RENVOI-8] | Plage de travail (réunions hors horaires, placement des blocs dans la journée) | US-8, US-10 |
| [RENVOI-9] | Taille maximale d'une modification pour decision diff | US-16 |
| [RENVOI-10] | Deux sources qui décrivent le même objet (fusion ou doublon signalé) | US-20 |
| [RENVOI-11] | Seuils laissés « à fixer en spécification » : longueur de commande `L_max`, âges de lecture `A_source` et `A_session`, durée de fenêtre `W` (défaut 15 min, arbitré), durée maximale d'exécution `D_exec`, plafond de sessions par chantier `N_sessions`, seuil de promotion `N_promo` (US-35), inactivité d'un chantier `D_inactif`, durée de tenue `D_tenue`, seuil d'avertissement `θ`, estimation de l'échéance d'une limite (valeurs proposées dans les règles) | US-20 à US-31 |

### Règles globales non formalisables en règle produit
- **RG-G1** (ordre de développement) : contrainte de découpe, à porter par le Planner.
- **RG-G8** : *retirée le 2026-12-05* (garde-fou des 10 entretiens levé, l'outil sert d'abord son auteur). Numéro conservé pour la traçabilité.
- **RG-G10** (indépendance vis-à-vis de l'outil d'agents) : formalisée par RG-21.2, RG-26.1, RG-26.5 (un lanceur par outil).
- **RG-G11** (par construction, pas par consigne) : critère de revue des règles du module agents, **dans le modèle de menace** (agents semi-fiables, erreurs et traçabilité) ; chaque règle est tenue ou surveillée selon les capacités de l'outil d'exécution (RG-26.5). Limites relevées : [AMB-30], [AMB-32], [AMB-38] et le risque résiduel du modèle de contrôle.
- **RG-G12** (l'humain autorise, l'agent exécute) : formalisée par RG-25.2, RG-25.3, RG-25.10 à RG-25.15 et RG-20.7 ; surfaces : [CONFLIT-26], [CONFLIT-27]. Tenue contre les erreurs, pas contre un agent malveillant du même compte (risque accepté).
- **RG-G9** (public, Apache 2.0, aucun secret) : hygiène du dépôt, tenue par pre-commit et la protection côté hébergeur, pas par une règle du produit.

## Invariants candidats (synthèse C-TDD)

### @Invariant (stateless, bloquant)
- `INV-1` : `import(∅, export(S)) ≡ S` [CLASSIFICATION À VALIDER] — source : RG-1.3
- `INV-2` : `import(T, export(S)) = fusion(T, S)` — source : RG-1.4
- `INV-3` : fichier d'import invalide → état inchangé — source : RG-1.5
- `INV-4` : fusion d'un champ = plus grande estampille, départage déterministe — source : RG-2.1
- `INV-5` : fusion commutative, associative, idempotente — source : RG-2.2
- `INV-6` : `supprimée(d) ⇔ t_s(d) > max_f t(d,f)` — source : RG-2.3
- `INV-7` : toute valeur écartée par une fusion est récupérable ; un conflit est signalé — source : RG-2.4
- `INV-8` : aucun relais par défaut ; sans relais, outil complet — source : RG-2.7
- `INV-9` : contenu envoyé au relais indéchiffrable sans le secret de l'utilisateur [CLASSIFICATION À VALIDER] — source : RG-2.8
- `INV-10` : `catalogue(GUI) \ actions_pilote ⊆ catalogue(CLI) ⊆ catalogue(MCP)`, effets identiques ; `actions_pilote ∩ catalogue(CLI) = ∅` (amendement du socle, CONFLIT-27) — source : RG-3.1, RG-4.1
- `INV-11` : `arbitre plan` → planning, `arbitre diff` → decision diff — source : RG-3.2
- `INV-12` : commande mal formée → usage, état inchangé, code ≠ succès — source : RG-3.3
- `INV-13` : sortie humaine et sortie structurée équivalentes — source : RG-3.4
- `INV-14` : échec → code ≠ succès — source : RG-3.5
- `INV-15` : module non activé appelé → message, code ≠ succès, état inchangé — source : RG-3.7
- `INV-16` : `{Claude, GPT, Mistral, local} ⊆ fournisseurs_sélectionnables` — source : RG-4.2
- `INV-17` : `¬requiert_IA(f) → disponible(f)` sans fournisseur — source : RG-4.4
- `INV-18` : suppression ou déplacement via MCP → historique (date, « assistant ») — source : RG-4.6
- `INV-19` : action invalide → refus, état inchangé — source : RG-4.7
- `INV-20` : tout sous-ensemble de modules activés fonctionne seul — source : RG-5.1
- `INV-21` : désactiver puis réactiver conserve les données — source : RG-5.2
- `INV-22` : un module ne lit ni n'écrit les données d'un autre — source : RG-5.3
- `INV-23` : module désactivé absent de l'interface, de l'aide CLI et du catalogue MCP — source : RG-5.4
- `INV-24` : données importées d'un module désactivé conservées, visibles à l'activation — source : RG-5.5
- `INV-25` : `valide(e)` (intitulé, type, engagement → échéance) — source : RG-6.1
- `INV-26` : transitions de statut ; fait → hors pile, dans l'historique — source : RG-6.2
- `INV-27` : définition de `en_retard` — source : RG-6.3
- `INV-28` : même entrée, même résultat sur toutes les surfaces — source : RG-6.4
- `INV-29` : `durée > 0` — source : RG-7.1
- `INV-30` : tout nouvel élément a une durée, origine `proposée`, sans IA — source : RG-7.2
- `INV-31` : correction → origine `fixée` ; une durée fixée n'est jamais réécrite par une proposition — source : RG-7.3
- `INV-32` : sans correction semblable → `défaut(type)` — source : RG-7.4
- `INV-33` : `semblable ⇒ même type ∧ proximité ≥ seuil`, déterministe, sans IA [CLASSIFICATION À VALIDER] — source : RG-7.6
- `INV-34` : réunion comptée ⇔ en lecture ∧ non déclinée ∧ non de l'outil ∧ non journée entière — source : RG-8.1
- `INV-35` : formule de capacité (union des intervalles, plancher 0, week-end et absence à 0) — source : RG-8.2
- `INV-36` : `charge(d) = Σ durées des actifs planifiés en d` — source : RG-8.3
- `INV-37` : `déborde ⇔ charge > capacité`, excès exposé sur toutes surfaces — source : RG-8.4
- `INV-38` : pile = actifs stockés (inconnus compris), ordre total strict — source : RG-9.1
- `INV-39` : déplacer(e, p) ne change que la position de e — source : RG-9.2
- `INV-40` : chaque élément expose type, durée+origine, échéance, jour, marque non planifié — source : RG-9.3
- `INV-41` : pile entière sans troncature ; pile vide → message — source : RG-9.5
- `INV-42` : un bloc par élément ≥ 30 min, de durée = durée de l'élément — source : RG-10.1
- `INV-43` : `P(d) ≠ ∅ → un bloc quotidien de max(30, Σ)` — source : RG-10.2
- `INV-44` : bloc placé par l'outil ∩ réunion comptée = ∅ — source : RG-10.3
- `INV-45` : bloc : occupé, « Focus — » + sujet affiché — source : RG-11.1
- `INV-46` : contenu visible = titre, début, fin, occupé — source : RG-11.2
- `INV-47` : sujet public indépendant de l'intitulé — source : RG-11.3
- `INV-48` : titre du bloc quotidien constant, sans intitulé de geste — source : RG-11.4
- `INV-49` : sans sujet public, titre ≠ « Focus — » + intitulé — source : RG-11.5
- `INV-50` : prise en compte d'un déplacement → seul `jour_planifié(e)` change — source : RG-12.2
- `INV-51` : déplacement vers un jour à capacité 0 → accepté, « hors capacité » — source : RG-12.4
- `INV-52` : déplacement après l'échéance → accepté, en retard — source : RG-12.5
- `INV-53` : placement au premier jour qui suffit, par rang ; sinon avertissement — source : RG-13.1
- `INV-54` : planification et recalcul ne changent aucun jour déjà planifié — source : RG-13.2
- `INV-55` : définition de `urgent` ; urgent non planifié → question, pas de placement — source : RG-13.3
- `INV-56` : recalcul idempotent ; une question par situation — source : RG-13.7
- `INV-57` : planification hebdo au premier jour travaillé non chômé — source : RG-13.8
- `INV-58` : invariants de dépôt lus dans le fichier versionné du dépôt — source : RG-14.1
- `INV-59` : nom, description, règle d'une famille v1 aux paramètres valides — source : RG-14.2
- `INV-60` : fichier mal formé → refus total, invariant fautif et raison — source : RG-14.3
- `INV-61` : noms uniques — source : RG-14.4
- `INV-62` : portée vide → avertissement, verdict inchangé — source : RG-14.5
- `INV-63` : sémantique des trois familles v1 — source : RG-14.6
- `INV-64` : vérification sans IA ni réseau [CLASSIFICATION À VALIDER] — source : RG-15.1
- `INV-65` : vérification déterministe (verdict et rapport) — source : RG-15.2
- `INV-66` : `échec ⇔ violation ∨ fichier mal formé` ; violation → nom, description, fichier, ligne — source : RG-15.3
- `INV-67` : langage non pris en charge → « non vérifié », verdict inchangé — source : RG-15.4
- `INV-68` : fichier invalide → « non vérifiable » — source : RG-15.5
- `INV-69` : pas de fichier d'invariants → succès + mention — source : RG-15.6
- `INV-70` : décisions structurelles déterministes, sans IA ; chaque décision : résumé, catégorie, origine, emplacements — source : RG-16.1
- `INV-71` : statut de couverture issu de la seule vérification déterministe — source : RG-16.2
- `INV-72` : décision IA marquée, sans effet sur verdict ni code de retour — source : RG-16.3
- `INV-73` : état de revue par décision, persisté dans le fichier de décisions — source : RG-16.4
- `INV-74` : le fichier de décisions ne produit pas de décision — source : RG-16.5
- `INV-75` : modification cosmétique → aucune décision + message — source : RG-16.6
- `INV-76` : identité de décision calculée sur le contenu — source : RG-17.1
- `INV-77` : écart = ajoutées, retirées, modifiées par identité — source : RG-17.2
- `INV-78` : acceptée inchangée non re-présentée ; modifiée → à relire — source : RG-17.3
- `INV-79` : rejetée qui réapparaît → signalée — source : RG-17.4
- `INV-80` : écart indépendant de l'historique ; première itération → toutes nouvelles — source : RG-17.5
- `INV-81` : contre-exemples d'un candidat = violations de la vérification ; preuves comptées sans IA — source : RG-18.2
- `INV-82` : le fichier d'invariants n'est écrit que par une adoption explicite — source : RG-18.3
- `INV-83` : invariant adopté vérifié comme tout invariant, sans IA — source : RG-18.4
- `INV-84` : dépôt trop petit → message, aucun candidat — source : RG-18.6
- `INV-85` : forme commune de l'élément (statut stocké actif/fait/supprimé, destinataire), créateur obligatoire, RG-6.1 et RG-6.2 au socle — source : RG-19.1
- `INV-86` : créateur exposé sur toute surface — source : RG-19.2
- `INV-87` : `jouable(e) ⇔ actif ∧ bloqueurs_actifs = ∅ ∧ hors boucle`, un bloqueur inconnu bloque — source : RG-19.3
- `INV-88` : `débloque(e)` = atteignables actifs par « bloque », chacun compté une fois — source : RG-19.4
- `INV-89` : éléments d'une boucle non jouables, boucle signalée, rien supprimé ; arête fermant une boucle refusée localement — source : RG-19.5
- `INV-90` : désactiver un module conserve ses éléments et relations — source : RG-19.6
- `INV-91` : origine (source, objet) ; au plus un élément non supprimé par objet — source : RG-20.1
- `INV-92` : comportement d'un module indépendant de l'identité des sources [CLASSIFICATION À VALIDER] — source : RG-20.3
- `INV-93` : objet mal formé refusé seul, le lot passe — source : RG-20.6
- `INV-94` : geste = élément, créateur agents, outil et session en origine — source : RG-21.1
- `INV-95` : module agents complet sans Claude Code ; ≥ 2 sources d'agents — source : RG-21.2
- `INV-96` : intitulé d'une ligne, non réduit à des identifiants (critère décidable) — source : RG-21.3
- `INV-97` : débloque et session exposés — source : RG-21.4
- `INV-98` : compte rendu → un élément par point restant, rien sinon, rejouable sans doublon, clé (chantier, point) — source : RG-21.5
- `INV-99` : questions de fin de phase en un lot unique, parent de ses questions — source : RG-21.6
- `INV-100` : forme inconnue → refus visible en alerte ; vaut pour tout refus à l'entrée — source : RG-21.9
- `INV-101` : « à autoriser » ⇒ commande, portée connue (production par défaut), cible (défaut : le dépôt) ; brouillon/préproduction seulement pour une opération engageante ; cible critique ⇒ production ; fusion ⇒ principal = revue — source : RG-22.1
- `INV-102` : « à la main » ⇒ 2 à 4 étapes, adresse ; adresse invalide → retirée + alerte — source : RG-22.2
- `INV-103` : « décision » ⇒ question, ≥ 2 options lettrées depuis a — source : RG-22.3
- `INV-104` : aucun champ de justification ; contenu ⊆ commande/étapes/options, portée, cible, objets, catégorie, débloque, adresse — source : RG-22.4
- `INV-105` : commande d'une ligne, `≤ L_max` — source : RG-22.5
- `INV-106` : adresse https stricte ; caractères de contrôle retirés des textes ; commande jamais retouchée — source : RG-22.6
- `INV-107` : au plus une question « déjà fait ? », sur tous les non vérifiables candidats (tous appareils confondus : `[après synchro]`) — source : RG-23.2
- `INV-108` : objet secondaire clos → geste signalé ; objet principal clos → geste fait — source : RG-23.3
- `INV-109` : « fait » du pilote sur « à la main » → fait, sans réserve — source : RG-23.4
- `INV-110` : âge de lecture affiché ; pile vide avec une source périmée → « non à jour » ; l'âge ne motive aucun refus à l'affichage — source : RG-23.5
- `INV-111` : destinataire pilote ⇒ catégorie dans la liste fermée — source : RG-24.1
- `INV-112` : cohérence forme / catégorie — source : RG-24.2
- `INV-113` : catégorie affichée — source : RG-24.3
- `INV-114` : renvoi → destinataire agent, actif, hors pile du pilote, conservé — source : RG-24.4
- `INV-115` : geste mixte → part pilote distincte qui bloque la part agent — source : RG-24.5
- `INV-116` : actions du geste depuis la vue de l'interface, sans recopie — source : RG-25.1
- `INV-117` : exécuter ⇒ empreinte (commande, portée, cible, dépôt, copie, révision figée au dépôt, répertoire, version de l'objet) vérifiée dans la copie de la session : tête = révision ∧ fichiers suivis non modifiés, sinon « révision dépassée », la session redépose ; dépôt refusé si la copie a des fichiers suivis modifiés ou si la révision déclarée ≠ sa tête ; chemin explicite hors du dépôt refusé — source : RG-25.2
- `INV-118` : production ⇒ confirmation complète, commande vue, `≥ 30 s` depuis la dernière modification, sur l'horloge de la machine exécutante — source : RG-25.3
- `INV-119` : *retiré le 2026-12-05* (règle à état : remplacé par PROP-50) — source : RG-25.4
- `INV-120` : approbation sur l'objet principal et sa version vue ; numéro de liste refusé — source : RG-25.5
- `INV-121` : `[après synchro]` action du pilote équivalente sur tous les appareils, acceptée par la seule machine exécutante — source : RG-25.7
- `INV-122` : non jouable (bloqueur actif ou inconnu) → ni autorisé, ni fait, ni pris pour exécution (autorisation gardée), bloqueurs affichés — source : RG-25.8
- `INV-123` : *retiré le 2026-12-05* (contrôle déplacé à la machine exécutante : remplacé par PROP-51) — source : RG-25.10
- `INV-124` : état de session = dernier rapport s'il a moins de `A_session`, sinon inconnu ; jamais active par défaut ; fonction du rapport, pas une machine — source : RG-26.1
- `INV-125` : chantier, rôle, modèles assigné et effectif exposés — source : RG-26.3
- `INV-126` : session reprise rattachée par le lien du lanceur ; sans lien → alerte, rattachement par le pilote — source : RG-27.2
- `INV-127` : « où en étions-nous » = actifs (inconnus compris) + attentes, aucun fait — source : RG-27.3
- `INV-128` : *retiré le 2026-12-05* (règle à état : remplacé par PROP-54) — source : RG-28.2
- `INV-129` : non sauvegardé (conversation non archivée comprise) ⇒ accord du pilote ; sorte sans règle jamais rendue d'office (bloquant) — source : RG-28.3
- `INV-130` : ressource hors chantier jamais rendue d'office — source : RG-28.4
- `INV-131` : espace total et libéré affichés — source : RG-28.5
- `INV-132` : ressource partagée rendue après le dernier chantier terminé ou abandonné — source : RG-28.6
- `INV-133` : une copie de travail par session et par dépôt (V1, itération 3) — source : RG-29.1
- `INV-134` : *retiré le 2026-12-05* (règle à état : remplacé par PROP-55) — source : RG-29.2
- `INV-135` : `[hors V1]` détenteur, ressource, depuis, raison affichés — source : RG-29.3
- `INV-136` : une déclaration (modèle, réflexion) par rôle, modifiée par le pilote seul — source : RG-30.1
- `INV-137` : modèle passé au lancement = celui du rôle — source : RG-30.2
- `INV-138` : effectif ≠ assigné → signalé — source : RG-30.3
- `INV-139` : ajustement de réflexion par tâche sans toucher au rôle — source : RG-30.4
- `INV-140` : `[hors V1]` fournisseurs mêlés dans une déclaration — source : RG-30.5
- `INV-141` : rôle non déclaré → défaut de l'outil affiché, averti — source : RG-30.6
- `INV-142` : *retiré le 2026-12-05* (règle à état : remplacé par PROP-56) — source : RG-31.3
- `INV-143` : `[hors V1]` bascules et attentes affichées et conservées — source : RG-31.4
- `INV-144` : `[hors V1]` limite inconnue → conso sans estimation, marquée — source : RG-31.6
- `INV-145` : phases ordonnées propres au chantier, stockées dans OpenArbitre (défaut : cycle réglé par le pilote), jamais lues dans la branche ; rôles et exige_pilote par phase, états affichés — source : RG-32.1
- `INV-146` : démarrer `p_{k+1}` ⇒ `p_k` validée ; tenu au lancement (rôle de la phase courante) et au go de fusion (toutes les phases validées) — source : RG-32.2
- `INV-147` : phase à valider par le pilote → geste « décision » (valider, reprendre, renvoyer à une phase antérieure) — source : RG-32.3
- `INV-148` : rouvrir `p_k` → suivantes fermées, historique conservé — source : RG-32.5
- `INV-149` : un seul geste courant, premier jouable de la pile du pilote dans l'ordre de la pile — source : RG-34.1
- `INV-150` : au plus une question affichée, épinglée jusqu'à réponse, sans jamais masquer un urgent — source : RG-34.2
- `INV-151` : pile entière consultable depuis la vue de traitement, avec le détail des scores — source : RG-34.3
- `INV-152` : vue de traitement sans élément fait — source : RG-34.5
- `INV-153` : `score = Σ wᵢ·fᵢ` sur priorité, urgence, débloque, temps disponible, temps nécessaire ; poids réglables ≥ 0 ; détail exposé ; égalités par id — source : RG-9.6
- `INV-154` : `parent` = un champ, au plus un parent, profondeur 1 en V1 ; `partie_de` sans effet sur jouable ; parent dont tous les enfants sont faits → une question, jamais fait seul — source : RG-19.7
- `INV-155` : `[hors V1]` remplacer → ancien supprimé récupérable, arêtes `bloque` reportées, acyclique, pas de résurrection — source : RG-19.8
- `INV-156` : un geste adressé au pilote ne passe à fait que par une action du pilote, l'exécution réussie ou une source tierce qui lit son objet principal ; clos par sa source écrite par un agent → « retiré par l'agent », jamais répondu — source : RG-20.7
- `INV-157` : dépôt par une session lancée → identité vérifiée ; sinon « déposant non vérifié », accepté et affiché jusqu'à l'écran du go ; dépôt au nom d'une autre session lancée refusé — source : RG-21.10
- `INV-158` : objets typés `(sorte, localisateur, version)`, objet principal ; obligatoire pour fusion, production, approbation ; vérifiable ⇔ sorte lisible — source : RG-22.7
- `INV-159` : `actions_pilote` = liste fermée, absente de la CLI et du MCP, offerte par l'interface seule — source : RG-25.12
- `INV-160` : *retiré le 2026-12-05, itération 3* (règle à état, signature et nonce retirés par le modèle de menace : remplacé par PROP-58) — source : RG-25.13
- `INV-161` : lancement par un lanceur à capacités déclarées ; règle sans capacité → surveillée et affichée ; aucune règle ne nomme un outil ; au plus `N_sessions` sessions vivantes par chantier — source : RG-26.5
- `INV-162` : en V1, l'ordinateur local seul exécute, prend les baux et accepte les actions du pilote (une machine par chantier : `[après synchro]`) — source : RG-26.6
- `INV-163` : ressource attribuée à un chantier seulement par un marqueur posé à sa création, sinon orpheline ; sortes V1 : copie de travail, session, projet Docker Compose de la copie — source : RG-28.0
- `INV-164` : amender (pilote seul) remplace la suite des phases non validées ; phases validées et historique inchangés ; première phase nouvelle en cours — source : RG-32.6
- `INV-165` : bac à sable choisi par session (hérité d'une session parente), affiché ; demandé sans capacité `restreindre` → lancement refusé — source : RG-25.14
- `INV-166` : serveur de l'interface sur l'adresse de bouclage, Host et Origin contrôlés, aucune écriture par GET, non encadrable — source : RG-25.15
- `INV-167` : connaissance = élément de type `connaissance` (classes, énoncé, portée, ≥ 1 attestation, retirée ou non : champ `withdrawn` de l'extension, statut stocké toujours `actif`, A-5 de ST-41) ; jamais dans une pile, ni jouable, ni dans `débloque` ou le score ; ni `bloque` ni `partie_de` — source : RG-35.1
- `INV-168` : portée `(projet, environnement)` fixée à la création, environnement copié ; aucune arête entre deux portées — source : RG-35.2
- `INV-169` : attestation jamais modifiée ; vérifiée ⇔ session lancée portant son identité ou utilisateur ; révision et empreintes des chemins concernés d'une session lancée lues par OpenArbitre dans sa copie de travail — source : RG-35.3
- `INV-170` : affirmer écrit tout ou rien ; jamais refusé pour un motif de typage — source : RG-35.4, RG-35.9
- `INV-171` : au plus un individu actif par clé et par portée ; un individu à clé cumule ses classes par des arêtes `a_classe` attestées et retirables — source : RG-35.5
- `INV-172` : une recherche porte sur une seule portée, obligatoire, sans IA ; jamais de résultat d'une autre portée — source : RG-35.6
- `INV-173` : actions de mémoire (dont `vocabulaire` et `classer`) dans la CLI et le MCP, aucune dans `actions_pilote` ; réponses aux questions par « choisir une option » — source : RG-35.7
- `INV-174` : une seule TBox, sans portée, faite de définitions de types seulement ; TBox de départ présente dès l'installation, sans `disjointes`, gelée en V1 ; entrée non gelée modifiable ou retirable par le pilote ; version strictement croissante, versions passées consultables ; aucun changement de TBox ne réécrit l'ABox — source : RG-35.8
- `INV-175` : `non_typée` dérivée de la TBox courante, jamais stockée — source : RG-35.9
- `INV-176` : `contradictions(A, T)` = fonction pure des connaissances et arêtes actives et de la TBox (motifs a, b sur valeurs distinctes, c sur arêtes `a_classe`), moins les paires compatibles ; deux arêtes de même valeur ne se contredisent jamais — source : RG-35.11
- `INV-177` : retirer et rétablir tracés ; aucune connaissance effacée ; export intégral — source : RG-35.15
- `INV-178` : une session lancée n'agit dans la mémoire que dans la portée du projet de son chantier ; sinon surveillée et affichée — source : RG-26.7

### @Property (stateful, nécessite simulateur)
- `PROP-1` : toute opération sur toute donnée réussit hors ligne — simulateur : réseau coupé — source : RG-1.1
- `PROP-2` : aucun envoi hors {agendas connectés, fournisseur choisi, relais} ; agenda et IA sur sollicitation — simulateur : observateur réseau — source : RG-1.2
- `PROP-3` : modification confirmée présente après arrêt brutal ; non confirmée tout ou rien — simulateur : arrêt brutal à instant arbitraire — source : RG-1.6
- `PROP-4` : disque plein → refus, état intact — simulateur : stockage plein — source : RG-1.7
- `PROP-5` : propagation < 60 s (connectés, ou après reconnexion) — simulateur : deux appareils + relais + connectivité + horloge — source : RG-2.5
- `PROP-6` : relais arrêté → appareils complets, reprise seule, date de dernière synchro affichée — simulateur : relais commandable + horloge — source : RG-2.6
- `PROP-7` : écritures concurrentes CLI/GUI sans perte silencieuse — simulateur : deux écrivains locaux entrelacés — source : RG-3.6
- `PROP-8` : changement de fournisseur → données et catalogue identiques — simulateur : bouchons de fournisseurs — source : RG-4.3
- `PROP-9` : fournisseur défaillant → erreur explicite pour les seules fonctions dépendantes — simulateur : fournisseur injoignable / clé refusée / lent / absent — source : RG-4.5
- `PROP-10` : élément fait ou supprimé → bloc retiré — simulateur : agenda en écriture — source : RG-6.5, RG-10.4
- `PROP-11` : proposition de durée rapprochée des corrections semblables — simulateur : générateur d'historiques de corrections — source : RG-7.5
- `PROP-12` : capacité à jour au recalcul suivant ; agenda injoignable → dernière connue « non à jour » + date — simulateur : agendas multiples avec changements et pannes — source : RG-8.5
- `PROP-13` : aucun événement d'agenda ne change un rang — simulateur : agenda (déplacements, ajouts, suppressions) — source : RG-9.4
- `PROP-14` : l'outil ne modifie ni ne supprime jamais un événement qu'il n'a pas créé (bloquant) — simulateur : agenda à origines mêlées — source : RG-10.5
- `PROP-15` : agenda injoignable → pile inchangée ; opérations appliquées à la reprise sans doublon — simulateur : agenda avec panne et reprise — source : RG-10.6
- `PROP-16` : au plus un bloc par élément, un bloc quotidien par jour, multi-appareils — simulateur : deux appareils + agenda — source : RG-10.7
- `PROP-17` : bloc déplacé à un autre jour → jour planifié suivi au recalcul — simulateur : agenda avec déplacements manuels — source : RG-12.1
- `PROP-18` : déplacement qui fait déborder → question, rien d'autre ne bouge — simulateur : agenda (déplacement + réunions) — source : RG-12.3
- `PROP-19` : recalcul du matin : relecture, capacités, blocs déplacés, question par jour débordé — simulateur : agendas + horloge — source : RG-13.4
- `PROP-20` : question ouverte → rien déplacé ; réponse → appliquée, question fermée — simulateur : utilisateur simulé + horloge — source : RG-13.5
- `PROP-21` : recalcul sans ouverture ; au démarrage si éteint — simulateur : horloge + cycles marche/arrêt — source : RG-13.6
- `PROP-22` : publication des décisions sur la page de la modification ; échec → erreur explicite, liste locale — simulateur : hébergeur de dépôt simulé — source : RG-16.7
- `PROP-23` : candidats valides et exprimés dans une famille v1 — simulateur : fournisseur simulé (valides, mal formés, hors famille, aucun) — source : RG-18.1
- `PROP-24` : proposition par le fournisseur choisi ; sans fournisseur, indisponible et reste du module nominal — simulateur : bouchons de fournisseurs — source : RG-18.5
- `PROP-25` : une source qui lit pilote le cycle de vie (créé, modifié, supprimé → supprimé ; clos → fait pour une source tierce, → « retiré par l'agent » pour un geste au pilote d'une source écrite par un agent) — simulateur : source simulée (tierce et écrite par un agent) — source : RG-20.2
- `PROP-26` : source injoignable → éléments conservés, inconnus + date, reste nominal — simulateur : source commandable + horloge — source : RG-20.4
- `PROP-27` : une source n'accède qu'à son périmètre ouvert — simulateur : observateur d'appels — source : RG-20.5
- `PROP-28` : geste fait hors pile active en ≤ 60 s — simulateur : horloge + source d'agents — source : RG-21.7
- `PROP-29` : session introuvable → geste conservé en alerte ; réponse non délivrée en alerte — simulateur : outil d'exécution simulé — source : RG-21.8
- `PROP-30` : rapprochement par la source, à cadence et budget bornés ; objet principal fait → geste fait et masqué ; « à autoriser » fait sans aucune prise par l'exécuteur → alerte ; lecture pendant l'exécution différée à l'issue ; lecture périmée → inconnu — simulateur : outils de référence + horloge + compteur d'appels — source : RG-23.1
- `PROP-31` : outil injoignable → gestes inconnus + heure — simulateur : outil commandable + horloge — source : RG-23.6
- `PROP-32` : objet rouvert → geste actif + alerte — simulateur : outil qui rouvre — source : RG-23.7
- `PROP-33` : réponse livrée à la seule session porteuse (canal retour ou lecture par elle seule) — simulateur : sessions multiples, avec et sans canal — source : RG-25.6
- `PROP-34` : `[après synchro]` réponses concurrentes → la machine exécutante applique la première reçue, signale l'autre, ≤ 1 exécution — simulateur : deux appareils + relais + machine exécutante — source : RG-25.9
- `PROP-35` : attente de permission signalée en < 60 s — simulateur : outil d'exécution + horloge — source : RG-26.2
- `PROP-36` : session arrêtée présente listée — simulateur : machine simulée — source : RG-26.4
- `PROP-37` : pile, autorisations, baux, état des sessions retrouvés après redémarrage ; fenêtres fermées — simulateur : arrêt brutal — source : RG-27.1
- `PROP-38` : inventaire par chantier = ressources marquées, et espace — simulateur : machine simulée — source : RG-28.1
- `PROP-39` : `[hors V1]` chantier inactif → question, rien rendu — simulateur : horloge + activité — source : RG-28.7
- `PROP-40` : `[hors V1]` détenteur arrêté → signalé, libéré par le pilote seul — simulateur : sessions qui s'arrêtent — source : RG-29.4
- `PROP-41` : `[hors V1]` tenue > `D_tenue` → signalée, rien libéré — simulateur : horloge — source : RG-29.5
- `PROP-42` : `[hors V1]` conso face aux limites avec échéance estimée — simulateur : fournisseur simulé + horloge — source : RG-31.1
- `PROP-43` : `[hors V1]` avertissement à `θ`, une fois par limite et période — simulateur : idem — source : RG-31.2
- `PROP-44` : `[hors V1]` attente longue sans repli, une seule alerte — simulateur : horloge — source : RG-31.5
- `PROP-45` : `[hors V1]` durée conservée par phase, conso si rapportée — simulateur : horloge + conso simulée — source : RG-32.4
- `PROP-46` : changement du geste courant jamais silencieux ; jamais provoqué par une variation du score hors insertion — simulateur : flux d'éléments + horloge — source : RG-34.4
- `PROP-47` : le score ne change le rang qu'à l'insertion (nouvel élément seul, jamais devant le geste courant sauf urgence) et sur « appliquer » — simulateur : flux d'éléments + agenda + horloge — source : RG-9.7
- `PROP-48` : arête retirée jamais rétablie par la réaffirmation d'une source — simulateur : source qui réaffirme ses arêtes — source : RG-19.9
- `PROP-49` : inconnu ⇔ actif dont la source n'est pas lue à temps ; reste dans la pile, bloque, jamais « fait » ni « rien à faire » — simulateur : source commandable + horloge — source : RG-19.10
- `PROP-50` : au plus une prise active par geste ; bail tenu par le groupe de processus de la commande, repris au redémarrage, borné par `D_exec` ; groupe disparu ou délai dépassé → issue inconnue ; réussite consomme ; échec ou inconnue consomme sur cible critique (le pilote tranche), sinon relançable ; retrait Autorisé → Jouable ; prise refusée si non jouable (autorisation gardée) ; aucune sortie d'Actif pendant l'exécution (lecture de source différée, retrait et « fait » refusés) ; `interrompre` (pilote) → issue inconnue ; copie modifiée pendant l'exécution → issue marquée — simulateur : exécuteur commandable (commande survivante) + sessions + horloge — source : RG-25.4
- `PROP-51` : à l'acceptation, objet principal relu et empreinte recalculée ; changement → refus ; délai d'affichage seul jamais motif de refus ; outil injoignable → refus — simulateur : outil de référence changeant + relais avec délai — source : RG-25.10
- `PROP-52` : aucune action du pilote sans fenêtre ouverte (preuve biométrique, `W` ou verrouillage, horloge et mémoire de la machine exécutante) ; preuve à chaque go critique — simulateur : horloge + authentificateur simulé + verrouillage — source : RG-25.11
- `PROP-53` : *retiré le 2026-12-05, itération 3* (session hostile hors du modèle de menace ; bac à sable au choix : INV-165) — source : RG-25.14
- `PROP-54` : récupérable évalué au rendu par les règles de sa sorte ; défaut copie : revue fusionnée selon la forge et HEAD = sa tête ou ancêtre (squash, branche supprimée) ; copie d'un geste autorisé non récupérable, d'un geste en exécution jamais rendue avant l'issue ; le reste en une question — simulateur : machine + forge simulées — source : RG-28.2
- `PROP-55` : `[hors V1]` au plus un écrivain par ressource ; refus ou attente jamais silencieux — simulateur : sessions concurrentes + horloge — source : RG-29.2
- `PROP-56` : `[hors V1]` limite → premier repli déclaré, sinon attente et reprise ; jamais de modèle non déclaré — simulateur : fournisseur simulé + horloge — source : RG-31.3
- `PROP-57` : chantier terminé ⇔ toutes les phases validées ∧ revue principale fusionnée ; fusion avant → hors cycle + alerte — simulateur : forge simulée — source : RG-32.7
- `PROP-58` : la machine exécutante n'accepte une action du pilote que reçue par l'interface, fenêtre ouverte, sur `(g, empreinte, version_vue)` encore exacts, avec preuve fraîche pour un go critique ; un go en double appliqué une fois — simulateur : horloge + authentificateur simulé + outil de référence changeant — source : RG-25.13
- `PROP-59` : un nom hors TBox employé par ≥ `N_promo` auteurs distincts dans une même portée, non refusé → une seule question de promotion, toutes portées confondues, ne stockant que la définition du type ; acceptée → TBox `n+1` ; refusée → jamais reproposée ; sous le seuil avant réponse → sans objet — simulateur : sessions qui affirment + pilote simulé — source : RG-35.10
- `PROP-60` : une seule question ouverte par contradiction (paire, motif), groupées par version de TBox ; « contredite » tant qu'elle est ouverte ; disparue sans le pilote → « levée », jamais « tranchée » — simulateur : sessions concurrentes + changement de TBox + pilote simulé — source : RG-35.12
- `PROP-61` : à revérifier ⇔ empreinte d'un chemin concerné, retenue par la dernière attestation, manquante, absente ou différente de celle du lecteur (dans le dépôt du chemin) ; indépendant de la survie des commits ; jamais « à jour » sans calcul ; sans chemin, jamais à revérifier — simulateur : dépôt simulé (commits, squash, branche supprimée, non commité) — source : RG-35.13
- `PROP-62` : confirmer ajoute une attestation aux empreintes courantes (refusé sur chemin absent) ; une session qui corrige ou retire une connaissance attestée par l'utilisateur alerte le pilote ; corriger = nouvelle connaissance dérivée + retrait de l'ancienne, en une écriture, sans question — simulateur : dépôt simulé + sessions — source : RG-35.14

## Arbitrages de Quentin sur les specs (2026-11-02)

Ils tranchent les points structurants de « Conflits et ambiguïtés » et font foi. Pour les autres CONFLIT, AMB et MANQUE, la résolution proposée ci-dessus vaut par défaut, à revoir au cycle de chaque story.

- **CONFLIT-4 et 5 (horloge, signalement)** : horloge logique hybride (HLC), avec départage par identifiant d'appareil. Un conflit signalé est un champ modifié des deux côtés depuis la dernière synchronisation ; un écrasement séquentiel va aux versions écartées sans signalement. Pas de vecteurs de versions.
- **CONFLIT-7 et 8 (recalcul outil fermé)** : le recalcul tourne par la CLI native sur l'ordinateur, planifiée par le système (launchd sur macOS, timer systemd sur Linux). Une exécution manquée est rattrapée au démarrage suivant. Le téléphone reçoit le résultat par la synchronisation. Connecter un agenda vaut accord durable pour le lire et y poser des blocs pendant les recalculs ; un fournisseur d'IA n'est jamais sollicité automatiquement.
- **MANQUE-6 (intégrité sur le relais)** : chiffrement authentifié (AEAD, par ex. XChaCha20-Poly1305) ; une donnée altérée échoue au déchiffrement et l'appareil la rejette. Le rejeu est inoffensif par construction (HLC, la dernière écriture gagne). Deux conditions, pour pouvoir ajouter plus tard une signature par appareil sans rien refaire : l'enveloppe chiffrée porte un numéro de format, et chaque écriture porte l'identifiant de l'appareil auteur.
- **AMB-12 (activation des modules)** : l'activation est propre à chaque appareil ; les données de tous les modules se synchronisent toujours.
- **CONFLIT-12 (version des invariants lue)** : la vérification applique l'union des invariants de la base et de la tête. Toute modification du fichier d'invariants remonte comme décision à relire. En plus, **un invariant affaibli ou retiré dans la PR déclenche une alerte explicite et distincte**, jamais noyée parmi les autres décisions.
- **CONFLIT-13 (acceptations effacées par réécriture d'historique)** : signalement explicite (« N acceptations perdues depuis l'itération précédente ») ; les décisions concernées repassent « à relire ». Pas de reconstitution.

## Arbitrages de Quentin sur la spec formelle (2026-12-05)

1. **Statuts du socle :** actif, fait, supprimé, **et inconnu**, commun à tous les éléments (état non déterminable, par exemple une source injoignable). Les étapes d'exécution d'un geste restent dans le module agents.
2. **Sortes d'arêtes en V1 :** `bloque`, `partie_de`, `remplace` (recommandation (b) acceptée, avec ses précisions sur `partie_de`). `doublon_de`, `produit_par`, `lie_a` plus tard. *`remplace` reporté après la V1 par la réponse Q5 de l'itération 2.*
3. **Ordre de la pile :** l'outil **propose** un ordre par une combinaison **paramétrable** de la priorité, du temps disponible, de l'urgence, du temps nécessaire et des gestes débloqués (poids réglables, détail du score affiché, comme BL-1). **L'ordre final reste celui de l'utilisateur** : il réordonne directement la pile (glisser-déposer, ou un mécanisme pour « prendre » un élément et le placer). Remplace l'option (c) : la question quand un élément mal classé débloque beaucoup reste possible, comme suggestion.
4. **Deux appareils répondent au même geste :** la machine qui exécute applique la première réponse reçue ; la seconde est refusée et signalée.
5. **Phases d'un chantier :** liste propre à chaque chantier, par défaut le cycle C-TDD du dépôt, **amendable** en cours de route (tous les chantiers n'ont pas besoin du cycle complet). *Précisé par la réponse Q4 de l'itération 2 : liste stockée dans OpenArbitre, défaut réglé par le pilote, jamais lue dans la branche.*
6. **Actions réservées au pilote** (autoriser, approuver, déclarer fait, trancher) : par l'interface seulement en V1, jamais par les canaux des agents (CLI, MCP). Résout CONFLIT-26.

## Arbitrages de Quentin sur la revue des specs v4 (2026-12-05)

Texte complet : `05b_da_specs_v4.md`, section finale ; résolution faille par faille : sa section « Résolution (itération 2) ». Report dans ce document :
1. OpenArbitre lance les sessions, par un lanceur par outil d'exécution : modèle de contrôle en tête des SPEC-US, RG-26.5, RG-21.10.
2. Fenêtre de présence sur le modèle de `sudo` : RG-25.11, RG-25.13, RG-25.14 ; diagramme `formal/securite.puml`.
3. Interface PWA servie en local avant le téléphone : RG-25.12, amendement du socle [CONFLIT-27] ; dépendance à avancer dans le plan.
4. Score : RG-9.6, RG-9.7.
5. Échec consommant sur cible critique seulement : RG-22.1, RG-25.4.
6. Périmètre V1 : US-19 à US-28, RG-29.1, US-30, US-32, US-34. Juste après : US-31. Ébauche : US-29 hors RG-29.1. Hors V1 : US-33.

## Arbitrages de Quentin sur l'itération 2 (2026-12-05)

Texte complet : `05b_da_specs_v4.md` ; résolution : sa section « Résolution (itération 3) ». Report dans ce document :
1. OpenArbitre exécute lui-même les commandes autorisées, sous bail exclusif : RG-25.4 (bail tenu par la commande), RG-25.2 (extraction propre à l'exécuteur, *remplacée par Q6 (b) : copie de la session*).
2. Une copie de travail par session dès la V1 : RG-29.1, INV-133.
3. **Modèle de menace** : agents semi-fiables ; la sécurité vise les erreurs et la traçabilité, pas un agent malveillant du même compte (risque accepté, CI et revue en filet) : modèle de contrôle en tête des SPEC-US, RG-25.11, RG-25.13, RG-25.14, RG-G11, RG-G12.
4. Bac à sable au choix de l'utilisateur, par session : RG-25.14.
5. Issue inconnue : relançable sans le pilote sur cible non critique ; sur cible critique, le pilote tranche : RG-25.4, AMB-29.
6. Déposant non vérifié accepté ; exécution possible, toujours par le go du pilote : RG-21.10, RG-25.4.
7. Liste des phases stockée dans OpenArbitre, modifiable par le pilote seul, jamais lue dans la branche du chantier : RG-32.1, RG-32.6.
8. `remplace` reporté après la V1 ; arêtes V1 : `bloque`, `partie_de` : RG-19.8.
9. Pas de synchronisation en V1 : règles à plusieurs appareils marquées `[après synchro]` (RG-25.7, RG-25.9, RG-26.6, RG-23.2, RG-19.9) ; BYOK hors V1 (RG-30.5) ; amendement des phases grossier (RG-32.6).

## Arbitrage de Quentin sur la question Q6 (2026-12-05)

**Q6 (b) :** l'exécuteur lance la commande autorisée **dans la copie de travail de la session**, avec ses fichiers ignorés (`.env`, `node_modules`, caches), après avoir vérifié que la révision et les fichiers suivis n'ont pas changé depuis le go. Une modification d'un fichier ignoré entre le go et l'exécution relève du risque résiduel assumé. Toute règle qui exigeait une extraction propre à l'exécuteur ou des commandes autosuffisantes est remplacée par celle-ci. Durcissement possible plus tard (option par cible), non exigé en V1.

## Arbitrages de Quentin sur la mémoire partagée (2026-12-05)

Texte complet : `01_story.md`, section du même nom [ARB-K]. Report dans ce document : pas de base de graphe externe, connaissance = élément du socle (RG-35.1, CONFLIT-28) ; TBox / ABox du bas vers le haut, non typé accepté (RG-35.9), promotion par question (RG-35.10), TBox versionnée (RG-35.8) ; TBox de départ obligatoire, contraintes `une_seule_valeur` et `disjointes` dans la détection des contradictions, pas de raisonneur (RG-35.8, RG-35.11) ; `bloque` et `partie_de` décrits et gelés (CONFLIT-29) ; provenance, portée, ce qui est concerné (RG-35.2, RG-35.3, RG-35.5) ; MCP et CLI pour tout outil, mémoire par défaut dans chaque session lancée (RG-35.7, RG-26.7) ; contradiction → question (RG-35.12), fraîcheur liée au code (RG-35.13, RG-35.14) ; V1 = RG-35.1 à RG-35.15, plein texte SQLite seulement ; après la V1 : doublons et recherche sémantique (RG-35.16). Questions de modélisation ouvertes : `formal/spec-formelle.md`, section « Mémoire partagée », [Q-K1] à [Q-K6].

## Arbitrages de Quentin sur la mémoire partagée — modélisation (2026-12-05)

- **Q-K1 à Q-K5 :** recommandations acceptées (projet déclaré par le pilote : nom, environnement, un ou plusieurs dépôts ; fraîcheur mesurée à la révision du lecteur ; une session corrige un constat faux par un constat dérivé, l'ancien retiré, sans question ; une classe fixe par constat ; arête hors domaine/image acceptée et marquée « non typé »).
- **Q-K6 :** **la TBox est commune à tous les environnements** : c'est une ontologie du travail logiciel avec agents, sans donnée propre à un environnement, donc sans risque à partager. **L'ABox reste cloisonnée par projet et environnement**, pour qu'aucun fait ni aucune contrainte propre à un environnement ne fuie vers un autre. Conséquence : une proposition de promotion vers la TBox ne porte que la définition du type (nom, domaine, image, contraintes), jamais les faits de l'ABox qui l'ont suscitée.

## Arbitrages de Quentin sur la revue « mémoire partagée » (2026-12-05)

Texte complet et résolution : `05b_da_specs_v4.md`. Q-M1 (exemples calculés à l'affichage, RG-35.10) ; Q-M2 (ni regroupement ni seuil sur chantiers distincts : aucun garde-débit) ; Q-M3 (entrée non gelée modifiable ou retirable, RG-35.8) ; Q-M4 (alerte au pilote, RG-35.14, RG-35.15) ; fraîcheur par empreinte de contenu (RG-35.3, RG-35.13).
