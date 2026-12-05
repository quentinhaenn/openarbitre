---
title: "OpenArbitre — spec formelle du module agents (itération 2)"
date: 2026-12-05
lang: fr
header-includes:
  - \usepackage{newunicodechar}
  - \newunicodechar{→}{\ensuremath{\rightarrow}}
  - \newunicodechar{↔}{\ensuremath{\leftrightarrow}}
  - \newunicodechar{⇒}{\ensuremath{\Rightarrow}}
---

**Statut : itération 2, arbitrages de Quentin intégrés** (spec formelle, puis revue avocat du diable `05b_da_specs_v4.md`). Les règles citées (`RG-x.y`, `INV-n`, `PROP-n`, `AMB`, `CONFLIT`) sont dans `.ctdd/cadre/02_specs.md`. Les diagrammes sources sont dans ce dossier (`*.puml`) ; `build.sh` les rend en PNG et produit ce PDF.

**Périmètre V1 du module agents :** US-19 à US-28, US-30, US-32, US-34. Juste après : US-31. Ébauche : US-29. Hors V1 : US-33.

# Modèle de sécurité

![Fenêtre de présence, go, bail, exécution](securite.png)

- **OpenArbitre lance les sessions** par un lanceur par outil d'exécution (Claude Code d'abord). Une règle qui exige une capacité absente de l'outil est **surveillée**, et affichée comme telle (RG-26.5).
- **Une machine exécutante par chantier** : l'ordinateur où ses sessions sont lancées. Elle seule vérifie les actions du pilote, prend les baux et exécute (RG-26.6).
- **Fenêtre de présence, sur le modèle de `sudo`** : une preuve biométrique, sur un défi de la machine exécutante, ouvre une fenêtre (15 min ou jusqu'au verrouillage, réglable). Dans la fenêtre, une action du pilote se donne d'un clic, signée par une clé que l'interface oublie au verrouillage. Un go sur une **cible critique** redemande la preuve à chaque fois (RG-25.11).
- **Ce que vérifie la machine exécutante** : signature par une fenêtre ouverte, nonce neuf, empreinte recalculée égale à l'empreinte signée, objet principal relu inchangé, geste jouable, production ⇒ 30 s depuis la dernière modification, mesurés sur sa propre horloge. Toute autre écriture qui prétend être une action du pilote est ignorée et signalée (RG-25.13).
- **Empreinte de tout ce qui sera exécuté** : commande, portée, cible, dépôt, révision, répertoire, version de l'objet ; copie de travail propre, donc contenu des scripts fixé par la révision (RG-25.2).
- **Actions du pilote, liste fermée**, offertes par l'interface seule (PWA locale, puis téléphone), jamais par la CLI ni le MCP (RG-25.12, amendement du socle CONFLIT-27).
- **Bail exclusif** : une seule prise par geste ; bail expiré ⇒ issue inconnue ; un échec ou une issue inconnue consomme l'autorisation sur une cible critique seulement (RG-25.4).
- **Hors de la construction, et dit** : véracité de la cible et de la catégorie déclarées (AMB-30, AMB-38) ; sessions non lancées par OpenArbitre ; outils sans capacité de restriction (RG-25.14 surveillée).

# Geste

![Cycle de vie d'un geste](geste.png)

Statut stocké du socle : `actif / fait / supprimé` ; `inconnu` est dérivé (source non lue à temps) et bloque toujours (RG-19.3, RG-19.10). Les sous-états de `Actif` sont propres au module agents ; **Bloqué / Jouable sont dérivés du graphe**. Un geste renvoyé reste actif, destinataire agent. Une session ne clôt ni ne tranche jamais un geste adressé au pilote ; elle peut le retirer (RG-20.7).

Invariants tenus : forme, catégorie et objets à l'entrée (INV-101 à INV-106, INV-111, INV-112, INV-158) ; non jouable → ni autorisé ni fait (INV-122) ; empreinte (INV-117) ; production (INV-118) ; vérification à la machine exécutante (INV-160, PROP-51, PROP-52) ; bail et consommation (PROP-50) ; « fait » du pilote = fait (INV-109) ; rapprochement par la source (PROP-30) ; geste rouvert (PROP-32).

# Session d'agent

![Session d'agent](session.png)

L'état est **une fonction du dernier rapport**, pas une machine : toute valeur rapportée est acceptée, un rapport plus vieux que `A_session` donne `Inconnu`, jamais `Active` (INV-124). Les seules transitions propres à l'outil sont le lancement, la reprise et le rattachement. « Attend le pilote » est dérivé des gestes. Une session introuvable reste listée tant qu'un geste ou une ressource la référence (RG-26.4).

# Chantier et cycle C-TDD

![Chantier et phases](chantier.png)

La liste de phases est propre au chantier (cycle du dépôt par défaut) et amendable par le pilote seul (RG-32.1, RG-32.6). Le cycle est **tenu** à deux endroits : au lancement d'une session (rôle de la phase courante seulement) et à l'exécution d'un go de fusion (toutes les phases avant la dernière validées) (RG-32.2). Fin : dernière phase validée et revue principale fusionnée ; une fusion externe avant donne `Terminé (hors cycle)` avec alerte (RG-32.7). `exige_pilote` vaut vrai par défaut.

# Ressource

![Cycle de vie d'une ressource](ressource.png)

Une ressource appartient à un chantier seulement par un marqueur posé à sa création, sinon elle est orpheline (RG-28.0). « Récupérable » est évalué au rendu par les règles paramétrables de sa sorte ; la règle par défaut d'une copie de travail lit la fusion dans la forge, squash compris (PROP-54). Rien de non sauvegardé, conversation non archivée comprise, n'est rendu sans le pilote (INV-129). L'écrivain unique (US-29) vient après la V1.

# Graphe des dépendances

![Graphe des dépendances](graphe.png)

| Sorte | Forme | Acyclique | Effet sur jouable | Règle |
|---|---|---|---|---|
| `bloque` | arête orientée | boucle refusée localement, signalée si fusion | cible non jouable tant que la source est active ou inconnue | RG-19.3 à RG-19.5 |
| `partie_de` | champ `parent` (un seul) | boucle refusée localement, signalée si fusion | aucun ; parent jamais fait seul ; `bloque` ancêtre ↔ descendant refusée | RG-19.7 |
| `remplace` | arête nouveau → ancien | oui | ancien supprimé (récupérable), arêtes `bloque` reportées | RG-19.8 |

Une arête retirée par un auteur non source n'est jamais rétablie par la réaffirmation d'une source (RG-19.9). `doublon_de`, `produit_par`, `lie_a` : plus tard.

# Ordre de la pile

Score `Σ w_i·f_i` sur la priorité, l'urgence, ce que l'élément débloque, le temps disponible et le temps nécessaire ; poids réglables, détail affiché (RG-9.6). Le score ne change le rang qu'à l'insertion d'un nouvel élément et sur « appliquer » (RG-9.7) : le geste courant ne saute jamais sous l'effet d'une variation du temps disponible.

# Arbitrages de Quentin

Sur la spec formelle (2026-12-05) : statut `inconnu` au socle ; `bloque`, `partie_de`, `remplace` en V1 ; ordre proposé par score, ordre final de l'utilisateur ; première réponse reçue par la machine exécutante ; phases propres au chantier et amendables ; actions du pilote par l'interface seule.

Sur la revue avocat du diable (2026-12-05) : OpenArbitre lance les sessions ; fenêtre de présence sur le modèle de `sudo` ; PWA locale avant le téléphone ; score appliqué à l'insertion et sur « appliquer » ; échec consommant sur cible critique seulement ; périmètre V1 ci-dessus.
