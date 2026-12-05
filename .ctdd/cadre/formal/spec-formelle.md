---
title: "OpenArbitre — spec formelle du module agents (BROUILLON)"
date: 2026-12-05
lang: fr
header-includes:
  - \usepackage{newunicodechar}
  - \newunicodechar{→}{\ensuremath{\rightarrow}}
---

**Statut : brouillon à discuter avec Quentin. Rien n'est décidé ici.** Les règles citées (`RG-x.y`, `INV-n`, `PROP-n`, `AMB`, `CONFLIT`, `MANQUE`) sont dans `.ctdd/cadre/02_specs.md`. Les diagrammes sources sont dans ce dossier (`*.puml`) ; `build.sh` les rend en PNG et produit ce PDF.

# Geste

![Cycle de vie d'un geste](geste.png)

Le statut du socle reste `actif / fait / supprimé` (RG-19.1). Les sous-états de `Actif` sont propres au module agents ; **Bloqué / Jouable sont dérivés du graphe**, jamais stockés. La fraîcheur de la lecture est une région orthogonale : un geste peut être jouable et non à jour.

Invariants tenus : forme et catégorie à l'entrée (INV-101 à INV-106, INV-111, INV-112) ; non jouable → ni autorisé ni fait (INV-122) ; autorisation par empreinte, caduque si la commande change (INV-117) ; production : confirmation complète et 30 s (INV-118) ; lecture périmée refusée (INV-123) ; une autorisation, plusieurs exécutants, consommée par la réussite (INV-119) ; « fait » du pilote = fait (INV-109) ; rapprochement avant affichage (PROP-30) ; geste rouvert (PROP-32, CONFLIT-21).

# Session d'agent

![Cycle de vie d'une session](session.png)

Invariants tenus : l'état vient du rapport de l'outil d'exécution, sans rapport → `Inconnu`, jamais `Active` (INV-124) ; attente de permission signalée en moins d'une minute (PROP-35) ; bascule vers un repli déclaré, sinon `Attente de limite` puis reprise (INV-142) ; session reprise rattachée par lien (INV-126) ; gestes d'une session introuvable conservés (PROP-29).

# Chantier et cycle C-TDD

![Chantier et phases](chantier.png)

Deux machines : celle du chantier (phases dans l'ordre, dormant, terminé, abandonné, ressources rendues) et celle, générique, de chaque phase (`Fermée → En cours → À valider → Validée`). Invariants tenus : une phase ne s'ouvre qu'après la précédente (INV-146) ; validation par un geste « décision » (INV-147) ; retour arrière qui referme les suivantes sans perdre l'historique (INV-148) ; chantier dormant → question, rien rendu (PROP-39). La garde du compilateur C-TDD sur la phase code (US-33) attend QD-5.

# Ressource

![Cycle de vie d'une ressource](ressource.png)

Invariants tenus : un seul écrivain (INV-134), autorité unique = la machine des sessions (CONFLIT-24) ; détenteur arrêté → signalé, libération par le pilote seul (PROP-40) ; « récupérable » évalué au moment du rendu, par les règles paramétrables de sa sorte (INV-128) ; rien de non sauvegardé, ni d'une sorte sans règle, n'est rendu d'office (INV-129) ; orpheline jamais rendue d'office (INV-130) ; partagée rendue après le dernier chantier (INV-132).

# Graphe des dépendances

![Graphe des dépendances](graphe.png)

Seule `bloque` est décidée (US-19). Les autres sortes sont des **propositions** :

| Sorte | Orientée | Acyclique | Transitive | Effet sur jouable / tri |
|---|---|---|---|---|
| `bloque` *(décidé)* | oui | visée (boucle signalée, RG-19.5) | oui pour « débloque » | cible non jouable tant que la source est active |
| `partie_de` | enfant → parent | oui, arbre | oui (ancêtres) | à trancher (question 2) |
| `remplace` | nouveau → ancien | oui | non | l'ancien sort de la pile |
| `doublon_de` | non (symétrique) | — | classe d'équivalence | un seul affiché (RENVOI-10) |
| `produit_par` | élément → élément / session | oui | non | aucun, traçabilité |
| `lie_a` | non | — | non | aucun |

`touche_ressource` n'est pas une arête entre éléments : c'est la relation Session/Chantier → Ressource (US-29). Chaque arête porte une estampille HLC et se synchronise comme une donnée (dernière écriture gagne), d'où des boucles possibles après fusion (AMB-23).

# Questions pour Quentin

1. **Statut du socle et états du geste.** (a) Garder trois statuts au socle (`actif / fait / supprimé`) et un état d'exécution propre au module agents ; (b) étendre le statut du socle (`autorisé`, `en exécution`, `rendu à un agent`…). *Recommandation : (a).* Le socle reste commun aux trois modules, le planning n'a pas à connaître l'exécution, et `jouable` reste dérivé. Le destinataire (CONFLIT-22) est la seule addition au socle.

2. **Sortes d'arêtes en V1.** (a) `bloque` seule ; (b) `bloque` + `partie_de` + `remplace` ; (c) les six. Pour `partie_de` : un parent est-il fait seulement quand ses enfants le sont, et un parent bloqué bloque-t-il ses enfants ? *Recommandation : (b)*, avec `partie_de` sans propagation du blocage et un parent qui ne se ferme pas seul (une question quand le dernier enfant est fait). `remplace` sert tout de suite (geste rouvert, CONFLIT-21). `doublon_de` attend RENVOI-10.

3. **Effet du graphe sur l'ordre (CONFLIT-19).** (a) Le rang de l'utilisateur fait foi, « débloque » est affiché seulement ; (b) tri automatique à la façon de la bande (jouables d'abord, puis ceux qui débloquent le plus) ; (c) (a), plus une question quand un élément mal classé débloque beaucoup. *Recommandation : (c).* La pile fait foi pour l'ordre (cadrage), et l'outil propose sans trancher (RG-G6).

4. **Réponses concurrentes depuis deux appareils (CONFLIT-23).** (a) Dernière écriture gagne, comme le reste ; (b) la plus ancienne estampille gagne ; (c) les réponses sont des événements ajoutés, et l'appareil qui exécute applique la première qu'il reçoit, l'autre est signalée. *Recommandation : (c).* Seule l'exécution compte, et elle a lieu sur une seule machine : c'est elle qui garantit « au plus une exécution ».

5. **Phases du chantier (CONFLIT-25).** (a) La liste fixe d'US-32 ; (b) une liste paramétrable par chantier, par défaut le cycle de ce dépôt (story, specs, archi, plan, avocat du diable, squelette, code, revue) ; (c) une liste fixe, alignée sur le cycle du dépôt. *Recommandation : (b).* Le cycle a déjà changé dans ce dépôt, et une machine générique par phase le permet sans rien coûter.

6. **Qui peut autoriser (CONFLIT-26).** Les agents déposent par la CLI et le MCP (QD-2), et toute action du catalogue y est exposée (INV-10). (a) Actions du pilote absentes du MCP, CLI seulement en interactif ; (b) actions du pilote dans l'interface seulement (PWA, ordinateur et téléphone) ; (c) toutes surfaces, avec une confirmation qu'un agent ne peut pas produire (code sur un autre appareil). *Recommandation : (b) en V1.* C'est le plus simple qui tienne par construction (RG-G11). Ouvrir la CLI plus tard via (c).

## Arbitrages de Quentin sur la spec formelle (2026-12-05)

1. **Statuts du socle :** actif, fait, supprimé, **et inconnu**, commun à tous les éléments (état non déterminable, par exemple une source injoignable). Les étapes d'exécution d'un geste restent dans le module agents.
2. **Sortes d'arêtes en V1 :** `bloque`, `partie_de`, `remplace` (recommandation (b) acceptée, avec ses précisions sur `partie_de`). `doublon_de`, `produit_par`, `lie_a` plus tard.
3. **Ordre de la pile :** l'outil **propose** un ordre par une combinaison **paramétrable** de la priorité, du temps disponible, de l'urgence, du temps nécessaire et des gestes débloqués (poids réglables, détail du score affiché, comme BL-1). **L'ordre final reste celui de l'utilisateur** : il réordonne directement la pile (glisser-déposer, ou un mécanisme pour « prendre » un élément et le placer). Remplace l'option (c) : la question quand un élément mal classé débloque beaucoup reste possible, comme suggestion.
4. **Deux appareils répondent au même geste :** la machine qui exécute applique la première réponse reçue ; la seconde est refusée et signalée.
5. **Phases d'un chantier :** liste propre à chaque chantier, par défaut le cycle C-TDD du dépôt, **amendable** en cours de route (tous les chantiers n'ont pas besoin du cycle complet).
6. **Actions réservées au pilote** (autoriser, approuver, déclarer fait, trancher) : par l'interface seulement en V1, jamais par les canaux des agents (CLI, MCP). Résout CONFLIT-26.
