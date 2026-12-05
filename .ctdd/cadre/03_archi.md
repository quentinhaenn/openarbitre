# Cadrage Architectural — OpenArbitre, cadre global (socle, planning, decision diff, agents)

## Traçabilité
- Sources : `.ctdd/cadre/02_specs.md` (sections « Arbitrages » incluses, elles font foi), `.ctdd/cadre/01_story.md` (arbitrages de fin), `CADRAGE.md`, `.ctdd/cadre/inputs/plan-decision-diff-2026-10-02.md` (partie C ; le cadrage l'emporte).
- Date : 2026-11-02, étendu le 2026-12-05 (élément du socle, mémoire partagée, module agents, gestes un par un : section « Extension du 2026-12-05 », en fin de document, qui l'emporte sur les parties antérieures là où elles divergent) · Statut : DRAFT · Cycle sans code.
- Codebase relevée : workspace Cargo vide le 2026-11-02 ; relevée à nouveau le 2026-12-05 après ST-01 à ST-04 (voir « Extension du 2026-12-05 », « Codebase de départ »).

## Synthèse

1. **Un seul primitif de données : le journal d'écritures.** Chaque changement est une écriture `(donnée, champ, valeur, HLC, appareil, auteur)`. Fusion de synchro, import, concurrence CLI/GUI, historique, versions écartées et journal de l'assistant en découlent tous. La fusion est une fonction pure du cœur (`@Invariant`), testable sans stockage.
2. **Deux graphes de compilation.** Ce qui tourne dans la PWA (wasm32) : `arbitre-core` et `arbitre-plan`. Tout le reste est natif. Les dépendances lourdes (rusqlite natif, tree-sitter, HTTP agenda et IA) restent hors du graphe wasm. Une CI `--target wasm32-unknown-unknown` tient cette frontière dès la première story.
3. **Une crate par module, et le graphe Cargo comme garde-fou de RG-G2.** `arbitre-plan` et `arbitre-diff` ne dépendent que d'`arbitre-core`. Une dépendance entre modules ne compile pas.
4. **Catalogue d'actions comme source unique des surfaces.** La CLI, le serveur MCP et l'interface sont des adaptateurs du catalogue. La parité (INV-10) est vérifiée par un test sur le catalogue, sans être maintenue à la main.
5. **L'agenda et l'IA ne sont accessibles qu'en natif.** Le recalcul tourne sur l'ordinateur (arbitrage CONFLIT-7/8) et le téléphone reçoit le résultat par la synchro. La PWA ne détient ni jeton OAuth ni clé d'IA.
6. **Le stockage est derrière un port défini par le journal, pas par SQL.** Si le spike SQLite-WASM échoue, le repli (journal dans IndexedDB) ne coûte qu'un adaptateur.

---

## Périmètre codebase

### État de l'existant

| Élément | Contenu | Constat |
|---|---|---|
| `Cargo.toml` (workspace) | `resolver = "3"`, `members = ["crates/*"]`, `workspace.package` (edition 2024, Apache-2.0) | Sain. À garder. Pas de `workspace.dependencies` (chrono est dupliqué entre les deux crates). |
| `crates/core` (`arbitre-core`) | `lib.rs` = fonction `add` de `cargo new` ; dépend de `chrono` (feature `clock`) et `rusqlite` (`bundled`) | **Dépôt git imbriqué** (`crates/core/.git`) et deux dépendances incompatibles avec le rôle du cœur : voir Anti-patterns. |
| `crates/cli` (`arbitre`) | `main.rs` « Hello, world! » ; dépend de `arbitre-core`, `chrono`, `clap` (derive) | Sain. |
| `.pre-commit-config.yaml` | gitleaks local (`--staged`) | Conforme à RG-G9. Protection à l'envoi côté GitHub encore à activer (geste, pas une story). |
| `.gitignore` | `/target`, `.ctdd/cadre/inputs/` | OK : le plan du 2026-10-02 reste hors dépôt public. |
| Historique git | aucun commit | Les anti-patterns se corrigent avant le premier commit, sans réécrire d'historique. |

Aucun pattern applicatif n'est en place. Le présent cadrage instaure les patterns, et le Planner s'y conforme.

### Crates cibles

Chaque crate naît avec la **première story qui en a besoin**, pas avant. La colonne « Cible » est une contrainte de compilation, vérifiée en CI.

| Crate | Rôle | Cible | Dépend de | Naît avec |
|---|---|---|---|---|
| `arbitre-core` (existe) | Socle sans E/S : HLC, écriture, fusion, journal (modèle), port `Store`, port `Clock`, mécanisme de modules, catalogue d'actions, modèle d'erreur et codes de retour, format d'export, enveloppe chiffrée | **wasm32 + natif** | serde, crypto AEAD en Rust pur | 1re story du socle |
| `arbitre-sqlite` | Adaptateur `Store` sur rusqlite (WAL, transactions) | natif (wasm si S1 le permet) | core, rusqlite | 1re story de persistance |
| `arbitre-plan` | Module planning : règles pures (capacité, charge, placement, urgence, questions, plan de blocs, réconciliation) et port `Agenda`. **Depuis le 2026-12-05, l'élément vit au socle (CONFLIT-18)** : le planning n'en porte que l'extension (rang, priorité, durée, jour, urgence, sujet public) | **wasm32 + natif** | core | 1re story planning |
| `arbitre-calendar` | Adaptateurs du port `Agenda` : Google Calendar, puis CalDAV | natif | plan, client HTTP | 1re story agenda |
| `arbitre-diff` | Module decision diff : faits de code, fichier d'invariants, vérification, extraction, fichier de décisions, écart entre itérations, candidats | natif | core, tree-sitter ou parseur Ruff (S4) | 1re story decision diff |
| `arbitre-ai` | Adaptateur du port `Ia` : protocole Anthropic et protocole compatible OpenAI (GPT, Mistral, Ollama/local) | natif | core, client HTTP | story US-18 (ou 1re story qui sollicite l'IA) |
| `arbitre-relay` | Relais : stocke et resservit des enveloppes opaques, authentification par jeton | natif | core (format d'enveloppe seulement) | 1re story synchro |
| `arbitre` (cli, existe) | Binaire : CLI dérivée du catalogue, serveur MCP (`arbitre mcp`), `arbitre relay serve`, installation du planificateur système, câblage des adaptateurs natifs | natif | toutes les crates natives | existe |
| `arbitre-web` | PWA Leptos (CSR), worker de stockage, client de synchro | **wasm32** | core, plan, (adaptateur stockage navigateur) | après S1/S2 |

**Règle de placement** : tout ce qui servira à une autre surface (Tauri plus tard, relais) va dans une crate bibliothèque. `arbitre` (cli) ne contient que l'analyse d'arguments, le rendu et le câblage. Le serveur MCP vit dans `arbitre` (cli), parce que Tauri n'en a pas besoin. On l'extrait le jour où une autre surface le réclame.

### Graphe de dépendances

```
                    ┌────────────── arbitre-core ──────────────┐   (wasm32 + natif, aucune E/S)
                    │            ▲            ▲                │
            arbitre-plan    arbitre-diff   arbitre-sqlite   arbitre-relay   arbitre-ai
           (wasm + natif)    (natif)         (natif)          (natif)        (natif)
              ▲     ▲           ▲               ▲                ▲              ▲
   arbitre-calendar │           │               │                │              │
        (natif)     │           │               │                │              │
              ▲     │           │               │                │              │
              └─────┴───────────┴───── arbitre (cli + mcp) ──────┴──────────────┘
                    │
              arbitre-web (wasm32) ── core, plan, stockage navigateur
```

Arêtes interdites, vérifiées mécaniquement :
- `arbitre-plan` ↛ `arbitre-diff` et l'inverse (RG-G2, INV-22). Cargo refuse déjà un cycle. L'arête dans un seul sens est détectée par un contrôle CI sur `cargo metadata`.
- `arbitre-core`, `arbitre-plan` ↛ toute crate qui ne compile pas en wasm32. Contrôle CI : `cargo check --target wasm32-unknown-unknown -p arbitre-core -p arbitre-plan`.
- `arbitre-relay` ne dépend que du format d'enveloppe : il ne détient aucune clé. RG-2.8 tient par construction, et la dépendance ne fait que le refléter.

### Arborescence ciblée

```
Cargo.toml                       ← + [workspace.dependencies] (versions partagées)
crates/
├── core/                        ← arbitre-core (retirer .git imbriqué, rusqlite, chrono/clock)
│   └── src/
│       ├── hlc.rs               ← horloge logique hybride, départage par appareil
│       ├── write.rs             ← écriture (donnée, champ, valeur, HLC, appareil, auteur)
│       ├── merge.rs             ← fusion pure, versions écartées, conflits
│       ├── store.rs             ← port Store, erreurs de stockage
│       ├── clock.rs             ← port Clock
│       ├── module.rs            ← trait Module, registre, activation
│       ├── catalog.rs           ← descripteurs d'actions, contexte d'exécution
│       ├── error.rs             ← catégories d'erreur → codes de retour
│       ├── export.rs            ← format d'export (journal) et import = fusion
│       └── envelope.rs          ← enveloppe AEAD versionnée
├── sqlite/                      ← arbitre-sqlite
├── plan/                        ← arbitre-plan (élément : extension seulement, voir l'extension du 2026-12-05)
│   └── src/ (item, capacity, placement, questions, blocks, reconcile, duration, agenda_port)
├── calendar/                    ← arbitre-calendar (google/, caldav/ plus tard)
├── diff/                        ← arbitre-diff
│   └── src/ (facts/, python/, invariants, check, extract, decisions, delta, candidates)
├── ai/                          ← arbitre-ai
├── relay/                       ← arbitre-relay
├── cli/                         ← arbitre (cli/, mcp/, scheduler/)
└── web/                         ← arbitre-web (Leptos CSR, manifest, service worker)
.github/workflows/               ← CI : tests, wasm32 check, frontières, gitleaks
action.yml (ou dépôt séparé)     ← GitHub Action de decision diff (AC-15.1)
```

Les noms de fichiers sont indicatifs. Seules les frontières de crate et les ports sont structurants.

---

## Patterns à instaurer

| Pattern | Localisation | Ce qu'il porte | Règles servies |
|---|---|---|---|
| **Journal d'écritures + projection** | `core::write`, `core::merge`, `Store` | Toute mutation est une écriture horodatée HLC, ajoutée au journal. L'état courant est la projection « dernière écriture gagne » par champ. Une suppression est une écriture `supprimé` (tombstone). | RG-1.3/1.4, RG-2.1–2.4, RG-3.6, RG-4.6, RG-6.2, INV-2, 4–7 |
| **Cœur fonctionnel, coquille impérative** | `arbitre-plan`, `arbitre-diff`, `core::merge` | Les règles sont des fonctions pures sur des valeurs. Les E/S (stockage, agenda, git, IA, réseau) restent aux bords, derrière des ports injectés. | Tous les `@Invariant` testables sans simulateur ; `@Property` testées avec simulateurs |
| **Ports et adaptateurs** | ports dans `core` / `plan`, adaptateurs dans les crates natives ou web | Les ports sont `Store`, `Clock`, `Transport`, `Ia`, `Agenda` et l'accès au dépôt. Chaque port a un adaptateur réel et un simulateur. | Tous les simulateurs listés dans les specs |
| **Catalogue d'actions** | `core::catalog`, implémenté par chaque module | Chaque action a un nom, un schéma d'entrée et un schéma de sortie, porte un drapeau « mutante » et une classe de journalisation (suppression/déplacement), et expose une exécution. Les surfaces sont dérivées du catalogue. | RG-3.1–3.4, RG-4.1, RG-5.4, RG-6.4, INV-10–15, 23, 28 |
| **Identifiants déterministes** | blocs, bloc quotidien, questions, décisions | L'identité dérive du contenu (élément, jour, situation, catégorie et objet), pas du hasard ni de l'appareil. Deux appareils qui produisent la même chose produisent la même clé, et la fusion déduplique. | RG-10.7, RG-13.7, AMB-22, RG-17.1, INV-56, 76 |
| **Rang par indexation fractionnaire** | `plan::item` | Le rang est une clé ordonnable, insérée entre deux voisins, départagée par l'identifiant. Déplacer un élément n'écrit que son propre rang, et l'ordre reste total après n'importe quelle fusion. | RG-9.1, RG-9.2, CONFLIT-2, INV-38, 39 |
| **Réconciliation déclarative** | `plan::reconcile` | Une fonction pure prend le plan de blocs attendu et les événements de l'outil effectivement lus, et rend des opérations d'agenda. Elle ne reçoit jamais d'événement tiers. | RG-10.1–10.7, RG-12.1, PROP-10, 14, 15, 16 |
| **Rapports déterministes** | `arbitre-diff` | Tout parcours est trié (fichiers, invariants, violations) dans des structures ordonnées, sans dépendre de l'ordre d'un `HashMap` ni du système de fichiers. | RG-15.2, INV-65 |
| `workspace.package` (existant) | `Cargo.toml` | Édition et licence héritées. À étendre avec `workspace.dependencies`. | — |

---

## Modèle de données du socle

Ce paragraphe est structurant : c'est le contrat entre le socle et les modules.

| Notion | Forme | Remarques |
|---|---|---|
| Donnée | `(module, genre, id)` + ensemble de champs | Le socle ignore le schéma métier. Les valeurs sont sérialisées et opaques pour lui. Le module valide. |
| Écriture | `(donnée, champ, valeur, hlc, appareil, auteur)` | `auteur` ∈ {utilisateur via CLI, GUI, assistant via MCP, système via recalcul}. Le journal de l'assistant (RG-4.6) est une requête sur le journal, et l'atomicité action+trace (« les deux ou aucune ») est gratuite. |
| HLC | (temps physique, compteur logique, appareil) | Arbitrage CONFLIT-4/5. Ordre total et causal. L'horloge physique vient du port `Clock`. |
| Projection | état courant par champ | Calculée par la fusion. Matérialisée par l'adaptateur de stockage ou tenue en mémoire (quelques centaines d'éléments). |
| Versions écartées | écritures perdantes, conservées dans le journal | Le journal n'est jamais compacté en v1. Voir Contraintes, plafond. |
| Conflit signalé | champ modifié des deux côtés depuis la dernière synchro | Le stockage tient un **filigrane par appareil pair** (dernier HLC reçu de lui). Un écrasement séquentiel n'est pas un conflit. |
| Activation des modules | réglage local de l'appareil, non synchronisé | Arbitrage AMB-12. Les données de tous les modules se synchronisent toujours. Le stockage ne filtre pas par activation : c'est le registre de modules qui filtre. |
| Export | fichier texte : en-tête (format, version) + écritures, une par ligne | Lisible (AC-1.3). `import(T, F) = fusion(T, écritures(F))` donne INV-2 par construction. INV-3 : tout le fichier est validé avant une transaction unique. |
| Enveloppe de synchro | `(n° de format, appareil, séquence, nonce, chiffré AEAD d'un lot d'écritures)` | Arbitrage MANQUE-6. Le numéro de format et l'appareil auteur sont présents dès v1, pour qu'on puisse signer plus tard sans migration. |

**Validation après fusion (CONFLIT-1).** La fusion du cœur est aveugle au métier. Chaque module expose un crochet de revalidation des données touchées par une fusion ou un import. Une donnée invalide est conservée et marquée, puis elle donne lieu à une question (RG-G6). Sur un appareil où le module est désactivé, la revalidation a lieu à l'activation.

**Données du module decision diff.** Leur source de vérité est **le dépôt de code** : fichier d'invariants et fichier de décisions, versionnés. Le stockage local ne porte au plus que des réglages. Conséquence : `arbitre diff` doit fonctionner sans stockage local initialisé (CI) — voir Points à trancher, D-2.

---

## Interfaces à définir

Ces signatures sont en pseudo-notation, sans code. Le Skeleton les traduira.

### Ports du socle (`arbitre-core`)

```
Port Clock:
    - now() -> Instant UTC
    - fuseau() -> Fuseau          // limites de jour (AMB-8) ; base des fuseaux embarquée, wasm compris

Port Store:
    - appliquer(lot d'écritures) -> Result   // atomique : tout ou rien (RG-1.6, 1.7, INV-3)
    - etat(donnée) / parcourir(module, genre) -> projection
    - journal(donnée, champ) -> écritures     // versions écartées, historique
    - ecritures_depuis(filigrane) -> écritures   // pour la synchro et l'export
    - filigrane(appareil pair) / avancer_filigrane(...)
    - appareil() -> IdAppareil
    Erreurs : StockagePlein, Corrompu, Indisponible

Fonction pure fusion(projection, écritures entrantes, filigranes) -> (projection', écartées, conflits)
    // commutative, associative, idempotente (INV-5)

Trait Module:
    - id()                                   // "plan" | "diff"
    - actions() -> [DescripteurAction]
    - executer(action, entrée, Contexte) -> Result<Sortie>
    - revalider(données fusionnées) -> [Problème]   // CONFLIT-1

DescripteurAction:
    - nom, résumé, schéma d'entrée, schéma de sortie
    - mutante: bool
    - journalisée_comme: aucune | suppression | déplacement   // RG-4.6

Contexte (fourni par la surface):
    - auteur (surface), clock, vue Store restreinte à l'espace du module (INV-22), ia: Option<Port Ia>

Sortie:
    - valeur structurée (canonique, sérialisable) + rendu humain dérivé   // INV-13

Catégorie d'erreur -> code de retour                               // INV-12, 14, AMB-16
    usage | refus métier | violation (diff) | erreur d'outil | module non activé

Port Transport (synchro):
    - pousser(enveloppes) / tirer(depuis curseur) -> enveloppes
    // natif : client HTTP ; web : fetch

Port Ia:
    - completer(requête structurée, délai) -> Result<réponse structurée>
    Erreurs : NonConfiguré, Injoignable, CléRefusée, DélaiDépassé   // RG-4.5
```

### Ports et fonctions du module planning (`arbitre-plan`)

```
Port Agenda (lecture, plusieurs agendas):
    - occurrences(agenda, intervalle) -> [Occurrence]    // récurrences déjà dépliées (arbitrage)
Occurrence: début, fin, journée_entière, absence, réponse (acceptée/déclinée/…), occupé/disponible, marqueur_outil?

Port Agenda (écriture, un seul agenda):
    - evenements_de_l_outil(intervalle) -> [ÉvénementOutil]   // filtrés par marqueur opaque
    - appliquer(OpérationAgenda) -> Result
    // l'adaptateur refuse toute opération sur un événement sans marqueur (défense en profondeur, PROP-14)

Fonctions pures:
    capacite(jour, occurrences comptées, règles) -> minutes            // RG-8.1, 8.2
    charge(jour, éléments) ; debordement(jour)                          // RG-8.3, 8.4
    placer(pile, capacités, jours candidats) -> affectations + avertissements   // RG-13.1–13.3
    questions(situation) -> [Question à id déterministe]               // RG-13.5, 13.7
    plan_de_blocs(éléments planifiés) -> blocs attendus                 // RG-10.1, 10.2, 11.*
    reconcilier(blocs attendus, événements de l'outil) -> [OpérationAgenda] + déplacements lus  // RG-10.*, 12.1
    duree_proposee(élément, corrections) ; semblable(e1, e2)            // RG-7.*

Orchestration recalcul(now, Store, Agenda) :
    lire occurrences -> capacités datées (« lu le », RG-8.5) -> déplacements entrants
    -> placement des nouveaux (AMB-6) -> questions -> réconciliation des blocs
    // idempotent (INV-56) ; rattrapage sûr au démarrage
```

Le planning stocke **les capacités calculées par jour, avec leur date de lecture**. Il ne stocke pas les occurrences d'agenda. Le téléphone affiche ainsi capacité et fraîcheur sans recevoir le contenu des réunions.

### Fonctions du module decision diff (`arbitre-diff`)

```
Faits de code (modèle neutre, indépendant du langage):
    imports, appels, annotations de type, symboles publics, chacun avec emplacement (fichier, ligne)
    // nouveau langage = nouvel extracteur de faits ; les familles d'invariants ne changent pas

Reader::read(instantané) -> Extraction                                         // RG-15.4, 15.5 (amendement ST-22)
    // un lecteur par langage, enregistré dans arbitre-diff::readers() ; il reçoit tout le dépôt (chemins + lecture à la demande)
    // les lecteurs sont des modules d'arbitre-diff (arbitre-diff::rust) jusqu'à ce qu'une troisième grammaire justifie un crate par langage
lire_invariants(fichier) -> Invariants | Erreur(invariant fautif, raison)      // RG-14.*
verifier(faits, invariants) -> Verdict + rapport trié                          // RG-15.*, fonction pure
    // invariants appliqués = union(base, tête) ; affaiblissement ou retrait -> alerte distincte (arbitrage CONFLIT-12)
decisions_structurelles(faits base, faits tête, changements) -> [Décision à id de contenu]   // RG-16.1, 16.5, 16.6
couverture(décision, verdict) -> respecte | viole | non couverte               // RG-16.2
ecart(décisions n−1, décisions n, fichier de décisions) -> ajoutées, retirées, modifiées, acceptations perdues   // RG-17.*, arbitrage CONFLIT-13
candidats(dépôt, Port Ia) -> [Candidat] ; preuves et contre-exemples = verifier(...)   // RG-18.*

Port Dépôt (accès git):
    - fichiers(réf) / contenu(réf, chemin) / fichiers_modifiés(base, tête)
    // ST-22 : la liste `git` + une fonction de lecture, sans trait ; ST-24 en fait une fonction de lecture de révision
```

Publication sur la PR (AC-16.4) : l'outil rend la liste en Markdown, et la GitHub Action la poste. `arbitre-diff` ne contient pas de client GitHub.

---

## Flux principaux

| Flux | Chemin | Points d'attention |
|---|---|---|
| Écriture locale (toute surface) | surface → catalogue → `Module::executer` → validation → lot d'écritures → `Store::appliquer` (transaction) → confirmation | « Confirmée » = transaction validée (AMB-21, RG-1.6). Sur l'ordinateur, la CLI, le MCP et le recalcul partagent le même fichier SQLite (WAL). |
| Synchro | `Store::ecritures_depuis` → enveloppe AEAD → `Transport` → relais → autre appareil → déchiffrement (rejet si altéré) → `fusion` → revalidation module | Le relais est facultatif (RG-2.6). La date de la dernière synchro réussie est stockée par appareil. |
| Recalcul du matin | planificateur système → `arbitre plan recalcul` (natif) → `recalcul(...)` → écritures + opérations d'agenda | Seul un appareil natif parle à l'agenda. Le téléphone reçoit capacités, questions et jours planifiés par la synchro. |
| Vérification decision diff | `arbitre diff check` (local ou Action) → `Port Dépôt` → faits base/tête → invariants base ∪ tête → verdict → code de retour | Sans réseau ni IA (INV-64) ; sans stockage local (D-2). |
| Revue de décisions | `arbitre diff` → décisions + écart → acceptation/rejet → fichier de décisions écrit dans le dépôt → commit avec la PR | Écrit par la CLI ou le MCP. Rien ne s'accepte depuis la page GitHub en v1. |

---

## Classification DDD

Trois bounded contexts : **Socle**, **Planning**, **Decision diff**. Les modules ne se touchent jamais. Le socle les touche par le trait `Module` et le catalogue.

| Composant | Zone | Rigueur C-TDD |
|---|---|---|
| HLC, fusion, tombstones, versions écartées, détection de conflit | Core Domain | Full C-TDD — Mutation ≥ 85 %, CI > 0,95. Tests par propriétés (commutativité, associativité, idempotence). |
| Import = fusion, import atomique, export intégral | Core Domain | Full C-TDD |
| Capacité, charge, débordement, placement, urgence | Core Domain | Full C-TDD |
| Questions (id déterministe, rien ne bouge sans réponse) | Core Domain | Full C-TDD |
| Plan de blocs, réconciliation, confidentialité des blocs (RG-11.*) | Core Domain | Full C-TDD ; PROP-14 bloquant |
| Rang fractionnaire, pile | Core Domain | Full C-TDD |
| Vérification des invariants de dépôt (3 familles), verdict | Core Domain | Full C-TDD ; déterminisme testé par permutation de l'ordre des fichiers |
| Identité de décision, écart entre itérations, acceptations perdues | Core Domain | Full C-TDD |
| Enveloppe AEAD, dérivation de clé | Supporting (sécurité) | Full C-TDD malgré la zone : vecteurs de test, rejet des altérations |
| Catalogue d'actions, registre de modules, parité, codes de retour | Supporting | C-TDD standard ; test de conformité générique appliqué à chaque module |
| Durée proposée, proximité d'intitulés | Supporting | C-TDD standard |
| Extracteur de faits Python, décisions structurelles | Supporting | C-TDD standard + harnais d'évals (MANQUE-1) pour la précision |
| Candidats d'invariants (IA) | Supporting | C-TDD standard, fournisseur simulé |
| Adaptateur SQLite, stockage navigateur | Generic | Classic AI-Assisted + propriétés d'arrêt brutal et de disque plein |
| Adaptateurs Google Calendar / CalDAV | Generic | Classic AI-Assisted + tests de contrat |
| Adaptateur IA multi-fournisseurs | Generic | Classic AI-Assisted + tests de contrat |
| Relais HTTP | Generic | Classic AI-Assisted |
| Rendu CLI, transport MCP, UI Leptos, planificateur système, GitHub Action | Generic | Classic AI-Assisted |

---

## Dépendances

### Internes : graphe des briques

Une flèche se lit « est requis par ». Le Planner découpe dans ce graphe. RG-G1 exige seulement que les briques du socle **dont une story dépend** soient livrées, pas tout le socle.

```
[S-1] HLC + écriture + fusion (pur)
   └─► [S-2] Store + arbitre-sqlite + export/import
          └─► [S-3] Module + catalogue + CLI dérivée + codes de retour + --json
                 ├─► [S-4] MCP dérivé du catalogue (+ journal assistant)
                 ├─► [P-1] Pile : élément, validité, cycle de vie, rang, durée proposée  (US-6, 7, 9)
                 │      └─► [P-2] Capacité/charge/débordement sur occurrences simulées  (US-8)
                 │             └─► [P-3] Agenda Google (lecture) + recalcul + planificateur  (US-8, 13)  ◄─ S3
                 │                    └─► [P-4] Placement hebdo + questions  (US-13)
                 │                           └─► [P-5] Blocs : plan, réconciliation, écriture, confidentialité  (US-10, 11, 12)
                 └─► [D-1] Faits Python + fichier d'invariants + vérification + `arbitre diff check`  (US-14, 15)  ◄─ S4
                        ├─► [D-2] GitHub Action (CI)  (AC-15.1)
                        └─► [D-3] Décisions structurelles + fichier de décisions + écart  (US-16, 17)
                               └─► [D-4] Décisions IA optionnelles + candidats  (US-16, 18)  ◄─ [S-7]
   [S-2] ─► [S-5] Enveloppe AEAD + relais + client de synchro natif  (US-2)
   [S-3] + [S-5] + S1 + S2 ─► [S-6] PWA Leptos + stockage navigateur + synchro web  (US-2, C-2.9)
   [S-3] ─► [S-7] Adaptateur IA (Anthropic + compatible OpenAI)  (US-4 ; requis seulement par D-4)
```

Ce que ce graphe autorise :
- Le planning sur CLI (P-1 à P-5) n'attend ni la synchro, ni la PWA, ni l'IA.
- L'adaptateur IA peut arriver juste avant D-4 : rien d'autre ne l'exige (RG-4.4).
- S-5 et S-6 (téléphone) sont parallélisables avec le planning dès S-3.
- P-2 se développe entièrement sur simulateur d'agenda, avant que S3 n'ait rendu son verdict.

### Externes

| Dépendance | Type | Risque | Isolée par |
|---|---|---|---|
| SQLite (rusqlite `bundled`) | Bibliothèque native | Faible | `arbitre-sqlite` |
| SQLite WASM + OPFS (ex. `sqlite-wasm-rs`, ou le support wasm de rusqlite s'il est mûr) | Bibliothèque wasm | **Élevé** : maturité, worker obligatoire pour OPFS synchrone, Safari iOS | port `Store` ; spike S1 ; repli IndexedDB |
| Leptos (CSR) + outil de build (trunk) | Framework UI | Moyen : API mouvante, service worker hors Leptos | `arbitre-web` ; spike S2 |
| AEAD XChaCha20-Poly1305, Argon2id (crates RustCrypto) | Bibliothèques pures Rust | Faible ; `getrandom` demande sa feature wasm | `core::envelope` |
| Google Calendar API v3 | API | **Élevé** : OAuth, vérification d'application, visibilité des titres, quotas | port `Agenda` ; spike S3 ; tests de contrat |
| CalDAV | Protocole | Moyen (hétérogénéité des serveurs) | port `Agenda` ; après Google |
| tree-sitter-python **ou** parseur de Ruff | Bibliothèque | **Moyen** : le parseur de Ruff n'est pas publié sur crates.io (dépendance git, sans semver) | `arbitre-diff::python` ; spike S4 |
| git (CLI en sous-processus, ou `gix`) | Outil / bibliothèque | Faible | port `Dépôt` |
| SDK MCP Rust (`rmcp`) | Bibliothèque | Moyen (jeune) | `arbitre` (cli) ; spike court S5 |
| API Anthropic, compatible OpenAI (OpenAI, Mistral, Ollama) | API | Moyen : indisponibilité, clé, délai | port `Ia` ; tests de contrat |
| launchd (macOS), timer systemd (Linux) | Système | Faible ; rattrapage différent entre les deux | sous-commande d'installation ; recalcul idempotent |
| GitHub Actions, `gh` | Hébergeur | Faible | Action ; `arbitre-diff` ne parle pas à GitHub |
| Trousseau du système (jetons OAuth, clés IA, secret de synchro) | Système | Faible | adaptateurs natifs ; repli fichier à droits restreints |

---

## Spikes à faire avant d'engager un choix

Chaque spike a un budget de temps fixe et rend un verdict écrit. Il ne laisse pas de code en production.

| # | Question | Critères de sortie (tous requis) | Repli si échec | Bloque |
|---|---|---|---|---|
| **S1** | SQLite en WASM avec OPFS dans la PWA | (1) Le même adaptateur, ou un adaptateur jumeau, compile en `wasm32-unknown-unknown`. (2) La persistance survit au rechargement et à la fermeture de l'onglet. (3) Une écriture confirmée survit à la fermeture brutale (RG-1.6). (4) Le quota dépassé remonte une erreur exploitable (RG-1.7). (5) Fonctionne en PWA installée sur Safari iOS et Chrome Android. (6) L'architecture worker est acceptable : UI ↔ worker de stockage. (7) Le poids du bundle est noté. | Journal d'écritures dans IndexedDB, projection en mémoire. Le port `Store` le permet sans toucher au cœur. | S-6 seulement |
| **S2** | PWA Leptos hors ligne, installable sans store | Manifest + service worker (cache de l'app), installation iOS et Android, ouverture hors ligne, origine HTTPS choisie (servie par le relais ou par un hébergement statique). Mesurer l'éviction du stockage par Safari pour une PWA non installée. | Le téléphone en consultation seule tant que S1/S2 ne sont pas levés (à décider) | S-6, C-2.9 |
| **S3** | Google Calendar depuis une CLI open source | (1) OAuth « application installée » (boucle locale + PKCE) **sans secret client dans le dépôt** (RG-G9). (2) Portée et vérification Google : plafond d'utilisateurs non vérifiés, avertissement. (3) `singleEvents=true` donne bien des occurrences seules. (4) Statut de réponse, journée entière, `outOfOffice`, `transparency` lisibles. (5) Le marqueur opaque (`extendedProperties.private`) est invisible des invités et des collègues. (6) Le titre « Focus — X » est visible d'un collègue selon le partage de l'agenda, et rien d'autre ne l'est (AC-11.1/11.2). | Client OAuth fourni par l'utilisateur (BYO) ; CalDAV avancé si Google bloque | P-3, P-5 |
| **S4** | Parseur Python : tree-sitter-python ou parseur de Ruff | Sur 2–3 dépôts OSS : imports absolus et relatifs résolus en modules, appels, annotations de type, symboles publics, emplacements exacts, déterminisme, temps sur un dépôt de taille moyenne, mode de dépendance (crates.io contre git épinglé). | tree-sitter-python (publié, versionné) | D-1 |
| **S5** | SDK MCP Rust | stdio, liste d'outils dynamique (activation des modules, INV-23), schémas d'entrée dérivés du catalogue, compatibilité avec au moins deux clients (Claude Code, un autre). Budget court. | Implémentation JSON-RPC stdio minimale à la main | S-4 |

Ce qui n'est **pas** un spike : HLC et fusion, qu'on construit en C-TDD par propriétés ; l'adaptateur IA (deux protocoles, bien documentés) ; le planificateur système, vérifié dans la story P-3 grâce à l'idempotence.

---

## Contraintes et limites

- **Frontière wasm** : `arbitre-core` et `arbitre-plan` n'utilisent ni système de fichiers, ni réseau, ni horloge système, ni thread. Le temps vient de `Clock`, et l'aléa (nonces) d'une source injectée ou de `getrandom` avec sa feature wasm.
- **Déterminisme** : les fonctions de `arbitre-plan` et `arbitre-diff` sont pures à entrées égales. Les sorties sont triées. Aucune dépendance à l'ordre d'itération d'un `HashMap` ni au fuseau de la machine de CI (RG-15.2, RG-13.7).
- **Isolation des modules** : à la compilation par le graphe Cargo, à l'exécution par une vue `Store` restreinte à l'espace de noms du module (INV-22). Un module désactivé n'enregistre aucune action : il est absent de l'aide, de la complétion et du catalogue MCP. Un appel explicite renvoie « module non activé » (CONFLIT-6).
- **Agenda et IA natifs seulement (v1)** : la PWA ne contacte ni l'agenda ni un fournisseur d'IA. Pas de jeton OAuth ni de clé dans le navigateur. RG-1.2 se vérifie sur un seul point de sortie par service.
- **Un seul agenda en écriture** et des événements de l'outil reconnus par un marqueur opaque dérivé de l'identifiant de l'élément. Deux ordinateurs qui recalculent produisent les mêmes marqueurs, et la réconciliation ne crée pas de doublon (RG-10.7).
- **Sécurité de la synchro** : la clé de chiffrement est dérivée d'une phrase secrète de l'utilisateur (Argon2id) et ne quitte jamais les appareils. Le jeton d'accès au relais est un secret distinct. Le relais voit les métadonnées (appareil, taille, moment) : accepté, à documenter.
- **Performance** : la pile tient en mémoire (quelques centaines d'éléments, RG-9.5). Le recalcul ne fait qu'une lecture d'agenda par agenda et par semaine. La propagation en moins de 60 s (RG-2.5) s'obtient par interrogation périodique du relais quand l'app est ouverte, sans connexion poussée en v1.
- **Plafond assumé** : le journal n'est jamais compacté, puisque les versions écartées doivent rester récupérables (RG-2.4). C'est acceptable pour un outil personnel. Une compaction avec archive viendra quand la taille du journal se mesurera.
- **Migrations** : le format d'écriture, le format d'export et l'enveloppe portent chacun un numéro de version dès v1. Le schéma SQLite reste générique (journal + projection) : un changement de modèle métier ne demande pas de migration SQL.
- **Codes de retour** : à fixer une fois, dans le socle. Proposition alignée sur AMB-16 : succès, refus/violation, usage (clap rend 2 par défaut), erreur d'outil, module non activé. Le detail est à fixer dans la story S-3.
- **Bounded contexts externes** : un test de contrat par adaptateur (Google Calendar, CalDAV, chaque protocole IA, MCP), rejoué contre des réponses enregistrées. Un test de conformité générique s'applique à tout `Module` : activation, invisibilité, espace de noms, parité du catalogue.
- **CI dès la première story** : `cargo test`, `cargo check --target wasm32-unknown-unknown` sur core et plan, contrôle des arêtes interdites, gitleaks.

---

## Anti-patterns détectés (dette existante impactante)

| Anti-pattern | Localisation | Impact | Recommandation |
|---|---|---|---|
| **Dépôt git imbriqué** (laissé par `cargo new`) | `crates/core/.git`, `crates/core/.gitignore` | Au premier `git add`, `crates/core` entre comme gitlink, sans son contenu. Le dépôt public serait cassé dès le premier commit. | **Bloquant, avant le premier commit** : supprimer `crates/core/.git`. Le `.gitignore` local est redondant. |
| **Stockage natif dans le cœur** | `crates/core/Cargo.toml` : `rusqlite` (`bundled`) | Empêche `arbitre-core` de compiler en wasm32, et donc toute la PWA. Le domaine est couplé à SQL. | **Bloquant pour S-6** : déplacer vers `arbitre-sqlite` dès la story S-2. |
| **Horloge système implicite dans le cœur** | `crates/core/Cargo.toml` : `chrono` feature `clock` | `now()` n'est pas injectable : il rend impossibles les simulateurs d'horloge exigés par les specs (PROP-5, 19, 21) et le déterminisme. En wasm, il réclame en plus `wasmbind`. | Retirer la feature `clock` du cœur ; temps via le port `Clock`. La CLI peut la garder. |
| Code de démonstration | `core/src/lib.rs` (`add`), `cli/src/main.rs` | Aucun | Remplacé par la première story. |
| Versions dupliquées | `chrono` dans deux `Cargo.toml` | Dérive de versions | `[workspace.dependencies]`. |

---

## Points à trancher (niveau architecture)

Ils sont nouveaux : aucun n'est couvert par les arbitrages du 2026-11-02. Chacun porte une recommandation, que le Planner peut retenir par défaut.

| # | Question | Pourquoi ça compte | Recommandation |
|---|---|---|---|
| **D-1** | Sur l'ordinateur, la PWA est-elle une réplique de plus (stockage navigateur propre) ou un client de la base native ? | Le navigateur n'accède pas au fichier SQLite. Si la PWA est une réplique, une modification CLI n'apparaît dans la PWA de l'ordinateur qu'en passant par un relais. | La PWA est **toujours une réplique**, sur l'ordinateur comme sur le téléphone : un seul modèle. Sur l'ordinateur, la CLI reste la surface principale, et `arbitre relay serve` peut tourner en local. Tauri, plus tard, pourra brancher l'UI sur la base native. |
| **D-2** | `arbitre diff` en CI, sans appareil initialisé : comment s'articule-t-il avec l'activation des modules (RG-3.7, RG-5.4) ? | Une CI n'a ni stockage ni réglages. | Aucun cas particulier : la GitHub Action exécute `arbitre module enable diff` dans un répertoire de configuration éphémère. `arbitre diff check` ne lit pas le stockage local. |
| **D-3** | Où vit la frontière d'agenda ? L'arbitrage dit « le socle ne voit jamais une règle de récurrence ». | Seul le planning consomme l'agenda. | Le port `Agenda` vit dans `arbitre-plan`, et les adaptateurs dans `arbitre-calendar` (natif). L'arbitrage est tenu : seules des occurrences franchissent la frontière. Le socle n'a aucune notion de réunion. |
| **D-4** | Client OAuth Google : fourni par le projet ou par l'utilisateur ? | Un secret client dans un dépôt public contredit RG-G9 et déclenche gitleaks. La vérification Google d'une application publique est lourde. | Dépend de S3. Par défaut en v1, l'utilisateur fournit son propre client OAuth (documenté). Un client du projet viendra plus tard, si la vérification Google est faite. |
| **D-5** | Fichier de décisions : un fichier unique ou un fichier par PR/décision sous `.arbitre/decisions/` ? | Un fichier unique produit des conflits de fusion entre PR concurrentes, et il s'accumule sur `main` après fusion. | Un fichier par décision (nom = identité de contenu), ou un par branche, à fixer au cycle de US-16. Ne pas retenir le fichier unique. |
| **D-6** | Qui sert la PWA (origine HTTPS) ? | Le stockage OPFS est propre à chaque origine. La PWA exige HTTPS, et donc un certificat chez l'utilisateur s'il l'auto-héberge. | Laisser S2 trancher entre deux options : le relais sert aussi les fichiers statiques de la PWA (une seule chose à héberger), ou un hébergement statique public (GitHub Pages) qui parle au relais de l'utilisateur. |

---

## Notes pour le Planner

- La **première story** est forcément S-1/S-2. Elle corrige d'abord les trois anti-patterns du cœur, puis pose la CI avec la vérification wasm32 et le contrôle des frontières.
- Les **spikes S3 et S4** peuvent tourner en parallèle de S-1 à S-3 : ils ne touchent pas au code de production. S1 et S2 n'ont besoin d'aboutir qu'avant S-6.
- Une crate n'existe pas tant qu'aucune story ne la remplit.
- Les `RENVOI-*` et `[À DÉFINIR]` des specs n'ont pas d'impact structurel. Aucun ne change une frontière de crate ni un port. Ils se tranchent au cycle de leur story.
- `MANQUE-1` (harnais d'évals) est un outil de développement de `arbitre-diff` : un binaire ou des tests dans cette crate, hors du produit livré.

## Arbitrages de Quentin sur l'architecture (2026-11-02)

Ils tranchent D-1 à D-6 et font foi.

- **D-1** : la PWA est toujours une réplique (stockage navigateur et synchronisation par le relais), sur l'ordinateur comme sur le téléphone. Un seul modèle. Sur l'ordinateur, la CLI reste la surface principale ; Tauri, plus tard, branchera l'interface sur la base native.
- **D-2** : en CI, l'Action active `diff` dans un répertoire de configuration éphémère, puis lance `arbitre diff check`, qui ne lit que le dépôt. Aucun cas particulier dans le code.
- **D-3** : le port `Agenda` vit dans `arbitre-plan` ; ses adaptateurs vivent dans `arbitre-calendar` (natif). Le socle ne connaît ni réunions ni agendas.
- **D-4** : en v1, chaque utilisateur fournit son propre client OAuth Google (guide documenté) ; aucun secret dans le dépôt. Un client du projet viendra plus tard, avec la vérification Google. **Critère ajouté au spike S3** : le client OAuth personnel est accepté par un agenda Google Workspace (règles d'accès des applications tierces fixées par l'admin).
- **D-5** : un fichier d'acceptations par branche, en TOML, sous `.arbitre/decisions/<branche>.toml`. Il s'ouvre sur un en-tête (titre de la PR, branche, date) et contient un bloc par décision aux champs explicites (quoi, où, origine, statut, par, le, note). Il doit rester lisible à la main par quelqu'un qui creuse l'historique. Le format exact des champs se fixe au cycle de US-16.
- **D-6** : `arbitre relay serve` sert aussi les fichiers de la PWA, à la même adresse que la synchronisation (pas de CORS, une seule chose à héberger). HTTPS par un proxy devant le relais (Caddy ou Let's Encrypt).

---

# Extension du 2026-12-05 — élément du socle, mémoire partagée, module agents, gestes un par un

## Traçabilité
- Sources qui font foi : `02_specs.md` (SPEC-US-19, 20, 35, 21 à 30, 32, 34 ; modèle de menace et de contrôle ; sections « Arbitrages de Quentin… » en fin de document), `01_story.md` (arbitrages de fin), `05b_da_specs_v4.md` (toutes les sections « Arbitrages de Quentin… » et « Réponses de Quentin… », et les réserves pour l'architecture des revues itération 3 et « mémoire partagée »), `CADRAGE.md`, `CONTRIBUTING.md` (contrat gelé de ST-04), code de `crates/` au commit 59e5178.
- Périmètre V1 : US-19, US-20, US-35 (hors RG-35.16), US-21 à US-28, RG-29.1, US-30, US-32, US-34, sur une seule machine, sans synchronisation. US-31 juste après la V1 ; US-33 hors V1. Les règles `[après synchro]` n'ont aucune structure dédiée ici : la machine exécutante est l'ordinateur local (RG-26.6).
- Diagrammes : `formal/archi-composants.puml`, `formal/archi-deploiement.puml`, `formal/archi-seq-geste.puml`, `formal/archi-seq-memoire.puml` ; section « Architecture » de `formal/spec-formelle.md`.

## Synthèse

7. **L'élément et ses arêtes descendent au socle** (CONFLIT-18). `arbitre/item/<id>` porte la forme commune (RG-19.1), `arbitre/edge/<id>` la relation `bloque` et les arêtes typées de la mémoire, `parent` est un champ (RG-19.7). Jouable, débloque, boucles et `inconnu` sont des fonctions pures d'`arbitre-core`. Chaque module garde son extension dans son propre espace, sous le même identifiant (`plan/item/<id>`, `agents/gesture/<id>`) : RG-5.3 tient sans exception.
8. **La mémoire partagée est du socle, pure, sans base de graphe.** Une crate `arbitre-memory` (no_std) porte TBox, contradictions, promotion et fraîcheur. Le stockage est celui du journal, et la recherche passe par un index FTS5 que l'adaptateur SQLite entretient dans la transaction de l'écriture. Tous les états de la mémoire (non typée, contredite, à revérifier, confirmée) sont calculés à la lecture.
9. **Aucun démon d'exécution, aucun RPC entre processus.** Les processus d'arbitre (CLI, un `arbitre mcp` par session, `arbitre serve`, une enveloppe `arbitre agents exec` par exécution) ne se parlent que par le fichier SQLite (WAL). Le bail d'exécution est un **verrou `flock` sur le fichier de sortie de la commande**, que tout son groupe de processus hérite : il tient tant qu'un processus du groupe vit (RG-25.4), sans heuristique de PID, et il se relit au redémarrage par un simple `try_lock`.
10. **`arbitre serve` est la machine exécutante pour les actions du pilote.** Ce serveur HTTP local, sur l'adresse de bouclage seulement, sert la PWA et la surface GUI du catalogue. Il garde la fenêtre de présence en mémoire, vérifie les assertions WebAuthn et fait tourner les lectures de sources et de sessions. Les actions du pilote portent un drapeau du catalogue, `pilot_only`, et ne sont dérivées ni en CLI ni en MCP (amendements A-1 et A-2).
11. **Ports seulement là où un simulateur est exigé** : `Repo` (git), `Forge` (GitHub), `TextIndex` (plein texte) au socle, `Launcher` au module agents. Chacun a un adaptateur réel et un simulateur. Les processus, l'inventaire Docker Compose et l'horloge d'écran se testent sans trait : vrais processus `sh`, pointeurs de fonctions, valeurs passées aux fonctions pures.
12. **La PWA locale est un client léger d'`arbitre serve` en V1** (conséquence d'ARB-DA 3 et de « pas de synchronisation en V1 » ; elle amende D-1, voir Q-A1). Le mode réplique arrive avec la synchronisation et le téléphone, avec les mêmes composants Leptos.

## Codebase de départ (relevé du 2026-12-05)

| Crate | Contenu utile ici | Constat |
|---|---|---|
| `arbitre-core` (no_std + alloc) | `hlc`, `write` (`RecordId`, `Change`, `Author`), `merge` (`Log`, `RecordState`), `store` (port `Store`, `LocalChange`), `catalog` (`ActionDescriptor`, `Catalog`, `Schema`), `module` (`Module`, `Context`, `ModuleStore` borné à un espace), `signal` (signaux datés par appareil), `ai` (port `Ai`, forme des ports : `LocalBoxFuture`), `value` (`Value`, JSON canonique), `sim_store`, `SimClock` (feature `sim`) | Sain. Les anti-patterns relevés le 2026-11-02 (dépôt imbriqué, rusqlite et chrono dans le cœur) sont corrigés. |
| `arbitre-sqlite` | Tables `device`, `writes`, `seen`, `watermarks` ; chaque lecture recharge les écritures de la donnée ou de la catégorie et reconstruit la projection (`rebuild`) ; attente sur verrou de 5 s, puis `storage_busy` | Cohérent entre processus, puisque rien n'est mis en cache. **Plafond** : `records(module, category)` relit toute la catégorie à chaque appel (voir « Dette »). rusqlite `bundled` compile déjà FTS5 (`libsqlite3-sys`, `-DSQLITE_ENABLE_FTS5`). |
| `arbitre` (cli) | CLI dérivée du catalogue (clap), `wiring/arbitre.rs` (actions du socle, accès entier au magasin), `modules.rs` (registre : une ligne par module), `signals.rs`, emplacement du magasin, `ARBITRE_TEST_NOW` | Le point d'ajout d'un module est à une ligne, comme prévu. MCP pas encore livré (ST-07 ; spike S5 : GO `rmcp` 3.8, feature `local`, `current_thread`). |
| `crates/cli/tests/support/` | `Surface` (CLI), `conformance.rs` (checks 1 à 7), `Observer` (réseau) | Contrat gelé. Le check 7 (« mêmes actions sur toutes les surfaces ») contredit RG-25.12 : amendement A-2. |
| Pas encore là | `arbitre-plan` (ST-05), `arbitre-diff` (ST-22, cycle en cours), `arbitre-web`, MCP | ST-05 change de périmètre : l'élément part au socle. |

**Patterns existants à réutiliser, sans les remplacer** : espace de noms par module et vue `ModuleStore` ; catalogue comme source unique des surfaces et test de conformité générique ; signaux comme liste d'alertes du pilote (« retiré par l'agent », « fait hors exécuteur », « session introuvable », « levée par … », refus à l'entrée, RG-21.9) ; ports en `LocalBoxFuture` sans borne `Send` ; feature `sim` pour les simulateurs ; identifiants déterministes par condensé de contenu ; JSON canonique (`encode`) pour toute valeur structurée d'un champ.

## Crates et modules

| Crate | Zone | Rôle | Cible | Dépend de | Naît / change |
|---|---|---|---|---|---|
| `arbitre-core` | socle | + `item` (forme commune, statuts stockés, `Status::Unknown` dérivé, origine, destinataire, parent), `graph` (jouable, débloque, débloque direct, composantes fortement connexes, refus local d'une boucle), `source` (rapprochement pur d'une lecture de source : RG-20.1, 20.2, 20.6, 20.7, 19.9, 19.10), `presence` (fenêtre de présence : machine pure sur `(now, locked, preuve)`), ports `Repo`, `Forge`, `TextIndex` ; `ModuleStore` étendu aux éléments | wasm32 + natif | — | amendements A-3 à A-6 |
| `arbitre-memory` | socle | TBox de départ (constante, gelée), entrées et versions, attestations, `non_typée`, `contradictions` (trois motifs), réconciliation des questions, candidats de promotion, `à_revérifier` par empreintes, `confirmée` | wasm32 + natif, no_std | core | **naît** avec la 1re story US-35 |
| `arbitre-sqlite` | socle | + table FTS5 (tokeniseur `trigram remove_diacritics 1`) sur l'intitulé des données `arbitre/item`, tenue à jour dans la transaction d'`apply_local`/`apply` ; implémente `TextIndex` | natif | core | étendu |
| `arbitre-sources` | socle | Adaptateurs natifs des ports du socle : `git` (`Repo` par la CLI git), `forge` (`Forge` GitHub par `gh`, qui hérite de l'authentification de l'utilisateur et respecte `HTTPS_PROXY`, donc l'`Observer`) | natif | core | **naît** avec la 1re story qui lit git ou la forge |
| `arbitre-plan` | module | Extension planning de l'élément ; score (RG-9.6), insertion et application (RG-9.7), geste courant collant, question épinglée, annonce (RG-34.x) | wasm32 + natif | core | naît (ST-05, périmètre réduit) |
| `arbitre-agents` | module | Gestes (formes, catégories, objets typés, empreinte, cycle Jouable/Autorisé/En exécution), réponses, chantiers et phases, sessions (état = fonction du rapport), rôles, ressources (sortes et règles), exécuteur (bail par verrou, groupe de processus), port `Launcher` et son adaptateur Claude Code, inventaire Docker Compose | natif | core | **naît** avec la 1re story agents |
| `arbitre` (cli) | interfaces | + `mcp/` (ST-07), `serve/` (HTTP bouclage, surface GUI, WebAuthn, boucles), sous-commande cachée `agents exec`, `wiring/plan.rs`, `wiring/agents.rs`, actions mémoire dans le câblage du socle ; injecte `arbitre-sources` dans le socle et dans les modules | natif | toutes | étendu |
| `arbitre-web` | interfaces | PWA Leptos (CSR) ; en V1, client léger de l'API d'`arbitre serve` (pile, geste courant, écrans du go, réglages, enrôlement WebAuthn) | wasm32 | core | **avancée** dans le plan (ARB-DA 3) |

**Pourquoi `arbitre-memory` n'est pas dans `arbitre-core`** : aucun module n'en dépend, c'est le plus gros domaine pur nouveau, et le garder hors du crate gelé borne la mutation et les amendements. Son coût se réduit à un `Cargo.toml`.
**Pourquoi un seul crate `arbitre-agents`** : tout y est natif (git, processus, Claude Code). La logique pure est rangée dans des fichiers sans E/S (`gesture`, `chantier`, `session`, `resource`) et les adaptateurs dans `adapters/`. `ponytail:` on scindera un `arbitre-agents-core` wasm le jour où le téléphone affichera les gestes en réplique.

### Graphe

```
                          arbitre-core (no_std, wasm32 + natif)
          ┌──────────┬───────────┬──────────┬──────────┬──────────┬───────────┐
   arbitre-memory  arbitre-sqlite  arbitre-sources  arbitre-plan  arbitre-diff  arbitre-agents  arbitre-web
   (no_std, wasm)  (natif, FTS5)   (natif: git, gh) (wasm+natif)  (natif)       (natif)         (wasm32)
          └──────────┴───────────┴────────┬─────────┴──────────┴──────────┘
                                   arbitre (cli : CLI, mcp/, serve/, agents exec)
```

Arêtes interdites, contrôlées sur `cargo metadata` en CI (contrôle existant, étendu) : tout module (`plan`, `diff`, `agents`) ↛ un autre module, ↛ `arbitre-sqlite`, ↛ `arbitre-sources`, ↛ `arbitre-memory` (un module reçoit ses adaptateurs par son constructeur, dans `modules.rs`, et ne voit que les ports de `core`). Contrôle wasm32 : `core`, `memory`, `plan`, `web`.

## Modèle de données (dispositions de données)

Toutes les valeurs structurées d'un champ sont en JSON canonique (`encode`). Les identifiants sont aléatoires (`getrandom`, comme l'appareil), sauf mention « déterministe ».

| Donnée | Champs | Écrite par | Règles |
|---|---|---|---|
| `arbitre/item/<id>` | `title`, `type` (`gesture`, `pending_decision`, `dated_commitment`, `knowledge`), `status` (`active`, `done`, `deleted`), `creator` (id de module, `user`, `arbitre` pour le socle, ou `source:<id>`), `origin_object`, `recipient` (`pilot`, `agent`), `parent`, `due` ; pour `knowledge` : `classes`, `project`, `environment` | socle (opérations validées d'A-3) | RG-19.1, 19.2, 19.7, 20.1, 35.1, 35.2. Identifiant déterministe : `H(source, objet)` pour un élément de source, `H(chantier, point)` pour un point de compte rendu (RG-21.5), `H(sorte, clé)` pour une question (RG-13.7 ; clé = paire et motif, nom candidat, « déjà fait ? »), `H(projet, dépôt, chemin)` ou `H(projet, session)` pour un individu à clé (RG-35.5). |
| `arbitre/edge/<H(name, from, to)>` | `name` (`blocks` en V1 au socle ; nom libre pour la mémoire, dont `a_classe`, `concerne`, `contredit`…), `from`, `to`, `retired`, `retired_by` | socle | Déterministe : deux sources qui affirment la même arête n'en font qu'une. RG-19.3 à 19.5, 19.9, 35.1, 35.15. `retired_by` distingue l'auteur non source (RG-19.9) sans toucher à `Author`. |
| `arbitre/source/<id>` | `kind` (`third_party`, `agent_written`), `last_ok`, `last_attempt`, `max_age` (`A_source`), `removed` | socle (boucle de lecture) | RG-19.10, 20.4, 23.5, AMB-25. |
| `arbitre/attestation/<id>` | `target` (élément ou arête), `author`, `verified`, `tool`, `revision`, `fingerprints` (chemin ↦ empreinte ou `absent`), `at` | socle (mémoire) | RG-35.3, 35.14. Jamais modifiée. |
| `arbitre/tbox-entry/<name>` | `kind` (classe, relation), `domain`, `codomain`, `constraints`, `state` (`active`, `retired`, `refused`), `since_version` | socle, action du pilote | RG-35.8, 35.10. La TBox de départ est une **constante** d'`arbitre-memory` (version 1, gelée) : rien à migrer ni à semer. |
| `arbitre/tbox-version/<n>` | `at`, `diff` | socle | RG-35.8 (`n` croît strictement). |
| `arbitre/compatible/<H(paire, motif)>` | — | socle, action du pilote | « Les deux tiennent » (RG-35.12). |
| `arbitre/project/<id>` | `name`, `environment` (`employer`, `personal`), `repos` | socle, action du pilote | RG-35.2, CONFLIT-30 ; « un dépôt dans au plus un projet » vérifié à l'écriture. |
| `arbitre/authenticator/<id>`, `arbitre/settings` | clé publique SPKI, algorithme, libellé ; `W` | socle, action du pilote | RG-25.11, 25.12. |
| `plan/item/<item id>` | `rank` (clé fractionnaire), `priority`, `duration`, `duration_origin`, `planned_day`, `urgent`, `public_subject` | planning | RG-9.x ; l'absence de `rank` signifie « jamais inséré ». |
| `plan/settings`, `plan/view/<device hex>` | poids `w_i` ; dernier geste courant montré | planning | RG-9.6 ; RG-34.4 (détecter un changement à annoncer). |
| `agents/gesture/<item id>` | `form`, `command`, `exec_scope`, `target`, `objects`, `steps`, `address`, `question`, `options`, `category`, `session`, `chantier`, `repo`, `copy`, `revision`, `rel_dir`, `fingerprint`, `authorized` (empreinte signée, à, preuve critique), `executing`, `last_outcome`, `pending_source_read` | agents | RG-21 à 25. `Jouable` est dérivé (core) ; `Autorisé` et `En exécution` sont stockés pour la trace, et le verrou fait foi pour l'exclusion. |
| `agents/execution/<item id>-<n>` | `pgid`, `started`, `ended`, `outcome` (`success`, `failure`, `unknown`), `copy_changed`, `log` | enveloppe d'exécution | RG-25.4, 27.1. |
| `agents/session/<id>` | `tool`, `chantier`, `role`, `model_assigned`, `model_effective`, `copy`, `sandbox`, `token_hash`, `parent`, `resumed_from`, `last_report` (état, à) | agents (lanceur, boucle de lecture) | RG-21.10, 26.x, 27.2, 29.1, 30.2. |
| `agents/chantier/<id>` | `repo`, `phases` (liste ordonnée de `{name, roles, needs_pilot, state}`), `main_review`, `status` | agents | RG-32.x ; jamais lu dans la branche (RG-32.1). |
| `agents/role/<name>`, `agents/settings` | modèle, réflexion ; cibles critiques, opérations engageantes, `D_exec`, `N_sessions`, cycle par défaut (par dépôt), bac à sable par défaut | agents, action du pilote | RG-30.1, 25.12. |
| `agents/resource/<id>` | `sort`, `locator`, `chantier`, `size`, `released` | agents (inventaire) | RG-28.x. |
| alertes | `arbitre/signal/<device hex>-<ms>-<source>` (disposition gelée existante) | tous | Réutilisées telles quelles. |

## Ports et interfaces (pseudo-notation)

```
ModuleStore (amendement A-3), en plus de l'espace du module :
    item(id) / items(filtre: type?, statut?, destinataire?) -> [Item]
    edges(de?, vers?, nom?) -> [Edge]
    apply(changes de l'espace, item_ops) -> une seule transaction (Store::apply_local, inchangé)
ItemOp: Create{type, title, recipient, origin_object?, parent?, due?}   // creator := id du module, forcé
      | SetStatus | SetRecipient | SetParent | AddEdge{blocks} | RetireEdge | RestoreEdge
    validées par core : RG-19.1, 19.5 (boucle locale refusée), 19.7 (profondeur 1),
    35.1 (pas de blocks vers une connaissance), règle de clôture de CONFLIT-32

Fonctions pures de core :
    status(item, source?, now) -> Status            // inconnu dérivé, RG-19.10
    playable(items, edges) ; unblocks(e) ; unblocks_direct(e) ; cycles(edges)
    reconcile_source(lecture, éléments de la source, arêtes retirées) -> [ItemOp] + signaux
    PresenceWindow::{open(preuve_ok, now), is_open(now, locked), close()}

Port Repo (socle ; git CLI + simulateur) :
    head(copie) ; tracked_clean(copie) ; is_ancestor(a, b) ; on_protected_branch(dépôt, rév)
    fingerprints(dépôt, Lieu = Copie(chemin) | Défaut, [chemins]) -> {chemin ↦ empreinte | absent}
    worktree_add(dépôt, chemin, branche) ; worktree_remove ; worktree_list ; default_branch
Port Forge (socle ; GitHub par gh + simulateur) :
    read(sorte, localisateur) -> {état: ouvert|clos|fusionné, version, tête?}   // revue, exécution de CI
Port TextIndex (socle ; FTS5 + simulateur naïf) :
    search(module, catégorie, requête, limite) -> [(id, score)]                 // BM25, limite par défaut

arbitre-memory :
    validate_affirm(portée, cibles) ; non_typed(k, T) ; contradictions(voisinage, T, compatibles)
    reconcile_questions(contradictions, questions ouvertes) -> créer | « levée par <auteur> »
    promotion_candidates(noms écrits, auteurs distincts par portée, T, refusés)
    stale(k, empreintes du lecteur) ; confirmed(k)

Port Launcher (module agents ; Claude Code + simulateur) :
    capabilities() ⊆ {launch, read_state, send_reply, restrict, stop, resume}
    launch(LaunchSpec{copie, modèle, réflexion, bac_à_sable, identité, config MCP}) -> id
    reports() -> [(id, état, modèle effectif?, à)] ; send_reply(id, texte) ; stop(id) ; resume_link(id)
```

Le port `Agenda` (D-3) et le port `Ai` sont inchangés. Le port `Dépôt` de decision diff (ST-22) pourra réutiliser `Repo` au lieu d'en écrire un second ; c'est à décider au cycle de ST-22 : le module dépend du socle, l'arête est permise.

## Processus et déploiement

| Processus | Durée de vie | Rôle | Parle à |
|---|---|---|---|
| `arbitre …` (CLI) | une commande | toutes les actions hors `pilot_only` ; dépôt de gestes, mémoire, lancement de sessions, demande d'exécution | SQLite ; lance `agents exec` détaché |
| `arbitre mcp` | une par session d'agent (stdio) | même catalogue que la CLI (RG-4.1) ; identité de la session par `ARBITRE_SESSION` | SQLite ; lance `agents exec` détaché |
| `arbitre serve` | permanent (agent launchd, voir Q-A2) | API GUI et fichiers de la PWA sur `127.0.0.1` ; fenêtre de présence en mémoire ; vérification des actions du pilote (RG-25.13) ; boucles : lecture des sources (`A_source`, budget d'appels), état des sessions (`A_session`, alerte « attente de permission » < 60 s), reprise des baux au démarrage, verrouillage de l'écran | SQLite, navigateur (bouclage), `gh`, `claude`, `kill` |
| `arbitre agents exec <g>` | une par exécution | prend le bail (verrou), vérifie la copie, lance la commande dans la copie de la session, écrit l'issue | SQLite, verrou, git |
| Navigateur (PWA) | — | seule surface des actions du pilote ; WebAuthn | `arbitre serve` seulement |

Communication : **aucun RPC entre processus d'arbitre**. Ils partagent le fichier SQLite (WAL ; transactions courtes ; attente de verrou existante), et les fichiers de sortie des exécutions (qui portent les baux) sous le répertoire de données. Seuls flux réseau : navigateur ↔ `serve` sur l'adresse de bouclage (RG-25.15 : `Host`, `Origin`, pas d'écriture par `GET`, `frame-ancestors 'none'`), `gh` vers GitHub, et ce que font les commandes autorisées.

### Exécuteur et bail (RG-25.2, 25.4, 27.1)
- La demande (`agents.gesture.run`, CLI ou MCP) lance `arbitre agents exec <g>` **détaché**, dans un nouveau groupe de processus (`CommandExt::process_group(0)`, entrée `/dev/null`). L'enveloppe rend « pris » ou « déjà en cours » sur sa sortie avant de se détacher du demandeur.
- **Bail = `File::try_lock` exclusif** (bibliothèque standard, `flock`) **sur le fichier de sortie du geste**, `<données>/exec/<g>.log`, ouvert en ajout et passé comme sortie standard et d'erreur de la commande. Un verrou `flock` appartient à la description de fichier ouverte, partagée par toutes ses copies : la commande et ses enfants le tiennent donc tant que l'un d'eux vit, sans `fcntl` ni nouvelle dépendance. Deux demandes simultanées → une seule obtient le verrou (« au plus une prise »). La transition `Autorisé → En exécution` s'écrit une fois le verrou pris ; elle vérifie `jouable` et la copie (RG-25.2) et relâche le verrou en cas de refus.
- `D_exec` : l'enveloppe arrête le groupe (`kill -TERM -<pgid>`, puis `-KILL`) et écrit `unknown`. `interrompre` (action du pilote) : `serve` envoie le même signal, attend la libération du verrou, puis écrit `unknown` si l'enveloppe n'a rien écrit.
- Reprise : au démarrage de `serve`, et avant toute prise, chaque `En exécution` est relu. Verrou occupé → groupe vivant, bail gardé. Verrou libre sans issue → `unknown`, puis la règle d'issue de RG-25.4.
- `ponytail:` une commande qui ferme ou redirige sa sortie héritée (démon qui se double-forke) libère le bail avant de finir. Plafond assumé, documenté avec le risque résiduel ; si un cas réel le montre, la parade est un `cgroup`/`launchd` job par exécution.

### Fenêtre de présence et WebAuthn (RG-25.11, 25.13, 25.15)
- Enrôlement au premier lancement de l'interface : `navigator.credentials.create` avec `rp.id = localhost`. Le navigateur rend la clé publique en SPKI DER (`getPublicKey()`), donc **pas de CBOR**.
- Preuve : `navigator.credentials.get` sur un défi aléatoire émis par `serve`. `serve` vérifie la signature ECDSA P-256 sur `authenticatorData ‖ SHA-256(clientDataJSON)`, puis le défi, l'origine `http://localhost:<port>`, le drapeau UV et le compteur. Pour un go critique, le défi est `H(g, empreinte, nonce)`.
- La fenêtre est un état en mémoire de `serve` (`PresenceWindow`, pur dans core) : elle se perd au redémarrage, comme l'exige RG-27.1. Le verrouillage de l'écran est relevé par `serve` et passé en valeur à la fonction pure (adaptateur macOS fixé par le spike S6).

### Lancement d'une session (RG-26.5, 26.7, 29.1, 30.2, 32.2 a)
- `agents.session.launch(chantier, rôle, outil, bac_à_sable?)` : vérifie `N_sessions` et `rôle ∈ rôles(phase courante)`, puis crée la copie `<données>/worktrees/<chantier>/<session>` par `Repo::worktree_add`, sur la branche `oa/<chantier>/<session>`. Le **nom du répertoire est le nom de projet Docker Compose par défaut**, ce qui donne le marqueur de RG-28.0 sans heuristique. La commande crée ensuite une identité (jeton aléatoire, condensé stocké) et appelle `Launcher::launch` avec le modèle du rôle et une config MCP qui lance `arbitre mcp` avec `ARBITRE_SESSION`. La mémoire du projet du dépôt vient par défaut (RG-26.7) ; un dépôt sans projet donne une session sans mémoire, signalée.
- Une capacité absente du lanceur rend la règle « surveillée » : la session porte la liste des règles surveillées, affichée avec elle.

### Mémoire (US-35)
- Recherche : FTS5 `trigram remove_diacritics 1` sur les intitulés (= énoncés, RG-35.1), restreinte à la portée par filtre, triée par BM25, **limite par défaut 20** avec suite paginée. Pour qu'une requête trouve aussi les variantes d'un mot (« authentification » et « authentifier »), chaque terme de plus de 6 caractères est aussi cherché tronqué à 6 ; c'est vérifié sur le cas 1 de la matrice au cycle de la story. `ponytail:` aucune racinisation ; les plongements viennent après la V1 (RG-35.16).
- `concerne = p` trouve aussi ce qui concerne un chemin sous `p` (préfixe de chemin, réserve DA tranchée).
- `affirmer` rend en plus les 3 connaissances les plus proches par plein texte dans la portée, à titre d'information, sans rien fusionner (réserve DA : le moins cher contre les doublons, RG-35.16 inchangée).
- Empreintes : identifiant de blob git d'un fichier ; identifiant d'arbre git d'un dossier. Dans une copie de travail, non commité compris : `git hash-object` pour un fichier, et pour un dossier `git add -A` dans un index temporaire (`GIT_INDEX_FILE`) suivi de `git write-tree --prefix`. Sur la branche par défaut : `git ls-tree`. Le même contenu donne la même empreinte quel que soit le lieu, et ni le squash ni une branche supprimée n'y changent rien (RG-35.13).
- Contradictions **incrémentales** : seul le voisinage des sujets touchés par l'écriture est relu, et la réconciliation des questions (création, « levée par … ») se fait dans **la même transaction** que l'écriture (réserve DA). Les candidats de promotion se calculent à l'écriture, pour les noms qu'elle emploie. Les exemples d'une question de promotion se calculent à l'affichage, dans l'environnement courant (Q-M1).
- Toute fonction qui compte ou parcourt des éléments « de travail » passe par un seul prédicat de core, `Item::is_work()` (faux pour `knowledge`), ce qui tient la règle d'exclusion de RG-35.1 et K-13 en un point.

### Planning : un geste à la fois (RG-9.6, 9.7, 34.x)
- **Insertion = première fois que le planning voit l'élément** : au début de chaque action du planning, dans sa transaction, les éléments de travail sans `plan/item.rank` sont insérés par ordre de création, avec le score de cet instant (RG-9.7 : juste au-dessus du premier score strictement inférieur, au plus juste après le geste courant, sauf urgence annoncée). Le module agents n'appelle jamais le planning. `ponytail:` une lecture du planning peut donc écrire des rangs (auteur `System`) ; le DA vérifiera que cela ne viole aucune règle « lecture sans effet ».
- Geste courant = premier jouable de la pile du pilote dans l'ordre des rangs ; question épinglée = **dérivée**, sans état stocké (la règle de choix reste à RENVOI-6) ; annonce d'un changement de geste courant par comparaison avec `plan/view/<device>`.
- `f_tient` = 0, affiché « capacité inconnue », tant qu'aucun agenda n'est branché (N-16) : le score vit sans agenda.

## Flux principaux (ajouts)

| Flux | Chemin | Points d'attention |
|---|---|---|
| Dépôt d'un geste | session → MCP/CLI → `agents` (formes, catégorie, empreinte, `Repo::head` et `tracked_clean`) → une transaction (élément + extension + arêtes) | Refus à l'entrée en signal (RG-21.9) ; identité vérifiée ou « déposant non vérifié » qui nomme sa copie (RG-21.10). |
| Rapprochement | `serve` (boucle) → `Forge::read` dans le budget → `core::reconcile_source` → écritures `System` | Une lecture reçue pendant `En exécution` est mise de côté dans `pending_source_read`, puis appliquée à l'issue (RG-25.4). Alerte « fait hors exécuteur » s'il n'y a jamais eu de prise (RG-23.1). |
| Go | PWA → `serve` (fenêtre, `Forge::read`, `Repo`, `jouable`, 30 s, empreinte) → `Autorisé` | Action `pilot_only`, auteur `UiUser` ; un go en double est sans effet. |
| Exécution | CLI/MCP → `agents exec` (verrou, copie, commande, issue) | Voir « Exécuteur et bail ». |
| Ménage de fin de chantier | `agents.chantier.end` → inventaire par sorte → `récupérable` (pur) → rendu (`worktree_remove`, `docker compose -p <nom> down` sans `-v` ni `--rmi`, session) ou une question groupée | Une copie référencée par un geste `Autorisé` ou `En exécution` n'est pas récupérable (N3-5). |
| Mémoire | voir séquence 2 | Une transaction par affirmation, index FTS compris. |

## Amendements du socle (liste exhaustive)

Chacun est un amendement au sens de `CONTRIBUTING.md` (« Frozen contract », « Dependencies ») et de `04_plan.md` (F-27) : mini-cycle `ST-Ax`, arbitrage fort.

| # | Amendement | Touche | Règles servies |
|---|---|---|---|
| **A-1** | `ActionDescriptor` gagne `pilot_only: bool`. `Catalog` le valide (`pilot_only ⇒ mutating`). La CLI et le MCP ne dérivent pas ces actions, et la CLI refuse leur appel explicite avec un nouvel identifiant d'erreur `pilot_only` (catégorie `Refusal`). La surface GUI les expose ; elle seule produit l'auteur `UiUser`, et le module refuse une action `pilot_only` dont l'auteur n'est pas `UiUser` (défense en profondeur). | type gelé `ActionDescriptor` ; table des identifiants d'erreur (ajout) | RG-25.12, CONFLIT-26 |
| **A-2** | **Parité (CONFLIT-27)** : le check 7 de `conformance.rs` devient `GUI \ pilot_only ⊆ CLI ⊆ MCP`, à résultat identique sur l'intersection. Nouvelle surface `tests/support/surfaces/gui.rs`, dont `actions()` lit ce que la PWA reçoit (`GET /api/actions`). Check ajouté : aucune action `pilot_only` visible en CLI ni en MCP. Mise à jour de RG-3.1, RG-4.1 et de « Adding a surface ». | test de conformité gelé, contrat `Surface` | RG-3.1, 4.1, 25.12, INV-10 |
| **A-3** | **Élément au socle (CONFLIT-18)** : nouveaux types de contrat `Item`, `ItemType`, `StoredStatus`, `Status` (avec `Unknown` dérivé), `Recipient`, `Origin`, `Edge`, `ItemOp`. `ModuleStore` gagne la lecture des éléments et des arêtes, et un `apply` qui mêle les opérations d'élément aux écritures de l'espace du module, **en une seule transaction**. Nouvelles dispositions gelées `arbitre/item`, `arbitre/edge`, `arbitre/source`. | types gelés `ModuleStore` (+ nouveaux) ; dispositions | RG-19.x, 20.x, 5.3, 1.6 |
| **A-4** | `Context` gagne `caller: Option<SessionToken>`, rempli par les surfaces CLI et MCP depuis `ARBITRE_SESSION` (absent en GUI). L'`Env` de conformance le fixe. `Author` est inchangé. | type gelé `Context` | RG-21.10, 26.7, 35.3 |
| **A-5** | **Mémoire au socle** : actions du socle `arbitre.memory.*` (commande `arbitre memory …`), dont les actions `pilot_only` (réponses, entrées de TBox, projets) ; actions du socle sur les éléments (`arbitre item …` : lister, montrer, retirer et rétablir une arête, « où en étions-nous », RG-27.3). Nouvelles dispositions gelées `arbitre/attestation`, `arbitre/tbox-entry`, `arbitre/tbox-version`, `arbitre/compatible`, `arbitre/project`, `arbitre/authenticator`, `arbitre/settings`. Mots de commande réservés étendus : `memory`, `item`, `serve`, `mcp` rejoignent `arbitre`, `module`, `test` (« Adding a module »). | dispositions ; liste des ids réservés | RG-35.x, 27.3, CONFLIT-30 |
| **A-6** | Nouveaux ports de core : `Repo`, `Forge`, `TextIndex`, avec simulateurs sous `sim` ; `arbitre-sqlite` implémente `TextIndex` (table FTS5, dans la transaction d'écriture). `Store` est **inchangé** : le bail n'en a pas besoin, puisqu'il passe par un verrou de fichier. | contrat de core (ajouts) ; schéma SQLite (table dérivée, reconstructible) | RG-35.6, 35.13, 23.1, 25.10 |
| **A-7** | Nouvelles dépendances : `tiny_http` (serveur HTTP synchrone, une boucle, pas de runtime asynchrone, compatible avec le magasin non `Send`) ; `p256` (features `ecdsa`, `pkcs8`) et `sha2` (RustCrypto, purs Rust) pour WebAuthn ; `leptos` (CSR) et `trunk` (outil) avancés pour `arbitre-web` ; `rmcp`/`tokio` de ST-07. Le reste passe par la bibliothèque standard ou par des outils en sous-processus (`git`, `gh`, `claude`, `docker`, `kill`). | `docs/decisions/ST-01-dependencies.md`, `Cargo.toml` racine | RG-25.11, 25.15, AC-3.1 |
| **A-8** | Extension de la CI de frontières : arêtes interdites listées sous « Graphe » ; contrôle wasm32 étendu à `arbitre-memory` et `arbitre-web`. | `scripts/ci.sh` | RG-G2, INV-22 |

Inchangés : `Store`, `StoreError`, `Clock`, `Author`, `Value`, `Output`, `Category`, `Problem`, `Ai`, disposition des signaux (réutilisée telle quelle pour les alertes).

## Conflits, ambiguïtés et manques tranchés par l'architecture

- **CONFLIT-18** : élément, arêtes et `inconnu` vont dans `arbitre-core` (A-3). Le planning et les agents gardent leurs extensions dans leur espace, sous le même identifiant. ST-05 ne crée plus l'élément : elle crée son extension.
- **CONFLIT-22** : champ `recipient` de l'élément. Pile du pilote = `is_work ∧ actif ∧ recipient = pilot`.
- **CONFLIT-23, CONFLIT-24** : une seule machine en V1, donc `serve` accepte et `agents exec` exécute, tous deux sur l'ordinateur local. Les réponses concurrentes de plusieurs appareils n'ont aucune structure avant la synchronisation.
- **CONFLIT-27** : A-1 et A-2.
- **CONFLIT-28, CONFLIT-29** : `Item::is_work()` est le prédicat unique. Les entrées `bloque` et `partie_de` de la TBox de départ sont des constantes décrites et gelées, **sans aucun code de détection** (réserve DA « sur-spécification »).
- **CONFLIT-30** : `arbitre/project` est écrit par une action `pilot_only` du socle.
- **CONFLIT-31** : « levée par <auteur> » est produit par `reconcile_questions`, dans la transaction de l'écriture qui fait disparaître la contradiction, avec un signal.
- **CONFLIT-32 (nouveau)** : RG-25.12 réserve « déclarer fait » au pilote, alors que US-6 fait marquer un élément fait par la CLI. *Résolution :* le statut stocké d'un élément ne change que par (a) son module créateur, (b) n'importe quel module si le créateur est `user`, (c) sa source, ou (d) l'exécuteur. La règle est tenue dans `ItemOp::SetStatus` (A-3). Chaque module marque `pilot_only` ses actions de RG-25.12 : agents pour les gestes, socle pour la mémoire et les projets. `plan done` reste en CLI pour les éléments de l'utilisateur et ne peut pas clore un geste des agents.
- **AMB-23** : la boucle se détecte à l'écriture locale (`to` atteint-il `from` ?) et entraîne un refus. Une boucle reçue est signalée par `cycles()`.
- **AMB-24** : le graphe ignore l'activation des modules, et seules les surfaces filtrent l'affichage.
- **AMB-25** : `arbitre/source.removed`. Les éléments sont conservés et dérivés `inconnu`.
- **AMB-31** : le lien vient de `Launcher::resume_link`, sinon du rattachement par le pilote.
- **AMB-35** : refus tenu dans `agents.session.launch` (rôle hors de la phase courante) et à l'acceptation d'un go de portée fusion dans `serve`.
- **AMB-38** : contrôle pur dans `agents` (une commande qui contient l'identifiant d'une cible critique déclarée y est rattachée), avec un réglage par cible ; la valeur reste à fixer au cycle d'US-25.
- **AMB-40, K-9** : `Repo::fingerprints` lit dans le dépôt du chemin, depuis la copie du lecteur s'il s'agit d'une session lancée sur ce dépôt, sinon sur `Défaut`.
- **K-12** (`créateur = socle` laissé au plan) : le créateur `arbitre`, id du socle, est ajouté aux créateurs admis par RG-19.1.
- **MANQUE-11** : `arbitre/project`.
- **Réserves DA mémoire** : tokeniseur, BM25 et limite, préfixe de `concerne`, voisins à l'affirmation, contradictions incrémentales et transaction unique : voir « Mémoire ».
- **Réserves DA itération 3 (N3-3, N3-4, N3-5)** : contrôles de la copie au dépôt (agents), au go (`serve`), à la prise et après l'issue (`agents exec`). Lecture de source différée pendant l'exécution (`pending_source_read`). Copie non récupérable tant qu'un geste est `Autorisé` ou `En exécution` (entrée de la règle pure de la sorte « copie »).
- **D-1 (2026-11-02)** : amendé en V1, la PWA locale est un client léger (voir Q-A1).
- Laissés au cycle de leur story, sans impact structurel : RENVOI-6 (quelle question épingler ; l'état reste dérivé quel que soit le choix), RENVOI-10 (deux sources, même objet : l'identité `(source, objet)` les garde distincts), RENVOI-11 (seuils : constantes ou réglages d'`agents/settings`), réserve 6 de l'itération 3.

## Classification DDD (ajouts)

| Composant | Zone | Rigueur C-TDD |
|---|---|---|
| Élément, arêtes, jouable, débloque, boucles, `inconnu`, règle de clôture | Core | Full — mutation ≥ 85 %, propriétés (diamant, boucles, ordre d'arrivée) |
| Rapprochement de source (RG-20.x, 19.9) | Core | Full, source simulée |
| Contradictions, non typée, promotion, fraîcheur | Core | Full ; `contradictions` testée par permutation de l'ordre d'arrivée |
| Empreinte, cycle du geste, bail, issue, vérification du go, fenêtre de présence | Core (sécurité, dans le modèle de menace) | Full ; vrais processus pour le bail (réussite, échec, blocage, arrêt brutal de l'enveloppe) |
| Score, insertion, geste courant, question épinglée | Core | Full |
| Phases et cycle C-TDD, récupérabilité par sorte | Supporting | C-TDD standard |
| Vérification WebAuthn | Supporting (sécurité) | Full malgré la zone : vecteurs de test, rejet d'altérations |
| Adaptateurs git, GitHub, Claude Code, Docker Compose ; serveur HTTP ; PWA | Generic | Classic AI-Assisted + tests de contrat ; trafic `gh` vu par `Observer` |
| Index FTS5 | Generic | tests de l'adaptateur (mise à jour transactionnelle, cas 1 de la matrice) |

## Dépendances externes (ajouts)

| Dépendance | Type | Risque | Isolée par |
|---|---|---|---|
| Claude Code (`claude` CLI : lancement, état, réponse, bac à sable, reprise) | outil | **Élevé** : capacités et formats non contractuels | port `Launcher` ; spike S7 ; règles surveillées sinon |
| `gh` / API GitHub | outil + API | Moyen : quota, authentification de l'utilisateur | port `Forge` ; budget d'appels ; `inconnu` si injoignable |
| git CLI | outil | Faible | port `Repo` |
| `docker compose` CLI | outil | Faible ; absent → la sorte est vide | pointeurs de fonctions de la sorte |
| WebAuthn sur `localhost` (Touch ID, Safari et Chrome) | navigateur, matériel | **Moyen** : support de `getPublicKey()`, UV sur `localhost` | spike S6 |
| État de verrouillage de l'écran (macOS) | système | Moyen | spike S6 ; valeur passée à la fonction pure |
| launchd (agent utilisateur pour `serve`) | système | Faible | sous-commande d'installation existante du planificateur |

## Spikes

| # | Question | Critères de sortie | Repli | Bloque |
|---|---|---|---|---|
| **S6** | WebAuthn plateforme sur `http://localhost` et verrouillage de l'écran | (1) Enrôlement et assertion avec Touch ID dans Safari et Chrome, `rp.id = localhost`, UV vrai. (2) `getPublicKey()` rend un SPKI P-256 vérifiable par `p256`. (3) Lecture de l'état « écran verrouillé » depuis un processus utilisateur, sans droits spéciaux, latence ≤ 2 s. | Clé de sécurité externe ; verrouillage → fenêtre réduite à `W` seul, affiché | US-25 |
| **S7** | Lanceur Claude Code | Pour chaque capacité (`launch` avec modèle, cwd, config MCP et variable d'environnement ; `read_state` ; `send_reply` ; `restrict` ; `stop` ; `resume` avec lien vers l'ancienne session) : supportée, comment, format. Budget court. | Capacité absente → règle surveillée (RG-26.5) | US-26, US-30, US-32 |

## Contraintes et limites (ajouts)

- **Une seule machine** : aucune structure pour plusieurs appareils avant la synchronisation. Le jour où elle arrive, il faudra une machine exécutante par chantier (RG-26.6) et des réponses en événements (RG-25.9).
- **Concurrence** : jusqu'à N `arbitre mcp` plus `serve` plus k enveloppes écrivent dans le même fichier. Les transactions restent courtes (aucune E/S externe, git ou forge, n'a lieu dans une transaction) et l'attente de verrou existante suffit. `storage_busy` est déjà un identifiant d'erreur.
- **Pas de sortie réseau du module agents hors `gh` et des commandes autorisées** ; la PWA ne contacte que `serve`.
- **Risque résiduel** (modèle de menace) : une session du même compte peut écrire SQLite, les verrous ou les réglages, et piloter la PWA pendant une fenêtre. Aucune structure ne prétend l'empêcher ; la trace (auteur, signaux) le rend visible.
- **Données dérivées reconstructibles** : la table FTS5 se reconstruit depuis la projection ; aucune migration de données n'est nécessaire pour l'élément au socle, puisqu'aucun élément n'est encore stocké (ST-05 non livrée).

## Dette existante impactante

| Anti-pattern | Localisation | Impact | Recommandation |
|---|---|---|---|
| Relecture de toute la catégorie à chaque `records()` | `arbitre-sqlite` (`rebuild` par lecture) | Pile, graphe et mémoire relisent toutes les écritures de `arbitre/item` à chaque affichage. C'est acceptable pour quelques centaines d'éléments, mais lent après des dizaines d'audits (milliers de connaissances). | Contourner en V1 : lectures par voisinage pour la mémoire. Mesurer, puis ajouter une table de projection dérivée (amendement de l'adaptateur seul) quand le temps d'affichage dépasse un seuil fixé au cycle. |
| Check 7 de conformité « mêmes actions partout » | `crates/cli/tests/conformance.rs` | Incompatible avec RG-25.12 | A-2, bloquant pour la 1re story agents. |
| `ActionDescriptor` sans notion d'action réservée | `core::catalog` | Impossible de cacher le go aux agents | A-1, bloquant. |

## Notes pour le Planner

- **Amendements d'abord**, regroupés dans un seul `ST-Ax` (A-1 à A-6, A-8), avant la première story agents ou mémoire. A-7 accompagne la story qui introduit chaque dépendance.
- ST-05 (planning) se réduit à l'extension de l'élément. L'élément du socle (A-3) devient son prérequis, et celui de toute story agents.
- **ST-07 (MCP) est un prérequis** de la mémoire (RG-26.7) et du dépôt par les agents (QD-2, RG-21.2).
- **`arbitre serve` et `arbitre-web` avancent** (ARB-DA 3, réserve 5 de l'itération 3). Le spike S2 se réduit au service local, puisque le hors ligne et le téléphone viennent plus tard ; S6 le remplace en priorité.
- Ordre interne au module agents (CADRAGE) : dépôt et pile (US-21 à 24, 34) → go, exécuteur et PWA (US-25) → sessions et lanceur (US-26, 27, 30, RG-29.1) → ménage (US-28) → cycle (US-32). US-35 peut avancer en parallèle dès A-3, A-5, A-6 et ST-07.
- Les valeurs `[À DÉFINIR]` se fixent au cycle de chaque story ; aucune ne change une frontière.

## Questions pour Quentin

**Q-A1 — En V1, la PWA de l'ordinateur est-elle un client léger d'`arbitre serve` ?** Elle amende votre arbitrage D-1 du 2026-11-02 (« la PWA est toujours une réplique »).
- (a) Oui : la PWA lit et agit par l'API d'`arbitre serve` sur l'adresse de bouclage. Le mode réplique (stockage du navigateur, relais) arrive avec la synchronisation et le téléphone, avec les mêmes composants.
- (b) Non : réplique dès la V1, avec une synchronisation locale vers `serve`, qui vérifie quand même chaque action du pilote.
- *Recommandation : (a).* La fenêtre de présence et la vérification du go doivent vivre sur la machine exécutante (RG-25.13), et il n'y a pas de synchronisation en V1 ; (b) construirait une synchronisation pour une seule machine.

**Q-A2 — `arbitre serve` tourne-t-il en permanence ?**
- (a) Oui, comme agent launchd de l'utilisateur, relancé s'il s'arrête.
- (b) Seulement quand vous ouvrez l'interface (`arbitre serve` à la main).
- *Recommandation : (a).* C'est lui qui lit la forge et l'état des sessions. Sans lui, pas d'alerte « attente de permission » en moins d'une minute (RG-26.2), et la pile vieillit (`inconnu`). Le coût : un processus léger permanent, qui n'écoute que sur 127.0.0.1.

### Arbitrages de Quentin sur l'architecture (2026-12-05)

- **Q-A1 :** oui. En V1, la PWA de l'ordinateur est un client léger d'`arbitre serve` (D-1 amendé) ; le modèle « réplique » revient avec le téléphone et la synchro.
- **Q-A2 :** oui, `arbitre serve` tourne en permanence (agent launchd), **avec une garde de performance** : il ne doit pas peser sur l'ordinateur. Exigences, mesurées et vérifiées par un banc dans `scripts/ci.d/` :
  - au repos, aucun réveil périodique inutile : événements du système de fichiers (FSEvents/kqueue) plutôt que relevé périodique ; tout temporisateur restant justifié et espacé ;
  - au repos, CPU moyen ≈ 0 % et mémoire résidente bornée (seuils fixés au spike S6, valeurs proposées : < 0,5 % CPU sur 10 min, < 50 Mo) ;
  - priorité basse : `ProcessType = Background` dans le plist launchd ;
  - un travail lourd (recherche plein texte, recalcul du score, détection de contradictions) est borné en durée et ne tourne qu'à la demande ou sur événement.
