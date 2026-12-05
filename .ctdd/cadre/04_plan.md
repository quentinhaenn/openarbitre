# Plan d'implémentation — OpenArbitre, cadre global (découpe en stories) — v4

## Traçabilité
- Sources qui font foi : `01_story.md` (dont « Arbitrages de Quentin (2026-12-05) » et suivants), `02_specs.md` (SPEC-US-19 à 35), `03_archi.md` (« Extension du 2026-12-05 » et « Arbitrages de Quentin sur l'architecture (2026-12-05) »), `05b_da_specs_v4.md` (toutes les sections d'arbitrage), `recalibration_measures.md` (coefficients mesurés), `backlog.md`, `CADRAGE.md`, état des stories dans `.ctdd/stories/`.
- Version précédente : `history/04_plan_v3.md` (validée le 2026-11-03, recalibrée le 2026-11-06) et sa revue `history/05_da_review_v3.md`.
- Date : 2026-12-05 · Statut : DRAFT v4, à soumettre à l'avocat du diable · Cycle sans code.
- **Objet de la v4** : le recalibrage qui place le module agents et la mémoire partagée. Ce qui reste valide de la v3 est gardé : identifiants des stories, règles de collision et d'intégration, amendement du socle, fiches des stories hors V1. **Une fiche v3 non reprise ici fait foi telle quelle dans `history/04_plan_v3.md`**, avec les seuls écarts listés au § « Après la V1 ».
- Identifiants stables. Nouveaux : `ST-A1` (amendement du socle), `ST-33` à `ST-43`, spike `S7`. Le spike « trousseau hors session » de la v3, appelé S6, devient **S8** : le nom S6 est pris par l'archi du 2026-12-05 (WebAuthn, verrouillage, performance de `serve`).
- Déjà fait, sans story : ST-01 à ST-04 (socle), spikes S1-A, S4 (S4-R), S5, et le **réglage des agents** (`AGENTS.md`, fusionné : `e42a07e`).

## Ce qui change depuis la v3

| Sujet | v3 | v4 |
|---|---|---|
| Périmètre V1 | planning complet sur agenda réel, puis decision diff, puis téléphone | **V1 = US-19 à 30 (US-29 réduite à RG-29.1), US-32, US-34, US-35** ; le planning de la V1 se limite à la pile, au score et au geste courant ; agenda et téléphone après la V1 ; US-31 juste après ; US-33 hors plan |
| Élément | créé par `arbitre-plan` (ST-05) | au socle (`ST-A1`, CONFLIT-18) ; ST-05 ne crée plus que l'extension du planning |
| MCP (ST-07) | voie P | voie F, après `ST-A1` (A-1 et A-4 touchent ses surfaces) ; prérequis des sessions et de la mémoire |
| Interface | PWA née avec le téléphone (ST-20) | `arbitre serve` et PWA locale avancés en V1 (`ST-35`, ARB-DA 3, Q-A1) ; le téléphone ajoute le mode réplique |
| Garde-fou des 10 entretiens | fin de plan | **retiré** (`CADRAGE.md`, arbitrage du 2026-12-05) |
| Voies | Socle, P, D, M | **F, P, A, U, D** en V1 ; M (téléphone) et la suite de P (agenda) après la V1 |
| Capacité | N = 2, budget 4,8 points (recalibrage du 2026-11-06) | inchangée ; une place réservée à D (« decision diff n'est pas retardé ») ; amendement planifié sans gel (§ Capacité) |

## Contexte technique
- **Codebase au 2026-12-05** : `arbitre-core` (no_std : hlc, write, merge, port `Store` asynchrone, catalog, module, signal, port `Ai`, `sim`), `arbitre-sqlite` (journal, projection reconstruite à la lecture, WAL), `arbitre` (CLI dérivée du catalogue, `modules.rs`, `tests/support/` : `Surface`, `conformance.rs`, `Observer`). Pas encore là : `arbitre-plan`, `arbitre-diff` (ST-22 à la phase 4), MCP, `arbitre-web`.
- **Stack ajoutée** (A-7) : `tiny_http`, `p256` + `sha2`, `leptos` (CSR) + `trunk`, `rmcp` + `tokio` (S5). Le reste passe par la bibliothèque standard ou des outils en sous-processus (`git`, `gh`, `claude`, `docker`, `kill`).
- **Patterns à respecter** (en place, `03_archi.md`) : espace de noms par module et `ModuleStore` ; catalogue source unique des surfaces et conformance générique ; signaux comme alertes du pilote ; ports en `LocalBoxFuture` avec simulateur sous `sim` ; identifiants déterministes par condensé ; JSON canonique. Aucun RPC entre processus d'`arbitre` : ils partagent le fichier SQLite.

## Analyse pré-plan

### Over-engineering détecté
- **Une story par US** donnerait 17 stories V1. Regroupées par livrable vérifiable, il en faut **13 plus 2 spikes** : US-9 et US-34 (même pile, même vue : ST-06), US-21, 22 et 24 (même dépôt : ST-33), US-20 et US-23 (même rapprochement : ST-34), US-26, 27, 29.1 et 30 (même lancement : ST-38), US-28 et US-32 (même fin de chantier : ST-39).
- **A-7 réparti story par story** (note de l'archi) ferait quatre amendements, chacun à arbitrage fort. Les dépendances sont déclarées une fois dans `ST-A1`, comme PL-6 l'a fait en ST-01 (voir Q2).
- **TBox `bloque` et `partie_de`** : constantes décrites, sans aucun code de détection (CONFLIT-28/29, réserve DA). Aucune tâche ne leur est donnée.
- **Spike S2** : réduit par l'archi au service local, que `ST-35` couvre ; il ne reste que S1-B + S2 pour le téléphone, après la V1.

### Under-engineering détecté
- **Relecture de toute la catégorie à chaque `records()`** (`arbitre-sqlite`) : la pile, le graphe et la mémoire relisent `arbitre/item` à chaque affichage. Contourné en V1 (lectures par voisinage pour la mémoire) ; `ST-06` et `ST-41` mesurent le temps d'affichage sur 1 000 éléments et fixent le seuil au-delà duquel une projection dérivée est ajoutée (amendement de l'adaptateur seul).
- **Check 7 de la conformance** (« mêmes actions partout ») contredit RG-25.12 : `ST-A1` (A-2), bloquant pour toute action du pilote.
- **Mesures G-4 jamais écrites** (F-40 non tenue) : sans horodatages, aucun recalibrage fiable au jalon J1. L'orchestrateur écrit `debut`, `fin` et `portes` dans le `state.json` de chaque story, dès `ST-A1` (G-4 inchangé).

### Risques identifiés

Les risques R-1 à R-13 de la v3 restent valables pour leurs stories (toutes après la V1 sauf R-5, R-10). R-6 (troisième module) est clos par le retrait du garde-fou.

| # | Risque | Probabilité | Impact | Mitigation |
|---|--------|-------------|--------|------------|
| R-5 | Saturation d'arbitrage : cinq voies, deux ou trois cycles ouverts | Haute | Arbitrages bâclés | N et budget recalibrés, une seule story forte à la fois, recalibrage au jalon J1 (G-5) |
| R-10 | Conflits de fusion entre voies | Haute | Intégration lente | Propriétaires et règles (§ Collisions), une fusion à la fois |
| R-14 | Claude Code ne fournit pas une capacité du lanceur (état, réponse, bac à sable, reprise) | Haute | US-26, 30, 32 dégradées | S7 en tête de voie A ; capacité absente ⇒ règle « surveillée », affichée (RG-26.5) ; aucune story ne dépend d'une capacité non confirmée par S7 |
| R-15 | WebAuthn sur `http://localhost` (Touch ID, `getPublicKey()`) ou lecture du verrouillage indisponible | Moyenne | Aucune action du pilote (US-25) | S6 en tête de voie U ; repli clé de sécurité externe, fenêtre réduite à `W` |
| R-16 | `arbitre serve` pèse sur l'ordinateur au repos | Moyenne | Le pilote l'arrête, la pile vieillit | Garde de performance (Q-A2) : banc dans `scripts/ci.d/`, seuils fixés par S6, livré par `ST-35` |
| R-17 | `ST-A1` (L forte) trop grosse pour un cycle | Moyenne | Toutes les voies V1 attendent | Trois PR dans l'ordre fixé (§ Amendements) ; une PR fusionnée débloque déjà ST-05 et ST-33 si elle porte A-3 |
| R-18 | Le bail par `flock` libéré par une commande qui ferme sa sortie | Basse | Double exécution | Plafond `ponytail:` documenté (archi) ; test de l'enveloppe sur vrais processus en `ST-37` |
| R-19 | Quota `gh` ou panne GitHub | Moyenne | Pile `inconnu` | Budget d'appels, `A_source`, `inconnu` jamais rassurant (RG-19.10), en `ST-34` |

## Unités et capacité (recalibrées)

- **Taille** (temps machine du cycle, mutation comprise) : S = 50, M = 100, L = 150 min. **Arbitrage** : faible = 1 point, moyenne = 2, forte = 4 ; 1 point = 15 min.
- **Durée recalibrée** = `k_m × taille + k_a × 15 × points`, avec `k_m = 1,89`, `k_a = 1,67` (`recalibration_measures.md`, T = 30). S faible 120 · S moyenne 145 · M moyenne 239 · M forte 289 · L moyenne 334 · L forte 384 min.
- **Plafond** : N = 2 cycles en même temps, budget de 4,8 points par soirée de 150 min, au plus un cycle fort (valeurs du 2026-11-06, `B` = 120). Un rythme d'une soirée par jour, week-end compris (arbitrage du 2026-11-06).
- **Mesures** : reconstruites, dominées par ST-01 et ST-02 ; `k_a` est probablement pessimiste pour le cycle autonome actuel (ST-03 et ST-04 seules : `f` = 0,13, d'où N = 3). C'est l'objet de Q1.

### Règles d'ouverture (v3, règles 1 à 7, avec trois amendements)
Inchangées : 1 (un cycle = élément moyen ou fort, spike ou geste compris ; un faible n'occupe pas de place mais compte ses points), 2 (au plus N cycles), 3 (au plus un fort), 4 (points de la soirée ≤ budget ; un élément peut toujours s'ouvrir seul), 5 (attente purement externe hors place), 7 (une voie qui attend un arbitrage n'en prend pas un autre).
- **6 (amendée) — priorité** : voies V1 dans l'ordre des priorités de Quentin, par dépendance (planning et bande d'abord, jusqu'à J1 ; puis sessions ; puis ménage, cycle, mémoire), puis D, puis les voies après la V1. **Exception : D garde une place réservée** dès qu'elle a un élément prêt (« decision diff n'est pas retardé ») ; les voies V1 se partagent les N − 1 autres. Sur la place forte, V1 passe devant D. Une voie dont l'élément suivant attend une arête cède sa place.
- **8 (nouvelle) — amendement planifié** : un amendement placé dans ce plan (`ST-A1`) s'ouvre comme une story, sans geler les autres voies. Le gel de la v3 (« plus aucun élément ne s'ouvre ») ne vaut que pour un amendement demandé en cours de route.
- **9 (nouvelle) — recalibrage au jalon J1** (G-5, 30 min, 2 points) : si les horodatages G-4 existent pour `ST-A1` à `ST-37`, `k_m`, `k_a`, `f`, N et le budget sont recalculés par la formule de la v3 (§ Recalibrage, inchangé), et ce fichier est daté de nouveau.

## Gestes hors story

| # | Geste | Quand | Charge |
|---|---|---|---|
| G-2 | Entretiens design partners | En continu ; la démo ST-22 sert dès sa fusion | hors plan |
| G-3 | Annotation du harnais (30 à 50 cas) | Voie D, entre ST-25 et ST-26 (v3) | forte + : 6 points |
| G-4 | Horodatages par story dans `state.json` | À chaque passage de main, dès `ST-A1` | faible |
| G-5 | Recalibrage au jalon J1 | Fin de `ST-37` | moyenne : 2 points |

## Spikes

Verdict écrit dans `.ctdd/spikes/Sn.md`, aucun code en production, un worktree chacun ; un spike moyen ou fort occupe une place (règle 1).

| Spike | Question (critères dans `03_archi.md`) | Place | Bloque | Taille | Arbitrage |
|---|---|---|---|---|---|
| **S6** | (1) WebAuthn plateforme sur `http://localhost` : enrôlement et assertion Touch ID dans Safari et Chrome, `rp.id = localhost`, UV vrai ; (2) `getPublicKey()` rend un SPKI P-256 vérifiable par `p256` ; (3) état « écran verrouillé » lu depuis un processus utilisateur, ≤ 2 s ; **(4) seuils de repos d'`arbitre serve`** : CPU et mémoire résidente d'une boucle `tiny_http` plus une veille FSEvents/kqueue au repos sur 10 min, méthode de mesure reproductible en CI (valeurs proposées : < 0,5 % CPU, < 50 Mo) | **Tête de la voie U** | ST-35 (seuils du banc), ST-36 | S | moyenne (2) : essais Touch ID à la main |
| **S7** | Ce que l'adaptateur lanceur Claude Code peut faire, capacité par capacité : `launch` (modèle, réflexion, cwd, config MCP, variable d'environnement), `read_state` (`claude agents --json --all` ou équivalent, fraîcheur), `send_reply`, `restrict` (bac à sable), `stop`, `resume` avec lien vers l'ancienne session. Pour chacune : supportée ou non, comment, format. Budget court | **Tête de la voie A** | ST-38 (capacités tenues ou surveillées) | S | faible (1) |
| S8 (ex-S6 v3) | Trousseau lisible depuis launchd et systemd sans session ; repli fichier `0600` | Voie P après la V1, avant ST-11 | ST-11, ST-19 | S | faible (1) |
| S3-L, S3-V | Google Calendar (v3 inchangé ; Quentin est admin du Workspace) | Voie P après la V1 | ST-10, ST-15b | S | v3 |
| S1-B + S2 | SQLite-WASM sur appareils ; PWA installable et hors ligne servie par le relais | Voie M après la V1 | ST-20 | M | forte (4) |

## Stories de la V1

**Légende** (v3) : Zone Full / Std / Gen ; Taille S / M / L ; Arbitrage faible / moyenne / forte ; Durée recalibrée en minutes ; **J1** = fait partie du premier jalon utilisable ; « Sans valeur seule » = aucun jalon posé sur elle seule.

---

### Voie F — socle étendu

#### ST-A1 : Amendement du socle — élément, arêtes, pilote, identité, ports · **J1**
- **Objectif** : le contrat que tout le module agents, la mémoire et le planning partagent, gelé une fois : l'élément et ses arêtes au socle, les actions réservées au pilote, l'identité de l'appelant, les ports `Repo`, `Forge`, `TextIndex`.
- **Zone** : Core / Full (élément, graphe, `inconnu`, règle de clôture) ; Supporting / Std (catalogue, conformance) ; Gen (CI). **Taille** : L. **Arbitrage** : forte (contrat gelé pour toutes les voies). **Durée** : 384. **Sans valeur seule.**
- **Couvre** : US-19 (RG-19.1 à 19.7, 19.9, 19.10 ; INV-85 à 90, 154 ; PROP-48, 49) · CONFLIT-18, 22, 27, 28, 29, 32 · AMB-23, 24, 25 · K-12 · amendements **A-1 à A-8** (§ Amendements).
- **Crates** : `arbitre-core` (`item`, `graph`, ports `Repo`, `Forge`, `TextIndex` et leurs simulateurs sous `sim`, `Context.caller`, `ActionDescriptor.pilot_only`), `arbitre` (`tests/support/conformance.rs` check 7, `wiring/arbitre.rs` : actions `arbitre item …`), `docs/decisions/ST-01-dependencies.md`, `Cargo.toml` racine, `scripts/ci.d/30-st01-graph.sh`.
- **Dépendances** : ST-04.
- **Livrable, en trois PR fusionnées dans cet ordre** :
  1. A-7 + A-8 : dépendances déclarées dans `[workspace.dependencies]` et le document de décision ; arêtes interdites (module ↛ module, ↛ `arbitre-sqlite`, ↛ `arbitre-sources`, ↛ `arbitre-memory`) ; contrôle wasm32 étendu à `arbitre-memory` et `arbitre-web` (sans échec si la crate n'existe pas, comme en ST-01) ;
  2. A-1 + A-2 + A-4 : `pilot_only` validé (`pilot_only ⇒ mutating`), non dérivé en CLI ni en MCP, refus explicite `pilot_only` (catégorie `Refusal`) ; check 7 devenu `GUI \ pilot_only ⊆ CLI ⊆ MCP` et check « aucune action `pilot_only` visible en CLI ni en MCP » ; `Context.caller` rempli depuis `ARBITRE_SESSION` ;
  3. A-3 + A-5 + A-6 : types `Item`, `ItemType`, `StoredStatus`, `Status` (`Unknown` dérivé), `Recipient`, `Origin`, `Edge`, `ItemOp` ; `ModuleStore` lit éléments et arêtes et applique opérations d'élément et écritures de l'espace **en une transaction** ; fonctions pures `status`, `playable`, `unblocks`, `unblocks_direct`, `cycles`, `Item::is_work()` ; dispositions gelées `arbitre/item`, `edge`, `source`, `attestation`, `tbox-entry`, `tbox-version`, `compatible`, `project`, `authenticator`, `settings` ; mots réservés `memory`, `item`, `serve`, `mcp` ; ports `Repo`, `Forge`, `TextIndex` (traits + simulateurs ; l'adaptateur FTS5 vient avec sa première utilisatrice, ST-41).
- **Critère de complétion** :
  - propriétés vertes : jouable et débloque sur diamants et chaînes, boucle locale refusée, boucle reçue signalée par `cycles()`, ordre d'arrivée indifférent ; `inconnu` dérivé, jamais stocké, un bloqueur `inconnu` bloque ;
  - règle de clôture de CONFLIT-32 tenue dans `ItemOp::SetStatus` (créateur, `user`, source, exécuteur) ;
  - une opération d'élément et une écriture de l'espace du module échouent ou réussissent ensemble (arrêt brutal simulé) ;
  - module factice : une action `pilot_only` absente de l'aide CLI, de la liste MCP (dès ST-07), refusée en appel explicite avec le code de la table ; conformance verte pour le module factice ;
  - CI de frontières : une arête interdite ajoutée exprès fait échouer `scripts/ci.sh` (cas faux essayé) ;
  - mutation ≥ 85 % sur `item` et `graph`.

#### ST-07 : L'assistant agit par MCP (v3, modifiée)
- **Objectif, couverture, critères** : fiche v3. **Écarts** : voie **F** (était P) ; `pilot_only` jamais dérivé dans la liste d'outils (A-1) ; `Context.caller` rempli depuis `ARBITRE_SESSION` (A-4) ; la parité MCP entre dans le check 7 amendé.
- **Zone** : Supporting / Std ; Gen pour le transport. **Taille** : M. **Arbitrage** : moyenne. **Durée** : 239.
- **Dépendances** : **ST-A1**, S5 (fait).

#### ST-41 : Mémoire partagée — affirmer, lire, chercher
- **Objectif** : chaque session et le pilote affirment, lisent et cherchent des connaissances de projet, avec provenance et portée, par la CLI et le MCP.
- **Zone** : Core / Full (validation, attestation, individus à clé, portée) ; Gen (index FTS5). **Taille** : L. **Arbitrage** : moyenne. **Durée** : 334.
- **Couvre** : US-35, RG-35.1 à 35.7, 35.15 (INV-167 à 173, 177) · AC-35.1 à 35.5 · CONFLIT-30, MANQUE-11 · réserves DA mémoire (tokeniseur `trigram remove_diacritics 1`, BM25, limite 20 paginée, préfixe de `concerne`, trois voisins à l'affirmation).
- **Crates** : **`arbitre-memory` (naît, no_std)**, `arbitre-sqlite` (table FTS5 dans la transaction d'écriture, implémente `TextIndex`), `arbitre` (`wiring/arbitre.rs` : `arbitre memory …`).
- **Dépendances** : ST-A1, **ST-07** (accès MCP).
- **Critère de complétion** : cas 1 de la matrice US-35 (« authentification » trouve « authentifier ») ; une recherche ne rend jamais rien d'une autre portée ; affirmer écrit tout ou rien et n'est jamais refusé pour un motif de typage ; projet écrit par une action `pilot_only` ; `Item::is_work()` exclut les connaissances de toute pile et de tout compte ; temps d'affichage mesuré sur 1 000 connaissances, seuil de projection dérivée fixé.

#### ST-42 : Mémoire partagée — TBox, contradictions, fraîcheur
- **Objectif** : la mémoire s'améliore au fil des passages : contradiction → question au pilote, fraîcheur liée au contenu des fichiers, promotion des sortes récurrentes, session lancée qui reçoit la mémoire de son projet.
- **Zone** : Core / Full. **Taille** : L. **Arbitrage** : moyenne. **Durée** : 334.
- **Couvre** : RG-35.8 à 35.14 (INV-174 à 176 ; PROP-59 à 62), **RG-26.7** (INV-178, AC-26.6) · AC-35.6 à 35.9 · Q-M1, Q-M3, Q-M4, K-2.
- **Crates** : `arbitre-memory`, `arbitre` (actions `pilot_only` de TBox et de réponse dans `wiring/arbitre.rs`).
- **Dépendances** : ST-41, **ST-33** (adaptateur git de `Repo` : empreintes), **ST-36** (actions du pilote), **ST-38** (sessions lancées).
- **Critère de complétion** : `contradictions` testée par permutation de l'ordre d'arrivée ; réconciliation des questions dans la transaction de l'écriture (« levée par … ») ; fraîcheur inchangée après un squash ou une branche supprimée (empreinte de contenu) ; exemples de promotion calculés à l'affichage, jamais stockés ; une session qui corrige une connaissance du pilote ⇒ alerte ; session lancée sur un dépôt d'un projet ⇒ mémoire disponible, dépôt sans projet ⇒ signalé.

---

### Voie P — planning

#### ST-05 : Extension planning de l'élément (v3, réduite) · **J1**
- **Objectif** : l'utilisateur crée, modifie, fait et supprime ses éléments, avec priorité, durée proposée et marque d'urgence ; le planning étend l'élément du socle sans le recréer.
- **Zone** : Core / Full. **Taille** : M. **Arbitrage** : moyenne. **Durée** : 239.
- **Couvre** : US-6 (AC-6.1 à 6.4 ; RG-6.1 à 6.4), US-7 (RG-7.1, 7.2, 7.4 ; AC-7.1, 7.4, 7.5) · `marqué_urgent` de RG-13.3 (la part « échéance avant d* » attend le placement, après la V1) · CONFLIT-32 (`plan done` sur les éléments de l'utilisateur seulement).
- **Crates** : **`arbitre-plan` (naît)**, `arbitre` (`modules.rs` : une ligne ; `wiring/plan.rs`).
- **Dépendances** : **ST-A1**.
- **Critère de complétion** : fiche v3 (conformance, engagement daté sans échéance refusé, `en_retard`, `supprimer` journalisée), plus : `plan done` refusé sur un élément créé par un autre module (geste des agents) ; extension stockée dans `plan/item/<id>` sous l'identifiant de l'élément.

#### ST-06 : Pile ordonnée, score et un geste à la fois (v3, étendue) · **J1**
- **Objectif** : une seule pile triée, un ordre proposé explicable qui ne bouscule rien hors insertion et « appliquer », et une vue qui ne présente qu'un geste courant et une question épinglée.
- **Zone** : Core / Full. **Taille** : L. **Arbitrage** : moyenne (poids par défaut, RENVOI-6). **Durée** : 334.
- **Couvre** : US-9 (AC-9.1 à 9.6 ; RG-9.1 à 9.3, 9.5 à 9.7 ; INV-38 à 41, 153 ; PROP-47), US-34 (RG-34.1 à 34.5 ; INV-149 à 152 ; PROP-46) · CONFLIT-2, 10, 19 · N-10, N-16 (`f_tient` = 0, « capacité inconnue »).
- **Crates** : `arbitre-plan` (`item`, `score`, `current`), `arbitre` (`wiring/plan.rs`).
- **Dépendances** : ST-05.
- **Critère de complétion** : fiche v3 de ST-06 (rang fractionnaire, deux réordonnancements fusionnés, pile vide), plus : propriété « aucune variation des entrées du score ne change un rang hors insertion, déplacement et appliquer » ; insertion jamais au-dessus du geste courant sauf urgence annoncée ; question épinglée qui ne masque jamais un urgent ; matrice US-34 cas 1 à 6 ; détail du score identique en humain et en JSON ; temps d'affichage mesuré sur 1 000 éléments.

---

### Voie A — agents et sources

#### S7 (spike, tête de voie) — voir § Spikes.

#### ST-33 : Dépôt de gestes — formes, catégories, objets typés · **J1**
- **Objectif** : n'importe quel agent dépose un geste par la ligne de commande (puis le MCP, sans code de plus) ; seuls des gestes bien formés, adressés à qui peut les faire, entrent dans la pile.
- **Zone** : Core / Full (formes, empreinte, refus à l'entrée, identité) ; Gen (adaptateur git). **Taille** : L. **Arbitrage** : moyenne (critère décidable de RG-21.3, catégories). **Durée** : 334.
- **Couvre** : US-21 (RG-21.1 à 21.10 ; INV-94 à 100, 157 ; PROP-28, 29), US-22 (RG-22.1 à 22.7 ; INV-101 à 106, 158), US-24 (RG-24.1 à 24.5 ; INV-111 à 115) · partie « Dépôt » de RG-25.2 (copie absente, fichiers suivis modifiés, révision ≠ tête ⇒ refus à l'entrée ; INV-117 côté dépôt) · N3-3, N3-7 · QD-2.
- **Crates** : **`arbitre-agents` (naît)** (`gesture`), **`arbitre-sources` (naît)** (`git` : adaptateur de `Repo`), `arbitre` (`modules.rs` : une ligne ; `wiring/agents.rs`).
- **Dépendances** : **ST-A1**.
- **Critère de complétion** : refus à l'entrée en signal, jamais en silence ; déposant non vérifié accepté et marqué ; compte rendu sans bruit et lot de cadrage (`parent`) ; dépôt d'une même clé `(chantier, point)` deux fois ⇒ un seul élément ; le geste apparaît dans la pile de ST-06 s'il est fusionné, sinon dans `arbitre item list` ; contrat de l'adaptateur git sur un vrai dépôt temporaire.

#### ST-34 : Sources et rapprochement — une pile juste · **J1**
- **Objectif** : la pile est rapprochée de la forge avant tout affichage : un geste fait ailleurs disparaît, une source injoignable rend `inconnu`, jamais « à jour ».
- **Zone** : Core / Full (rapprochement pur) ; Gen (adaptateur `gh`). **Taille** : L. **Arbitrage** : moyenne. **Durée** : 334.
- **Couvre** : US-20 (RG-20.1 à 20.7 ; INV-91 à 93, 156 ; PROP-25 à 27), US-23 (RG-23.1 à 23.7 ; INV-107 à 110 ; PROP-30 à 32) · RG-21.7 (lecture déclenchée à l'affichage ; la boucle périodique vient avec `serve`, ST-35) · N-3, N-20, AMB-25, RENVOI-10.
- **Crates** : `arbitre-core` (**nouveau fichier** `source.rs` : `reconcile_source`, pur), `arbitre-sources` (`forge` : `Forge` par `gh`, trafic vu par l'`Observer`), `arbitre-agents`.
- **Dépendances** : ST-33.
- **Critère de complétion** : source simulée : objet clos ⇒ geste purgé, une source écrite par un agent qui clôt un geste du pilote ⇒ « retiré par l'agent », jamais « répondu » ; une seule question « déjà fait ? » ; budget d'appels et `A_source` respectés ; `gh` injoignable ⇒ `inconnu` affiché avec l'âge de lecture ; observateur PROP-2 : seule sortie vers la forge.

#### ST-37 : Exécuteur et bail · **J1**
- **Objectif** : une commande autorisée est exécutée par OpenArbitre seul, une seule fois, dans la copie de la session, avec une issue toujours écrite, y compris après un redémarrage.
- **Zone** : Core / Full (sécurité, dans le modèle de menace). **Taille** : M. **Arbitrage** : forte. **Durée** : 289.
- **Couvre** : RG-25.2 (contrôles à la prise et après l'issue), RG-25.4 (PROP-50), RG-25.8 (INV-122), RG-27.1 (PROP-37, reprise des baux), « interrompre une exécution » (action `pilot_only`, Q3 itération 3) · N3-2, N3-4, N3-5 · AMB-29.
- **Crates** : `arbitre-agents` (`executor`), `arbitre` (sous-commande cachée `agents exec` dans `main.rs` : une ligne ; signal d'interruption envoyé par `serve`).
- **Dépendances** : **ST-36** (go), ST-33.
- **Critère de complétion** : vrais processus `sh` : réussite, échec, blocage borné par `D_exec`, arrêt brutal de l'enveloppe ; deux demandes simultanées ⇒ une seule prise ; geste redevenu non jouable ⇒ prise refusée, autorisation gardée ; révision dépassée ⇒ caduc, la session redépose ; lecture de source reçue pendant l'exécution appliquée après l'issue ; redémarrage ⇒ verrou occupé gardé, verrou libre sans issue ⇒ `unknown` puis règle d'issue (relançable sur cible non critique, le pilote tranche sur cible critique).

#### ST-38 : Sessions — lancer, voir l'état réel, reprendre, un modèle par rôle
- **Objectif** : OpenArbitre lance les sessions d'agents dans leur propre copie de travail, avec le modèle de leur rôle, montre leur état réel (dont « attend une permission » en moins d'une minute) et les reprend après un redémarrage.
- **Zone** : Core / Full (état = fonction du rapport, copie par session, rôle → modèle) ; Gen (adaptateur Claude Code). **Taille** : L. **Arbitrage** : forte (dépendance externe la plus risquée). **Durée** : 384.
- **Couvre** : US-26 (RG-26.1 à 26.6 ; INV-124, 125, 161, 162 ; PROP-35, 36), US-27 (RG-27.2, 27.3 ; INV-126, 127), **RG-29.1** (INV-133), US-30 (RG-30.1 à 30.4, 30.6 ; INV-136 à 139, 141 ; RG-30.5 BYOK hors V1), RG-25.6 (PROP-33, réponse par `send_reply` si S7 la confirme, sinon lue par la session), RG-25.14 (INV-165, bac à sable au choix) · AMB-31, AMB-35, N-19.
- **Crates** : `arbitre-agents` (`session`, `role`, port `Launcher` + simulateur, `adapters/claude_code.rs`), `arbitre-sources` (`worktree_add`/`remove`/`list` de `Repo`), `arbitre` (`serve/` : boucle d'état des sessions).
- **Dépendances** : **S7**, **ST-07** (config MCP de la session), **ST-35** (boucles de `serve`), ST-33.
- **Critère de complétion** : chaque règle tenue ou « surveillée » selon les capacités relevées par S7, affichée avec la session ; copie `<données>/worktrees/<chantier>/<session>` sur `oa/<chantier>/<session>`, jamais partagée ; `N_sessions` et rôle hors de la phase courante refusés ; état `inconnu` au-delà de `A_session` ; alerte « attente de permission » < 60 s sur le simulateur ; modèle effectif ≠ modèle du rôle ⇒ écart signalé ; « où en étions-nous » après redémarrage simulé.

#### ST-39 : Fin de chantier — cycle C-TDD imposé et ménage
- **Objectif** : chaque chantier suit ses phases, stockées dans OpenArbitre ; la fusion n'est acceptée que phases validées ; à la fin, ce qui est prouvé récupérable est rendu d'office et le reste groupé en une question.
- **Zone** : Supporting / Std (phases, récupérabilité par sorte) ; Core / Full pour « jamais de travail non sauvegardé rendu » (RG-28.3, bloquant). **Taille** : L. **Arbitrage** : moyenne. **Durée** : 334.
- **Couvre** : US-32 (RG-32.1 à 32.3, 32.5 à 32.7 ; INV-145 à 148, 164 ; PROP-57 ; RG-32.4 hors V1), US-28 (RG-28.0 à 28.6 ; INV-128 à 132, 163 ; PROP-38, 54 ; sortes V1 : copie, session, projet Docker Compose ; RG-28.7 hors V1) · N-6, N-8, N-9, Q4 et Q2 de l'itération 3.
- **Crates** : `arbitre-agents` (`chantier`, `resource`), `arbitre` (`wiring/agents.rs`).
- **Dépendances** : **ST-38**, ST-34 (revue fusionnée lue à la forge, squash compris), ST-36 (go de fusion, actions du pilote : valider, amender).
- **Critère de complétion** : go de fusion refusé tant qu'une phase n'est pas validée ; amender remplace les phases non validées, l'historique reste ; copie référencée par un geste `Autorisé` ou `En exécution` jamais rendue ; `docker compose -p <nom> down` sans `-v` ni `--rmi` ; une nouvelle sorte de ressource s'ajoute sans toucher au cœur (sorte factice en test).

---

### Voie U — interface du pilote

#### S6 (spike, tête de voie) — voir § Spikes.

#### ST-35 : `arbitre serve` et PWA locale — la pile à l'écran · **J1**
- **Objectif** : un serveur local permanent et léger sert la PWA, qui montre la pile, le geste courant et la question épinglée ; il relit les sources périodiquement.
- **Zone** : Gen (serveur HTTP, PWA, launchd) ; Supporting / Std (exposition, RG-25.15). **Taille** : M. **Arbitrage** : moyenne. **Durée** : 239. **Sans valeur seule** (la valeur vient des actions du pilote, ST-36).
- **Couvre** : RG-25.15 (INV-166), RG-25.1 (lecture), AC-3.1 (surface GUI), Q-A1 (client léger), Q-A2 (permanent), **garde de performance** ; boucle de lecture des sources (RG-21.7, RG-23.5 en périodique).
- **Crates** : `arbitre` (`serve/` sur `tiny_http`, `main.rs` : une ligne `serve` ; `tests/support/surfaces/gui.rs` : une ligne d'enregistrement), **`arbitre-web` (naît)** (Leptos CSR, client de `GET /api/…`) ; nouveau fichier `scripts/ci.d/70-st35-serve-idle.sh` ; installation launchd (`arbitre serve install`).
- **Dépendances** : **S6** (seuils), ST-A1 (A-2), **ST-06** (pile et geste courant).
- **Garde de performance** (Q-A2), vérifiée par le banc `70-st35-serve-idle.sh` :
  - au repos, aucun réveil périodique inutile : veille par événements (FSEvents/kqueue sur le fichier SQLite et le WAL), tout temporisateur restant justifié et espacé (lecture des sources à `A_source`) ;
  - au repos, CPU moyen et mémoire résidente sous les seuils fixés par S6 (proposés : < 0,5 % sur 10 min, < 50 Mo) ; durée du banc en CI fixée au cycle, banc complet de 10 min en local ;
  - `ProcessType = Background` dans le plist launchd ;
  - travail lourd (plein texte, score, contradictions) borné en durée, à la demande ou sur événement.
- **Critère de complétion** : `Host` ou `Origin` étranger refusé, aucune écriture par `GET`, `frame-ancestors 'none'`, écoute sur 127.0.0.1 seulement ; parité `GUI \ pilot_only ⊆ CLI ⊆ MCP` verte avec `gui.rs` ; le banc échoue si une boucle de 100 ms est ajoutée exprès (cas faux essayé) ; un geste fait à la forge disparaît de la PWA en moins d'une minute.

#### ST-36 : Fenêtre de présence et go · **J1**
- **Objectif** : le pilote ouvre une fenêtre de présence par Touch ID, puis répond, autorise, déclare fait ou renvoie d'un clic depuis la PWA ; la machine exécutante vérifie chaque action.
- **Zone** : Core / Full (fenêtre de présence, vérification du go) ; Supporting (sécurité) / Full malgré la zone (WebAuthn). **Taille** : M. **Arbitrage** : forte. **Durée** : 289.
- **Couvre** : US-25 : RG-25.1, 25.3, 25.5, 25.10 à 25.13 (INV-116, 118, 120, 159 ; PROP-51, 52, 58) ; écran du go (révision sur branche protégée, déposant non vérifié) ; actions `pilot_only` du socle sur les éléments (déclarer fait, retirer et rétablir une arête) · AC-25.9, AC-25.10 · N-14, N3-10. RG-25.7 et 25.9 `[après synchro]`.
- **Crates** : `arbitre-core` (**nouveau fichier** `presence.rs` : `PresenceWindow`, pur), `arbitre` (`serve/` : défi, vérification ECDSA P-256 sur `authenticatorData ‖ SHA-256(clientDataJSON)`, enrôlement), `arbitre-web` (écrans du go, enrôlement), `arbitre-agents` (actions `pilot_only` des gestes).
- **Dépendances** : ST-35, **ST-34** (`Forge::read` à l'acceptation, RG-25.10), S6.
- **Critère de complétion** : vecteurs de test WebAuthn, toute altération rejetée ; fenêtre fermée au verrouillage et après `W` ; go critique ⇒ preuve redemandée ; go en double appliqué une fois ; production ⇒ 30 s depuis la dernière modification, sur l'horloge de la machine ; action `pilot_only` d'un auteur autre que `UiUser` refusée (défense en profondeur) ; essai réel Touch ID dans Safari et Chrome.

---

### Voie D — decision diff (en parallèle, place réservée)

#### ST-22 : `arbitre diff check` — reprise à la phase 4
- Fiche v3 et arbitrage « Rust en premier » ; phases 1 à 3 arbitrées dans `.ctdd/stories/ST-22/` (deux PR, essais sur 2 ou 3 dépôts Rust). **Reste** : phases 4 à 8. **Taille** : L. **Arbitrage** : moyenne (le gros de l'arbitrage, phases 1 à 3, est fait). **Durée restante** : 300 (≈ 88 % du temps machine d'un L, part mesurée des phases 4 à 8 sur ST-01 à ST-03, plus 2 points).
- **Écart v4** : la migration des règles de source de `graphe.py` (ST-22) et l'extension des arêtes de crates (`ST-A1`, A-8) touchent le même contrôle : voir § Collisions.

Le reste de la voie D est inchangé (fiches v3) : ST-23 → ST-24 → ST-25 → G-3 → ST-26 → ST-27 → ST-28 → ST-29 → ST-30 → ST-31 → ST-32. Le port `Dépôt` de ST-24 réutilise `Repo` (`ST-A1`) si son cycle le confirme (archi). La place de l'extracteur Python après S4 se découpe au cycle de ST-23 (arbitrage du 2026-11-03).

---

## Après la V1

| Story | Voie | Taille, arbitrage, durée | Écart par rapport à la fiche v3 |
|---|---|---|---|
| **ST-43 : Voir venir les limites (US-31)** | A, **juste après la V1** | M, moyenne, 239 | nouvelle ; RG-31.x (PROP-42 à 44, 56) ; dépend de ST-38 ; repli déclaré par rôle, sinon attendre et reprendre (QD-4) ; consommation peut-être non exposée (RG-31.6) |
| ST-08, ST-09, S8, ST-11 à ST-16, S3-V, ST-10, ST-15b (ST-17 en repli) | P | v3 | ST-09 : `f_tient` devient réel (fin de « capacité inconnue ») ; ST-11 dépend de **S8** (ex-S6) et réutilise l'installation launchd de ST-35 ; ST-13 : la question vit dans la pile du socle (élément de type décision, clé déterministe RG-13.7) ; ST-06 n'a plus rien à faire ici |
| ST-04b, ST-18, ST-19, S1-B + S2, ST-20, ST-21 | M | v3 | ST-19 dépend de **S8** ; ST-20 ajoute le **mode réplique** à `arbitre-web`, né en ST-35 (Q-A1) ; ST-21 : la surface GUI existe déjà, il reste la parité du mode réplique et les règles `[après synchro]` (RG-25.7, 25.9, 23.2, 26.6 multi-appareils) |
| Reste d'US-29 (ébauche), RG-35.16, RG-28.7, RG-32.4, RG-30.5, `remplace` | — | — | non placés : hors V1 par arbitrage ; à placer quand l'usage les demande |
| US-33 (compilateur C-TDD) | — | — | hors plan (pas encore de dépôt, QD-5) |

## Voies

| Voie | Contenu V1, dans l'ordre | Propriétaire exclusif de |
|---|---|---|
| **F — socle étendu** | ST-A1 → ST-07 → ST-41 → ST-42 | `arbitre-core` (contrat), `arbitre-memory`, `arbitre-sqlite`, `arbitre/{mcp/, wiring/arbitre.rs}`, `tests/support/{conformance.rs, surfaces/mcp.rs}`, `docs/decisions/ST-01-dependencies.md`, `Cargo.toml` racine |
| **P — planning** | ST-05 → ST-06 (puis, après la V1 : ST-08 → ST-09 → S8 → ST-11 … ST-15b) | `arbitre-plan`, `arbitre-calendar`, `arbitre/{wiring/plan.rs, scheduler/}` |
| **A — agents et sources** | S7 → ST-33 → ST-34 → ST-37 → ST-38 → ST-39 (puis ST-43) | `arbitre-agents`, `arbitre-sources`, `arbitre/wiring/agents.rs`, `core/source.rs` |
| **U — interface du pilote** | S6 → ST-35 → ST-36 | `arbitre/serve/`, `arbitre-web` (jusqu'à ST-20), `tests/support/surfaces/gui.rs`, `core/presence.rs`, `scripts/ci.d/70-st35-serve-idle.sh` |
| **D — decision diff** | ST-22 (phase 4) → ST-23 → … → ST-32 (v3) | `arbitre-diff`, `arbitre-ai`, `arbitre/{wiring/diff.rs, wiring/ai.rs}`, `action.yml` |
| M — téléphone (après la V1) | ST-04b → ST-18 → ST-19 → S1-B + S2 → ST-20 → ST-21 | `arbitre/relay/`, `sync`, mode réplique d'`arbitre-web` |

**Arêtes entre voies** (toutes déclarées dans les fiches) :
- ST-A1 (F) → ST-05 (P), ST-33 (A), ST-35 (U) ;
- ST-06 (P) → ST-35 (U) ; ST-34 (A) → ST-36 (U) ; ST-36 (U) → ST-37, ST-39 (A), ST-42 (F) ;
- ST-07 (F) → ST-38 (A), ST-27, ST-32 (D) ; ST-35 (U) → ST-38 (A) ; ST-33, ST-38 (A) → ST-42 (F) ;
- après la V1 : arêtes v3 (ST-11 → ST-19 ; ST-08, ST-16 → ST-20 ; ST-06, ST-08, ST-13 → ST-21), S8 → ST-11, ST-19.

Graphe : `formal/plan-v4.puml` (section « Plan » de `formal/spec-formelle.md`).

## Amendements du socle : placement

Tous dans **`ST-A1`**, voie F, propriétaire unique. Ordre de fusion : PR 1 (A-7, A-8) → PR 2 (A-1, A-2, A-4) → PR 3 (A-3, A-5, A-6).

| # | Amendement | PR de ST-A1 | Première story qui s'en sert |
|---|---|---|---|
| A-1 | `pilot_only` au catalogue, refus en CLI | 2 | ST-36 (actions du pilote) ; ST-07 (non dérivé en MCP) |
| A-2 | Check 7 `GUI \ pilot_only ⊆ CLI ⊆ MCP` ; `gui.rs` ajouté plus tard au registre, sans amendement | 2 | ST-35 (`gui.rs`) |
| A-3 | Élément, arêtes, `ModuleStore` étendu, une transaction | 3 | ST-05, ST-33 |
| A-4 | `Context.caller` depuis `ARBITRE_SESSION` | 2 | ST-33 (identité du déposant) |
| A-5 | Dispositions mémoire, projet, authentificateur, réglages ; mots réservés | 3 | ST-41, ST-36 |
| A-6 | Ports `Repo`, `Forge`, `TextIndex` + simulateurs | 3 | ST-33 (`Repo`), ST-34 (`Forge`), ST-41 (`TextIndex`, adaptateur FTS5) |
| A-7 | Dépendances (`tiny_http`, `p256`, `sha2`, `leptos`, `trunk`, `rmcp`, `tokio`) déclarées une fois | 1 | ST-07, ST-35, ST-36 |
| A-8 | CI de frontières étendue | 1 | toutes |

Après `ST-A1`, `arbitre-core` ne change plus que par **nouveaux fichiers déclarés** (`source.rs` en ST-34, `presence.rs` en ST-36) et une ligne `mod` en fin de `lib.rs`. Tout autre changement est un amendement non planifié (règle de gel de la v3).

## Points de collision et règles

Tableau v3 conservé ; lignes changées ou ajoutées :

| Point de collision | Voies | Règle |
|---|---|---|
| `arbitre-core` | F (`ST-A1`) ; A (`source.rs`), U (`presence.rs`) | Contrat gelé après `ST-A1` ; ajouts en fichiers neufs, `mod` en fin de `lib.rs` |
| `tests/support/conformance.rs` | F seule (`ST-A1`, A-2) | Gelé ensuite ; seul point d'extension : `tests/support/surfaces/` (`mcp.rs` ST-07, `gui.rs` ST-35) |
| `arbitre` : `modules.rs` | P (ST-05), A (ST-33), D (ST-22) | Une ligne chacune, ajout en fin |
| `arbitre` : `main.rs` | F (`mcp`), U (`serve`), A (`agents exec`), P et M après la V1 | Une ligne par sous-commande hors catalogue, ajout en fin |
| `arbitre/wiring/arbitre.rs` (actions du socle) | F seule (`ST-A1` éléments ; ST-41, ST-42 mémoire) | Séquentiel dans la voie |
| `arbitre-agents` | A seule (ST-33, 34, 37, 38, 39) | Voie séquentielle ; U ajoute les actions `pilot_only` des gestes en ST-36 dans un fichier neuf (`pilot.rs`) |
| `arbitre-sources` | A seule (`git` ST-33, `forge` ST-34, worktrees ST-38) | Séquentiel dans la voie |
| `arbitre-web` | U (ST-35, ST-36), puis M (ST-20, ST-21) | Séquentiel ; M commence après la V1 |
| `scripts/ci.d/30-st01-graph.sh` et règles de `graphe.py` | F (`ST-A1`, A-8 : arêtes de crates) ; D (ST-22 : règles de source migrées vers le fichier d'invariants) | La seconde fusionnée se rebase ; les arêtes de crates restent hors AST (arbitrage du 2026-11-03), les règles de source passent à ST-22 |
| `scripts/ci.d/` | F (A-8), U (`70-st35-serve-idle.sh`), D (PR 0 de ST-22 : `--copy-vcs`) | Nouveaux fichiers seulement, préfixe numéroté par story |
| Installation launchd | U (ST-35, `serve`) ; P (ST-11, après la V1) | ST-35 crée l'aide d'installation, ST-11 la réutilise |
| `Cargo.toml` racine | F seule (`ST-A1`, A-7) | Plus aucune dépendance partagée ajoutée en V1 hors amendement |

Protocole d'intégration v3 inchangé : un worktree et une branche par story ; rebase sur `main` juste avant de fusionner ; une fusion à la fois ; les autres voies se rebasent au début de leur story suivante.

## Calendrier

Déroulé des règles 1 à 9 élément par élément (même script et mêmes conventions que le recalibrage du 2026-11-06, gardé hors du dépôt) : durées recalibrées, points comptés à la soirée d'ouverture, un élément peut s'ouvrir seul au-dessus du budget. La soirée 1 est la première soirée après le verdict VALIDÉ de cette v4. Les dates supposent une soirée par jour et une soirée 1 au **07/12** ; elles glissent d'autant si le verdict arrive plus tard.

| Élément | Voie | Durée | Fin, N = 2 (soirée) | Fin, N = 3 (soirée) |
|---|---|---|---|---|
| S6 | U | 145 | 1 | 1 |
| ST-22 (reprise) | D | 300 | 2 | 2 |
| S7 | A | 120 | 3 | 3 |
| ST-A1 | F | 384 | 4 | 4 |
| ST-05 | P | 239 | 6 | 6 |
| ST-33 | A | 334 | 8 | 6 |
| ST-06 | P | 334 | 10 | 8 |
| ST-34 | A | 334 | 12 | 9 |
| ST-35 | U | 239 | 13 | 9 |
| ST-07 | F | 239 | 14 | 12 |
| ST-36 | U | 289 | 15 | 11 |
| **ST-37** | A | 289 | **17** | **13** |
| ST-41 | F | 334 | 19 | 15 |
| ST-38 | A | 384 | 20 | 16 |
| ST-39 | A | 334 | 22 | 18 |
| **ST-42** | F | 334 | **23** | **18** |
| ST-43 (US-31) | A | 239 | 25 | 20 |
| ST-24 / ST-32 | D | — | 6 / 25 | 6 / 22 |

### Jalons

| Jalon | Fin de | N = 2 | N = 3 |
|---|---|---|---|
| Démo decision diff (« 3 violations », dépôts Rust) | ST-22 | soirée 2 (08/12) | soirée 2 (08/12) |
| Decision diff en CI | ST-24 | soirée 6 (12/12) | soirée 6 (12/12) |
| **J0 — piloter sa journée** (pile triée et scorée, geste courant, en CLI ; gestes des agents visibles, sans action du pilote) | ST-A1, ST-05, ST-06, ST-33 | soirée 10 (16/12) | soirée 8 (14/12) |
| **J1 — premier jalon utilisable : sa journée et les gestes de ses agents** (bande refaite : dépôt, pile juste, PWA, fenêtre Touch ID, go, exécuteur) | **ST-A1, ST-05, ST-06, ST-33, ST-34, S6, ST-35, ST-36, ST-37** | **soirée 17 (23/12)** | **soirée 13 (19/12)** |
| État réel des sessions, lancement, modèle par rôle | ST-38 | soirée 20 (26/12) | soirée 16 (22/12) |
| Ménage et cycle imposé | ST-39 | soirée 22 (28/12) | soirée 18 (24/12) |
| **V1** (mémoire complète) | ST-42 | **soirée 23 (29/12)** | **soirée 18 (24/12)** |
| Voir venir les limites | ST-43 | soirée 25 (31/12) | soirée 20 (26/12) |
| Decision diff complet | ST-32 | soirée 25 (31/12) | soirée 22 (28/12) |

Charge de J1 : 2 587 min de durée recalibrée, 24 points d'arbitrage. Charge de la V1 : 4 332 min, 37 points. La voie D tient sa place réservée sans attendre, sauf ST-27, qui attend ST-07 (arête v3). Les mesures étant reconstruites (fiabilité : `recalibration_measures.md`), ces soirées sont un ordre de grandeur jusqu'au recalibrage de J1 (G-5).

## Invariants C-TDD à vérifier post-implémentation

Table v3 inchangée pour les stories v3. Ajouts :

| Invariant / Property | Story | Vérification |
|---|---|---|
| INV-85 à 90, 154 · PROP-48, 49 | ST-A1 | Propriétés sur le graphe (diamants, boucles, ordre d'arrivée), `inconnu` dérivé |
| INV-10 (amendé), INV-159 | ST-A1 (check 7), ST-35 (`gui.rs`), ST-36 | Parité `GUI \ pilot_only ⊆ CLI ⊆ MCP` ; `pilot_only` invisible en CLI et MCP |
| INV-38 à 41, 153 · PROP-47 · INV-149 à 152 · PROP-46 | ST-06 | Flux d'éléments simulé et horloge ; matrice US-34 |
| INV-94 à 106, 111 à 115, 157, 158 · PROP-28, 29 · INV-117 (dépôt) | ST-33 | Formes, refus en signal, identité ; vrai dépôt git temporaire |
| INV-91 à 93, 107 à 110, 156 · PROP-25 à 27, 30 à 32 | ST-34 | Source simulée ; observateur PROP-2 sur `gh` |
| INV-166 | ST-35 | `Host`, `Origin`, `GET`, encadrement ; banc de repos |
| INV-116, 118, 120 · PROP-51, 52, 58 | ST-36 | Vecteurs WebAuthn, horloge simulée, verrouillage simulé |
| INV-117 (prise), INV-122 · PROP-37, 50 | ST-37 | Vrais processus ; arrêt brutal de l'enveloppe ; redémarrage |
| INV-124 à 127, 133, 136 à 139, 141, 161, 162, 165 · PROP-33, 35, 36 | ST-38 | Lanceur simulé, puis contrat de l'adaptateur Claude Code selon S7 |
| INV-128 à 132, 145 à 148, 163, 164 · PROP-38, 54, 57 | ST-39 | Inventaire simulé ; vrai dépôt (worktrees) ; projet Compose factice |
| INV-167 à 173, 177 | ST-41 | Cas 1 de la matrice ; portées disjointes |
| INV-174 à 176, 178 · PROP-59 à 62 | ST-42 | Permutation de l'ordre d'arrivée ; empreintes après squash |
| PROP-1, PROP-2 | rejoués par la conformance pour chaque action nouvelle ; PROP-2 sur `gh` (ST-34) et le lanceur (ST-38) | Mode réseau coupé ; observateur |
| Seuils de mutation | chaque story, zone lue dans `zones.toml` (Full par défaut) | `cargo mutants --in-diff`, `--jobs 1` par agent sur une même machine |

## Points à trancher (niveau plan)

PL-1 à PL-9 de la v3 restent pour leurs stories (PL-1 : la voie M passe après la V1 ; PL-3 : le relais reste un module de la CLI ; PL-9 : ST-22 reprend en premier). Ajouts, retenus par défaut :

| # | Question | Recommandation (retenue par défaut) |
|---|---|---|
| PL-10 | Place de la voie D pendant la V1 | Place réservée (règle 6), V1 prioritaire sur la place forte |
| PL-11 | A-7 : une fois ou story par story | Une fois, dans `ST-A1` (Q2) |
| PL-12 | ST-34 dans J1 | Oui : le go relit la version de l'objet à la forge (RG-25.10), et une pile périmée est la douleur de la bande (Q3) |

## Questions pour Quentin

**Q1 — Plafond : garder N = 2 ou passer à N = 3 ?**
- (a) N = 2, valeurs du 2026-11-06 : J1 soirée 17, V1 soirée 23.
- (b) N = 3, budget de 4,8 points inchangé : J1 soirée 13, V1 soirée 18. Justification mesurée : ST-03 et ST-04, menées avec le cycle autonome actuel, donnent `f` = 0,13, d'où N = 3 ; ST-01 et ST-02 (agents lancés à la main) tirent la moyenne vers N = 2.
- *Recommandation : (b).* Le budget de points, qui borne votre temps par soirée, ne change pas ; seul le travail machine avance en parallèle. Le recalibrage de J1 (G-5) confirme ou ramène à 2 sur des mesures propres.

**Q2 — Les dépendances nouvelles (A-7) : déclarées une fois dans `ST-A1`, ou chacune avec sa première story ?**
- (a) Une fois dans `ST-A1`, comme PL-6 en ST-01 : un seul amendement.
- (b) Story par story (note de l'archi) : quatre amendements à arbitrage fort.
- *Recommandation : (a).* Même effet, trois arbitrages forts de moins, et aucune voie gelée en cours de route.

**Q3 — Le jalon J1 attend-il le rapprochement à la forge (ST-34) ?**
- (a) Oui : J1 = pile juste, le go relit la version de l'objet à la forge.
- (b) Non : J1 sans ST-34, environ deux soirées plus tôt ; le go est refusé sur un geste dont l'objet est à la forge tant que ST-34 n'est pas fusionnée, et un geste fait ailleurs reste affiché.
- *Recommandation : (a).* Une pile qui montre des gestes déjà faits est la douleur que la bande refaite doit supprimer ; (b) livre plus tôt un outil dont vous apprendriez à vous méfier.

## Arbitrages de Quentin sur le plan v4 (2026-12-05)

- **Parallélisme : les 5 voies (F, P, A, U, D) actives en même temps.** Le plafond de voies en cycle passe à 5 ; le budget d'arbitrage par soirée reste mesuré et recalibré au jalon J1. Conséquence assumée : plus de points d'arbitrage par soirée, les questions des sessions partent en bloc.
- **Dépendances nouvelles (A-7) déclarées une seule fois dans ST-A1.** `sha2` (no_std, empreintes de contenu dans le socle, fraîcheur de la mémoire) et `p256` (vérification des signatures WebAuthn, natif seulement) sont de la même famille RustCrypto et `p256` dépend déjà de `sha2` : un seul arbre de dépendances.
- **J1 attend la réconciliation avec la forge (ST-34)** : oui.
- **Cryptographie post-quantique.** En V1, P-256 ne sert qu'à vérifier en temps réel une preuve de présence WebAuthn sur un défi à usage unique : rien à « récolter maintenant pour casser plus tard », et l'algorithme est imposé par l'authentificateur (Secure Enclave / passkeys : ES256). SHA-256 reste sûr face au quantique (marge 128 bits). **Le chiffrement de la synchronisation (enveloppe ST-18, relais ST-19, après V1) utilisera un échange de clés hybride post-quantique** (X25519 + ML-KEM-768) : c'est là que des données pourraient être interceptées puis déchiffrées plus tard. Crates à choisir au cycle de ST-18.
