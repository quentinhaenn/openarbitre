# Fiche : la bande des gestes du harnais (état au 05/12/2026)

But : donner à un autre agent tout ce qu'il faut pour comprendre, reprendre ou
réécrire la « bande » (bandeau des gestes sous la conversation Claude Code), en
vue d'en faire une vraie application.

Le texte est générique : aucune donnée de projet, seulement l'outil.

## 1. Ce que c'est

Un orchestrateur Claude Code pilote plusieurs sessions de travail en parallèle.
Ces sessions ont parfois besoin de l'humain. La bande affiche, juste au-dessus
du champ de saisie de l'orchestrateur, **la file des gestes que l'humain doit
faire**, dans l'ordre, ainsi que des commandes courtes pour les traiter.

Il y a trois sortes de geste :

| Sorte | Symbole | Sens | Qui exécute |
|---|---|---|---|
| `go` | `go` | une commande prête ; l'humain l'autorise | l'agent |
| `mains` | ✋ | à faire à la main (console, Slack, e-mail) | l'humain, qui répond `fait #n` |
| `decision` | `?` | une question à options a/b/c | l'humain, qui répond `#n <lettre>` |

## 2. Architecture : 3 pièces séparées

```
liste de tâches Claude Code          kanban.py --json <liste>         mod « bande » (TSX)
~/.claude/tasks/<liste>/*.json  ──►  snapshot JSON (le contrat)  ──►  affichage + commandes « : »
+ `claude agents --json --all`       verdicts --geste <liste> <txt>
```

1. **Source de vérité** : la liste de tâches native de Claude Code (un fichier
   JSON par tâche). Un geste est une tâche avec `owner = "quentin"` (l'humain),
   et sa sorte est dans `metadata.kind`. Les dépendances passent par
   `blockedBy` et `blocks`. La session qui attend le geste est trouvée par
   `metadata.session` (son `sessionId`) ou par le `owner` des tâches bloquées.
2. **`kanban.py`** : Python, bibliothèque standard seulement, environ 300 lignes,
   tests dans `test_kanban.py`. Il est sans état, et c'est lui qui porte toute
   la logique :
   - `--json <liste>` : le relevé (snapshot), voir le contrat au §3 ;
   - `--geste <liste> "<texte>"` : les verdicts sur ce que l'humain a tapé
     (`go #12`, `fait #12`, `#12 b`). Les verdicts possibles sont `executer`,
     `relayer` (avec la session cible), `verifier`, `demander`, `rediger` et
     `refus` (avec la raison). Il ne fait que lire : c'est l'orchestrateur
     qui agit ;
   - `<liste>` seul : un kanban dans le terminal.
3. **Le mod `bande`** : un plugin Claude Code de type « mod », un seul fichier
   `hooks/register.tsx` d'environ 250 lignes. Il ne contient aucune règle
   métier : il affiche le snapshot et transforme les raccourcis `:` en texte
   tapé.

Cette séparation est la bonne base pour une application : **le JSON de
`kanban.py` est l'API**. Une interface web ou native peut le consommer tel
quel.

## 3. Contrat du snapshot (`kanban.py --json`)

```ts
type Snap = {
  liste: string; releve: number /* epoch s */; agents_ok: boolean; agents_age: number
  alertes: string[]            // tâches orphelines, sessions absentes, gestes sans sorte, cycle de dépendances…
  file: Geste[]                // gestes en attente, dans l'ordre : jouables d'abord, puis ceux qui débloquent le plus
  en_execution: Geste[]        // gestes autorisés et en cours
  compte: { go, mains, decision, sans_sorte: number }
  colonnes: Record<string, Carte[]>   // vue kanban de toute la liste
  remplis: [avecOwner: number, total: number]
}
type Geste = {
  id; kind: 'go'|'mains'|'decision'|null; sujet; jouable: boolean
  apres: {id, owner}[]         // ce qui le bloque encore
  debloque: number             // nombre de tâches qu'il débloque, de proche en proche
  age: number                  // secondes depuis la dernière modification
  cmd?; url?; domaine?         // URL acceptée seulement en https://domaine/chemin
  sessions: {[owner]: {sessionId, pid}}; executants: string[]
  // go       : portee 'staging'|'merge'|'brouillon'|'prod' (prod par défaut), empreinte (sha256 de cmd+portée, 6 car.), erreur
  // mains    : steps (2 à 4 étapes), etapes_ok
  // decision : question, options[]
  problemes: string[]
}
```

Les chaînes sont nettoyées des caractères de contrôle avant de sortir (pas
d'injection dans le terminal).

## 4. Le mod : ce qu'il fait

- **Ne s'active que** si le dossier de la session contient `ETAT.md` (c'est le
  marqueur d'une instance d'orchestration).
- **Relevé** : il vérifie chaque seconde le dossier de la liste (nom, taille et
  date des fichiers). Il ne relance `kanban.py` que si quelque chose a changé,
  ou toutes les 60 s, et jamais deux relevés à la fois. Le relevé est périmé
  après 30 s sans relevé complet. En cas d'échec, il garde le dernier snapshot
  et affiche l'erreur.
- **Bande** (au-dessus du prompt, 4 lignes au plus) :
  1. la première alerte, s'il y en a (`! … (+n)`) ;
  2. le geste courant : `▶ #id sym sujet → débloque n (+k gestes)`, ou
     « n gestes en attente de #x (owner) » si aucun n'est jouable ;
  3. le détail selon la sorte : portée, empreinte et commande (`go`) ;
     question et options (`decision`) ; domaine et étapes (`mains`) ;
  4. les commandes disponibles.
- **Ligne de statut** : `<instance> · N gestes (x go, y ✋, z ?) · ! alertes ·
  relevé HH:MM`.
- **Commandes `:`**, interceptées sur `prompt.submit` :
  - `:o` ouvre l'URL ;
  - `:c` copie la commande ;
  - `:f` devient « fait #n » ;
  - `:g <n>` devient « go #n » ;
  - `:n` passe au geste suivant ;
  - `:l` ouvre un volet avec la file complète.

  Les refus sont explicites : un go en prod doit être tapé « go #n » en toutes
  lettres ; `:c` est refusé sur un go (c'est l'agent qui l'exécute) ; un geste
  bloqué affiche ce qu'il attend.
- **Notification** système à chaque nouveau geste ✋ (toast si la notification
  échoue).
- **État persistant** (atoms) : `snapshot`, `dernierOk`, `erreur`, `courant`,
  `vus`.

## 5. Invariants de sécurité à garder dans toute réécriture

- L'humain seul autorise ; l'agent exécute. Un `go` porte une **empreinte**
  (hash de la commande et de la portée), pour qu'on autorise exactement ce qui
  a été affiché.
- Une portée `prod` exige le texte complet « go #n », est refusée si le geste a
  changé depuis moins de 30 s, et sa commande entière n'est visible que dans le
  volet.
- Pas de `go` sans commande, pas de caractères de contrôle, URL en https
  seulement, avec une forme stricte.
- Les verdicts sont calculés en lecture seule, à partir d'un relevé frais.
- Une file vide ou un relevé périmé n'affiche jamais une fausse sécurité :
  l'âge du relevé est toujours visible.

## 6. Spécifications C-TDD existantes

Le dossier `.ctdd/` du harnais contient tout le cycle qui a produit la bande :

| Fichier | Contenu |
|---|---|
| `01_story.md` | le besoin |
| `02_specs.md` | règles RG-x.y, contraintes C-n, risques R-n, référencées dans le code |
| `03_archi.md` | l'architecture |
| `04_plan.md` | le plan |
| `05_da_review.md` | la revue « avocat du diable » |
| `07_review.md` | la revue |
| `07b_ux_review.md` | la revue UX |
| `08_essai.md` | l'essai au clavier |
| `09_retours_ux.md` | les retours UX |

C'est la meilleure source pour réécrire la bande en application sans perdre
les règles.

## 7. Où sont les fichiers (machine d'origine)

| Quoi | Chemin |
|---|---|
| Source du mod | `~/Orchestration/harnais/bande/` (`hooks/register.tsx`, `hooks/bande.test.tsx`, `types/index.d.ts`, `.claude-plugin/plugin.json`, `hooks/hooks.json`) |
| Logique | `~/Orchestration/harnais/kanban.py`, `test_kanban.py` |
| Specs C-TDD | `~/Orchestration/harnais/.ctdd/` |
| Doc du modèle d'instance | `~/Orchestration/harnais/README.md` |
| Copie chargée par Claude Code (ne pas éditer) | `~/.claude/plugins/cache/harnais/bande/0.1.0/` |
| Marketplace locale | `harnais` → `~/Orchestration/harnais` (`~/.claude/plugins/known_marketplaces.json`) |
| Sans rapport avec la bande | `~/.claude/statusline.sh` (ligne de statut : dossier, branche, coût) ; `~/.config/starship.toml` (invite du shell) |

## 8. Pistes pour une application (à discuter, rien de tranché)

- Garder `kanban.py --json` et `--geste` comme API (ou les porter tels quels),
  et faire de l'interface un simple client.
- Ajouter un flux d'événements, en surveillant le dossier des tâches, plutôt que
  du relevé périodique.
- Faire des invariants C-TDD (§5) des tests de contrat partagés entre l'API et
  chaque interface.

## 9. Douleurs à l'usage (relevées sur 2 mois d'usage réel)

Tirées des retours de l'utilisateur, consignés au fil de l'eau. Chacune a coûté
de la confiance dans l'outil ; une réécriture doit les rendre impossibles par
construction, pas par consigne donnée à l'agent.

**Flux d'information**
1. **Tout arrive en même temps.** Plusieurs sessions rendent en parallèle ; une
   question en attente disparaît sous le rendu suivant. Besoin : un geste et une
   question à la fois, la question en attente reste épinglée.
2. **Mais la pile ne doit pas être cachée.** L'humain repriorise : il veut voir
   toute la file triée à la demande (client bloqué > bascule > conformité > fond),
   jamais en vrac dans la conversation. « Urgent, ça passe devant » existe mais
   doit être annoncé.
3. **Seulement ce qui reste.** En journée, rien de ce qui est fait : le fait va
   au récap du soir. Un rapport de session = une ligne s'il reste ou bloque
   quelque chose, sinon rien.
4. **Codes et numéros illisibles.** « #1094 », « L1-L5 », « PR #33 à #36 » ne
   disent rien : nommer en clair (dépôt + objet en une ligne). Les numéros restent
   dans les fichiers.
5. **Questions de cadrage :** celles qu'une session rend partent en bloc ; celles
   que l'agent pose en direct, une par message.

**Justesse de la file**
6. **La file grossit sans jamais se fermer.** La moitié des gestes affichés
   étaient déjà faits (PR fusionnée, secret posé). Avant tout affichage :
   rapprocher chaque geste de l'outil (PR, run, IAM, base) et fermer ce qui est
   fait ; l'invérifiable en une seule question groupée « fait ? ».
7. **Geste périmé qui revient en tête.** Une PR fusionnée restait citée dans la
   commande d'un geste et ressortait n°1. À la fusion, purger toute référence.
8. **« Fait » sur un geste à la main = fait.** Aucune réserve (« je ne peux pas
   vérifier »), aucune contre-enquête : la parole de l'humain suffit quand l'outil
   ne peut pas lire.
9. **Blocage invisible.** Une session en arrière-plan bloquée sur une demande de
   permission reste « busy » : l'avis d'inactivité ne part pas, l'humain le
   découvre lui-même. Le seul signal fiable est l'état réel
   (`claude agents --json --all` : `waitingFor: permission prompt`).

**Qui fait quoi**
10. **Trop de gestes renvoyés à l'humain.** Par prudence, les sessions rangent
    chez lui tout ce qui est sensible, y compris ce qu'un agent peut lancer
    (requête SQL, fermer une PR, commenter, rebase conflictuel). Il faut un
    critère net : n'est à l'humain que ce que lui seul peut faire (console tierce,
    MFA, valeur de secret, approbation qui l'engage, vraie décision).
11. **Go déjà donné mais l'agent est bloqué** (mode auto, bug d'outil) : un autre
    agent exécute la même commande, sans redemander de go. Trois rebonds pour une
    même fusion ont été vécus.
12. **« Fait » annoncé → prévenir la session qui détient le sujet**, pas vérifier
    à sa place. L'orchestrateur décide et relaie, les sessions exécutent.
13. **Go ambigu.** « Go pour 2 » sur une liste numérotée a failli approuver une
    PR encore en développement. Une approbation au nom de l'humain se confirme
    objet par objet, et seulement si la tête n'a pas bougé depuis la revue.

**Forme des gestes**
14. **Pas d'enrobage.** Un geste = la commande ou l'étape + une ligne sur ce que
    ça débloque. Jamais « comment j'interpréterai le résultat », jamais de
    justification de la règle (« c'est toi parce que c'est la prod »).
15. **Les gestes en console n'avaient pas de forme.** Un seul champ `cmd` ne
    décrit pas « ouvre telle URL, tel écran, saisis telle valeur » : d'où la sorte
    `mains` (URL + 2 à 4 étapes). À garder.
16. **Agir depuis la vue.** Recopier une commande d'un terminal à l'autre est
    rédhibitoire ; le kanban d'origine en terminal séparé (écran effacé qui
    pollue l'historique, une seule couleur, lecture seule) a été abandonné pour ça.
17. **Commandes à coller courtes** : le collage coupe les longues lignes ; une
    commande longue devient un script.

**Robustesse**
18. **Redémarrages fréquents** (machine, panne, contexte vidé) : tout l'état doit
    vivre dans des fichiers, et la reprise se fait sur « on en était où » ; une
    reprise de session crée un nouvel identifiant qu'il faut reporter.
19. **Sessions parallèles sur le même dépôt** : un arbre de travail par session,
    sinon HEAD et l'index se marchent dessus. Les worktrees s'accumulent ensuite
    (dizaines de Go) : le ménage doit faire partie de l'outil.
20. **Un seul écrivain par ressource partagée** (verrou explicite : qui, quoi,
    depuis quand, pourquoi encore tenu).

## 10. Cadrage de l'application (en cours, besoins d'abord)

Réponses de l'utilisateur, une question à la fois.

- **B1 — Public.** À terme pour d'autres que lui, et pas forcément avec Claude :
  l'app ne doit pas dépendre de Claude Code (ni de sa liste de tâches, ni du
  système de mods). Conséquence : la source de vérité et le contrat
  (snapshot, verdicts) deviennent indépendants de l'agent ; Claude Code n'est
  qu'un branchement parmi d'autres.
- **B2 — Utilisateurs, pour l'instant.** Des personnes qui pilotent elles-mêmes
  plusieurs agents en parallèle. Pas encore de destinataires de gestes qui ne
  pilotent rien.
- **B3 — Cycle de vie des artefacts et charge de la machine.** Chaque chantier
  laisse derrière lui des worktrees, des images et volumes Docker, des projets
  compose, des caches de build et des sessions d'agent arrêtées mais toujours
  présentes (une trentaine à un moment donné). Le ménage est aujourd'hui
  manuel et périodique, et la pression monte sur le disque, le processeur et
  l'abonnement LLM. Exemple du 05/12 : 44 worktrees (5 Go) et 72 Go de Docker
  libérés à la main, 47 worktrees restants à trier. Besoin : que l'outil
  connaisse ce que chaque chantier a créé et le rende à sa fin, sans tri à la
  main.
- **B4 — Limites d'usage et coût LLM, liés.** Les deux pèsent, et ensemble :
  plus de sessions = plus de coût et des limites atteintes qui bloquent des
  sessions. Réponse actuelle de l'utilisateur : des hooks et des agents par
  rôle (lecteur, codeur…) sur des modèles à très faible coût, le modèle cher
  restant pour décider et réfléchir sur la spécification, avec un niveau de
  réflexion qui peut varier selon la tâche. Besoin : que l'outil porte cette répartition par rôle
  comme un principe de base, pas comme un réglage caché dans chaque session.
- **B5 — Quand une limite tombe.** Prioritaire : (a) la voir venir avant
  qu'elle tombe ; (c) que le travail continue sans l'humain (bascule sur un
  autre modèle, ou attente puis reprise automatique). Secondaire, pour plus
  tard : (b) savoir quel chantier a consommé, utile pour s'améliorer.
- **B6 — C-TDD intégré, les deux faces.** (a) Le cycle d'un chantier imposé et
  suivi par l'app (besoin → specs → avocat du diable → plan → code → revue, une
  phase ne s'ouvre qu'après validation de la précédente). (b) Les règles des
  specs vérifiées pour de vrai : un **compilateur C-TDD**, déjà commencé par
  l'utilisateur, transforme les règles (invariants, propriétés, etc.) en
  contraintes exécutables, et non en simples consignes données à l'agent.
  Il vit dans le dépôt perso de l'utilisateur (pas sur la machine d'origine de
  cette fiche) : partir de lui, ne pas le réécrire.
- **B7 — Répondre de partout.** Depuis tout appareil où l'utilisateur est
  connecté (ordinateur pro, ordinateur perso, téléphone), pour donner un go ou
  trancher une décision. Chaque appareil garde une base locale (sécurité des
  données) et se synchronise avec les autres de temps en temps. Ce modèle est
  déjà décrit dans le cadrage d'OpenArbitre (projet perso de l'utilisateur,
  `CADRAGE.md`, décisions du 02/11) : socle Rust local-first, SQLite local,
  serveur de synchro auto-hébergé, toute la logique dans le socle, interfaces
  PWA / CLI / serveur MCP qui le réutilisent.
- **B8 — L'app, c'est OpenArbitre.** La bande est un premier jet, une première
  étape, de l'app de gestion agentique que l'utilisateur imagine, et cette app
  est OpenArbitre (son cadrage du 02/11 en est le socle). Elle se rapproche de
  la nouvelle interface « projet » de l'app Claude Code.
- **B9 — Périmètre.** L'app gère : les chantiers et leur cycle C-TDD ; les
  agents et sessions (état réel, modèle attribué) ; les gestes et décisions en
  attente ; les ressources créées par chaque chantier, rendues à la fin ; la
  consommation LLM et les limites qui approchent. Et aussi : la planification,
  le rendu des livrables, l'organisation de la journée, la gestion des
  interruptions, la priorisation.
- **B10 — Outils existants.** Les outils de capture et de rituel déjà en place
  (capture d'interruption, d'idée, de priorité ; plan du jour, plan de la
  semaine, récap du soir, retex hebdo) sont eux aussi des premiers jets : l'app
  les intègre et les améliore, elle ne se contente pas de les lire.
- **B11 — Cloisonnement des contextes (V2).** Séparer employeur, perso et
  futurs clients pour qu'aucune donnée ne passe de l'un à l'autre, synchro
  comprise. Voulu, mais la difficulté de gestion est incertaine : amélioration
  de V2, pas un prérequis de V1.

### Face au plan existant d'OpenArbitre (lu le 05/12 sur `main`)

Ordre déjà décidé (`CADRAGE.md`, `.ctdd/cadre/04_plan.md` v3) : socle →
module planning → module decision diff. Garde-fou : aucun nouveau module avant
10 entretiens de design partners.

| Besoin | Déjà prévu | Où |
|---|---|---|
| Gestes et décisions en attente, pile triée consultable, question plutôt qu'arbitrage seul (B9, douleurs 1-2) | oui | module planning, besoins 1, 4, 8 |
| Journée, charge, capacité, priorités (B9) | oui | module planning |
| Répondre de partout, base locale, synchro (B7) | oui | socle (SQLite, relais, PWA) |
| Indépendant de Claude (B1) | oui | principe « indépendant de toute IA » (MCP + adaptateur multi-modèles) |
| Règles compilées en contraintes (B6 b) | oui | module decision diff (compilateur d'invariants sans LLM) |
| Graphe des PR trié par priorité mesurée | backlog | BL-1 (planning) |
| Cycle C-TDD imposé par chantier (B6 a) | **non** | — |
| Agents et sessions : état réel, blocages, modèle par rôle (B4, douleur 9) | **non** | — |
| Ressources créées par un chantier, rendues à sa fin (B3) | **non** | — |
| Consommation LLM, limite vue à l'avance, reprise sans l'humain (B5) | **non** | — |
| Intégrer interrupt / idea / prio / rituels (B10) | partiel | planning (gestes, engagements) ; captures et rituels non nommés |
| Livrables (B9) | **non** | — |

**Décision du 05/12 :** le garde-fou « aucun nouveau module avant 10 entretiens
de design partners » est retiré : l'app sert d'abord son auteur, les autres
ensuite. À reporter dans `CADRAGE.md` d'OpenArbitre (section « Module decision
diff ») et dans RG-G8 / R-6 du plan.

**Décision du 05/12 : un module « agents » à part.**
- **Socle** : l'élément générique (geste, décision, engagement), la relation
  « bloque » (déjà voulue par BL-1) et les adaptateurs de source. Ainsi aucun
  module ne dépend d'un autre (règle du cadrage).
- **Module agents** : l'exécution. Chantiers et leur cycle C-TDD, état réel
  des sessions (actif, bloqué sur permission, arrêté), modèle par rôle,
  ressources créées et rendues à la fin du chantier, consommation LLM et
  limites. Il produit des gestes, il ne les ordonne pas.
- **Module planning** : la décision. Il trie les gestes avec le reste, gère la
  charge de la journée, pose des questions plutôt que d'arbitrer seul.
- **Ordre dans le module agents** : 1) adaptateur qui lit les tâches des
  agents (équivalent de `kanban.py --json`) et les verse dans la pile du
  planning, c'est-à-dire la bande refaite dans OpenArbitre ; puis une story
  chacun pour les ressources, la consommation, le cycle C-TDD imposé.

Suite du cadrage : options pour la première story (forme de l'adaptateur,
sources supportées), puis avocat du diable, puis décision. À mener dans la
session perso, sur le dépôt OpenArbitre.
