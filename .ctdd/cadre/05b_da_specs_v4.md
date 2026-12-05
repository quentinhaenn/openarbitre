# Revue avocat du diable — specs v4 (module agents, US-19 à US-34, spec formelle)

- Date : 2026-12-05. Branche `cadre/agents-module-v4` (commit 8c61ca8).
- Objet : ce qui a été ajouté aujourd'hui à `01_story.md` (US-19, US-20, partie D, règles globales, arbitrages, priorités), à `02_specs.md` (SPEC-US-19 à 32 et 34, INV-85 à 152, PROP-25 à 46, CONFLIT-18 à 26, AMB-23 à 37, MANQUE-7 à 10, arbitrages sur la spec formelle) et au brouillon `formal/` (4 machines à états, graphe).
- Grille : la fiche de la bande (`bande-agents-2026-12-05.md`), §5 et §9. Chaque douleur doit devenir impossible **par construction** (RG-G11).
- Les six arbitrages de Quentin sur la spec formelle ne sont pas rediscutés. Quand ils sont cités ci-dessous, c'est pour une conséquence ou une contradiction qu'ils entraînent.

## Verdict

**BLOQUÉ.**

Le découpage est bon : socle, gestes, sessions, ressources, cycle. La traçabilité douleur → AC → RG est tenue. Mais le cœur de sécurité, « on autorise exactement ce qui a été montré, et seul le pilote autorise », n'est pas tenu par construction. L'autorisation peut être forgée par n'importe quel processus de la même machine. L'empreinte se contourne par le script qu'AC-22.5 impose. L'exécution n'a aucun verrou, donc une double exécution en production est possible. Le statut `inconnu`, ajouté par arbitrage, n'a été propagé dans aucune règle : un bloqueur `inconnu` débloque ses dépendants en silence. L'arbitrage 6 (« actions du pilote par l'interface seulement ») laisse aux agents des actions tout aussi sensibles, et rend la bande refaite impossible à livrer avant la voie M (PWA).

## Failles

### [BLOQUANT] F-1 : l'autorisation est une donnée que n'importe quel agent peut écrire
- **Où** : RG-25.2 et INV-117 (autorisation = `(g, empreinte, auteur = pilote, t, âge)`), arbitrage 6 (« par l'interface seulement »), RG-G11, RG-G12, fiche §5.
- **Problème** : l'empreinte est un condensé (sha256 dans la bande), pas une signature : tout le monde peut la calculer. Le champ `auteur = pilote` est déclaratif. Les sessions d'agent tournent sous le même utilisateur système que l'outil, et peuvent donc écrire dans la base SQLite locale, dans le journal de synchronisation ou sur le point d'accès local de l'interface. « Interface seulement » est une convention de surface. Ce n'est pas une construction.
- **Scénario** : une session en mode auto, bloquée sur un geste `production`, lance `sqlite3 ~/.local/share/arbitre/… "INSERT …"` ou rejoue la requête HTTP que la PWA enverrait. Elle obtient une autorisation valide, d'empreinte exacte, d'auteur « pilote », et exécute. Aucune règle de la spec n'est violée en apparence.
- **Correctif proposé** : une règle `RG-25.11` : une autorisation, un « fait », un choix d'option et toute action réservée au pilote portent une **preuve de présence du pilote**, que la machine qui exécute vérifie. Concrètement : une signature par une clé d'appareil gardée hors de portée des agents (trousseau du système, passkey/WebAuthn avec présence de l'utilisateur), sur `(id geste, empreinte, portée, version de l'objet, horodatage)`. L'exécutant refuse tout ce qui n'est pas signé. C'est aussi ce que MANQUE-6 avait réservé (« ajouter plus tard une signature par appareil »). Ici, elle est nécessaire dès la V1 du module agents. Choix du mécanisme : question Q2.

### [BLOQUANT] F-2 : le script imposé par AC-22.5 contourne l'empreinte, qui ne lie pas non plus le contexte d'exécution
- **Où** : RG-22.5 (commande > `L_max` → « remplacer par un script court »), RG-25.2 (`empreinte(commande, portée)`), RG-25.4 (toute session peut exécuter), douleur 17.
- **Problème** : (1) Le pilote autorise `./scripts/deploy-prod.sh`. L'empreinte couvre ce texte, pas le contenu du script. La session peut modifier le script après l'autorisation, et l'empreinte reste identique. (2) L'empreinte ne contient ni le répertoire de travail, ni le dépôt, ni la machine, ni la cible (contexte `kubectl`, projet cloud, variables d'environnement). La même commande, `gh pr merge --squash` ou `make deploy`, a des effets différents selon l'endroit où on la lance. Or RG-25.4 la rend exécutable par « toute session ».
- **Scénario** : une session de codeur reçoit un « go production » sur `./run.sh`, puis réécrit `run.sh` (ajout d'un `DROP`) avant de l'exécuter. Ou bien une session d'un autre chantier, dans un autre dépôt, reprend l'autorisation au titre de RG-25.4 et lance `make deploy` chez elle.
- **Correctif proposé** : `empreinte = H(commande, portée, répertoire de travail, identité du dépôt et HEAD, H(contenu) de tout fichier exécutable nommé dans la commande, cible déclarée)`. L'exécutant recalcule l'empreinte juste avant de lancer la commande, et refuse si elle a changé. RG-25.4 se limite aux sessions **du même chantier, sur la même machine**. Ajouter INV-117b : « contenu du script modifié après autorisation → caduque ». Ajouter à la matrice US-25 la ligne « script modifié après le go → refus ».

### [BLOQUANT] F-3 : exécution sans verrou, avec double exécution possible, et la douleur 11 reproduite
- **Où** : `geste.puml` (Autorisé → En exécution → Autorisé en cas d'échec), RG-25.4, RG-25.9 (`exécutions(g) ≤ 1`), AMB-29, arbitrage 4.
- **Problème** :
  - (a) Aucune prise exclusive n'est définie. Deux sessions peuvent passer Autorisé → En exécution en même temps, puisque RG-25.4 l'autorise à « toute session ». `≤ 1 exécution` (RG-25.9) n'est garanti que pour deux *réponses*, pas pour deux *exécutants*.
  - (b) `En exécution` ne sort que sur un rapport d'échec. Une session qui meurt ou reste bloquée (le cas exact de la douleur 11) ne rapporte rien. Le geste reste « en exécution » pour toujours, et aucune autre session ne peut le reprendre puisque la reprise exige l'état Autorisé.
  - (c) Avec AMB-29 (l'échec ne consomme pas l'autorisation), une commande de production qui a échoué à moitié (une migration partielle) peut être relancée sans limite, par n'importe quelle session, sans le pilote.
  - (d) Aucune transition « le pilote retire son autorisation ».
  - (e) « La machine qui exécute » (arbitrage 4, CONFLIT-24) suppose une seule machine de sessions, alors que B7 et la persona parlent d'un ordinateur pro et d'un ordinateur perso.
- **Scénario** : un go sur `gh pr merge`. La session A le prend et se bloque sur une demande de permission. Le geste est figé en `En exécution`, et la session B ne peut rien faire : c'est la douleur 11. Variante : A et B le prennent ensemble et la fusion est tentée deux fois. Pour un `deploy`, cela fait deux déploiements.
- **Correctif proposé** : un état `Pris(session, échéance)` avec un bail. La prise est atomique sur **une** machine désignée par geste (`machine_exécutante(g)`, fixée au dépôt du geste). Le bail expire si l'exécutant ne donne plus signe de vie → retour à `Autorisé`, et une autre session du même chantier peut le prendre. Un échec en production consomme l'autorisation (voir Q5). Ajouter une transition `Autorisé → Jouable : retirer (pilote)`. Ajouter les PROP « au plus une prise active par geste » et « exécutant muet au-delà du bail → reprenable ».

### [BLOQUANT] F-4 : le statut `inconnu` (arbitrage 1) n'est propagé nulle part, et un bloqueur inconnu cesse de bloquer
- **Où** : arbitrage 1 ; RG-19.1, glossaire (« Statut d'élément : actif, fait ou supprimé »), RG-19.3 (`bloqueurs_actifs = {b : statut(b) = actif}`), RG-19.4, RG-9.1 (`pile = {statut = actif}`), RG-6.2, `geste.puml` (aucun état Inconnu, mais une région « Fraîcheur » qui modélise la même chose), AC-20.3.
- **Problème** :
  - (a) Par RG-19.3, un bloqueur passé en `inconnu` n'est plus « actif ». Ses dépendants deviennent **jouables**. C'est exactement la fausse sécurité que la fiche §5 interdit.
  - (b) Par RG-9.1, un élément `inconnu` sort de la pile, alors qu'AC-20.3 et RG-23.6 exigent qu'il reste affiché, marqué non à jour.
  - (c) Le statut est un champ synchronisé en LWW. Le téléphone, qui ne joint pas la forge, écrirait `inconnu` pendant que l'ordinateur écrit `actif` : le statut oscille d'un appareil à l'autre.
  - (d) Aucune transition vers ou depuis `inconnu` (RG-6.2, INV-26, les quatre machines). Le pilote peut-il déclarer « fait » un élément inconnu ? On ne le sait pas.
  - (e) Deux mécanismes concurrents pour « source injoignable » : le statut `inconnu` et la région de fraîcheur, « non à jour ».
- **Scénario** : la forge tombe. La revue X passe `inconnu`. Le geste « déployer », bloqué par X, devient jouable, monte en tête, et le pilote l'autorise.
- **Correctif proposé** : `bloqueurs(e) = {b : b bloque e ∧ statut(b) ∈ {actif, inconnu}}`. Pile = `{actif, inconnu}`, avec une marque pour inconnu. Seul l'appareil qui lit la source peut écrire `inconnu`, ou bien `inconnu` est une valeur dérivée et non stockée (dans ce cas, il fusionne avec « non à jour », et la région de fraîcheur disparaît). Écrire les transitions `actif ↔ inconnu`, `inconnu → fait/supprimé` (par la source seule), et « pilote → fait : refusé tant qu'inconnu, sauf geste à la main ». Mettre à jour RG-19.1, RG-6.2, INV-25/26/38/85/87/88 et le glossaire.

### [BLOQUANT] F-5 : l'arbitrage 6 laisse aux canaux des agents des actions aussi sensibles que celles qu'il protège
- **Où** : arbitrage 6 (autoriser, approuver, déclarer fait, trancher) contre CONFLIT-26 (qui listait aussi « libérer une ressource, accord de rendu ») ; RG-28.3, RG-29.4 (« pilote seul »), arbitrage 5 (phases amendables), RG-24.4, RG-27.2, RG-30.1, RG-9.2 ; RG-20.2 (`objet clos → fait, auteur = source`) appliquée à la source « dépôt par CLI/MCP » (QD-2).
- **Problème** : restent accessibles par la CLI et le MCP, donc aux agents :
  - l'**accord de rendu** de travail non sauvegardé (RG-28.3, perte de données) ;
  - la **libération** d'une ressource tenue par une autre session (RG-29.4) ;
  - l'**amendement des phases** d'un chantier (arbitrage 5) : un agent retire « avocat du diable » et « plan » de son propre chantier, et US-32 (« par l'outil, pas par la bonne volonté de l'agent ») tombe ;
  - la **déclaration de rôle** (RG-30.1) : l'agent se donne le modèle cher ;
  - le **réordonnancement** de la pile et le **rattachement** de session.

  Plus grave : la source « dépôt CLI/MCP » est une source au sens de RG-20.2. Elle peut donc **clore son propre geste**, ce qui le passe en `fait` avec la source pour auteur. C'est un « fait » ou une réponse que l'agent se donne lui-même, et l'arbitrage 6 est contourné par le cycle de vie piloté par la source.
- **Scénario** : une session dépose une décision « a : fusionner / b : attendre », puis la clôt par la même CLI au motif « objet clos ». Le geste est `fait` et la session continue comme si le pilote avait tranché.
- **Correctif proposé** : une liste fermée `actions_pilote` dans la spec (RG-25.12) : autoriser, retirer une autorisation, approuver, déclarer fait, trancher, accord de rendu, libérer, amender les phases, valider une phase, déclarer un rôle, renvoyer, rattacher. Toutes exigent la preuve de F-1. Et pour les sources : « une source ne clôt que les objets dont l'état est lu dans un outil tiers (forge, CI) ; un geste déposé par CLI/MCP ne passe à `fait` que par une action du pilote ou par le rapprochement avec un outil tiers ». Ajouter la ligne de matrice « agent clôt sa propre décision → refus ».

### [BLOQUANT] F-6 : avec l'arbitrage 6, la bande refaite ne peut pas sortir avant la PWA, et la parité gelée des surfaces casse
- **Où** : arbitrage 6 ; « Priorités et parallélisme » (« une pile de gestes fiable » est urgente, « le téléphone vient après ») ; `04_plan.md` (l'interface graphique naît en ST-20 et ST-21 sur la voie M, après la synchronisation, le relais, la crypto et le spike S1-B) ; INV-10 (`GUI ⊆ CLI ⊆ MCP`), AC-3.1 (« toute action de l'interface graphique est disponible en ligne de commande »), AC-4.1 ; CONTRIBUTING « Frozen contract (ST-04) » (outillage de conformité et de parité gelé).
- **Problème** : (1) L'interface graphique est la seule surface qui a le droit d'autoriser. Elle n'existe qu'au bout de la voie M. Tant qu'elle n'existe pas, aucun go, aucun « fait », aucun choix n'est possible : la bande refaite n'a pas de surface d'action, et la priorité n° 2 dépend de tout le chantier « téléphone » placé après. (2) Des actions présentes dans l'interface graphique mais absentes de la CLI violent INV-10 et AC-3.1, ainsi que le test de parité générique prévu (`gui.rs`, F-27 du plan), qui fait partie du contrat gelé. Il faut un amendement du socle, et la spec ne le dit pas.
- **Scénario** : la story US-21 est livrée. Les gestes s'affichent dans `arbitre plan`, mais le pilote ne peut rien autoriser sans revenir au terminal de Claude Code. On retrouve la douleur 16, avec un outil de plus.
- **Correctif proposé** : (a) Écrire l'exception dans INV-10 et AC-3.1 (« sauf `actions_pilote` ») et la marquer « amendement du socle ». (b) Définir quelle « interface » existe en V1 avant la PWA (voir Q3). La preuve de présence de F-1 rend une surface locale minimale aussi sûre qu'une PWA.

### [MAJEUR] F-7 : le geste n'a pas d'objet typé, donc le rapprochement, la purge et l'approbation par version ne sont pas réalisables
- **Où** : RG-23.1 (`fait_selon_outil(g)`), RG-23.3 (`g référençant o`, `objet_principal(g)`), RG-25.5 (`approuver(o, version_relue)`), RG-22.4 (contenu limité, sans champ d'objet), RG-21.3 (le dépôt et l'objet seulement dans l'intitulé, en texte libre) ; douleurs 6, 7, 13.
- **Problème** : pour savoir qu'un geste est fait côté forge, il faut savoir **quel objet** il vise (sorte, localisateur, version lue). La forme du geste ne porte rien de tel : l'objet n'apparaît que dans l'intitulé libre et dans la commande. « Référençant o » obligerait à analyser des commandes shell. RG-23.1, RG-23.3 et RG-25.5 ne peuvent pas être tenues par construction, ni testées en propriété.
- **Scénario** : le geste « fusionner la revue des tarifs » est déposé avec `gh pr merge 36`. La PR 36 est fusionnée dans la nuit. Le rapprochement ne sait pas que le geste porte sur la PR 36, et le geste revient en tête le matin : douleur 6 et douleur 7.
- **Correctif proposé** : un champ obligatoire `objets(g) = [(sorte ∈ {revue, run, secret, ressource, …}, localisateur, version_vue)]`, avec un objet principal. Un geste « vérifiable » est un geste dont l'objet principal a une sorte lisible par une source. RG-23.3 et RG-25.5 se réécrivent sur ce champ, qui est aussi la base de l'empreinte de F-2 (version de l'objet).

### [MAJEUR] F-8 : l'ordre proposé par score (arbitrage 3) n'a ni règle, ni entrées définies, ni stabilité
- **Où** : arbitrage 3 ; RG-9.1 et RG-9.2 (rang total, déplacement local) ; CONFLIT-19 (« débloque jamais utilisé pour reclasser », contraire à l'arbitrage) ; RG-34.1 (courant = premier jouable « dans l'ordre de la pile ») ; RG-34.4 (tout changement du geste courant est annoncé) ; BL-1.
- **Problème** : aucune RG ni aucun INV ne traduit l'arbitrage. Il manque : (a) les entrées, puisque « priorité » et « temps disponible » ne sont des champs ni de l'élément ni du planning (on a seulement le rang, l'urgence, la durée et l'échéance) ; (b) **quand** le score agit sur le rang ; (c) l'explicabilité (« détail du score affiché ») ; (d) le départage des égalités. Le score dépend de valeurs qui bougent sans cesse (temps disponible, débloque). S'il réordonne la pile, RG-34.4 annonce un saut de file à chaque mouvement, et c'est la douleur 1 qui revient. S'il ne la réordonne jamais, il reste une colonne décorative.
- **Scénario** : à 14 h, le temps disponible baisse et le score fait passer un petit geste devant. Le geste courant change, une annonce part. À 14 h 05, un geste est fait, débloque change, nouvelle annonce. Le pilote reçoit dix annonces par heure.
- **Correctif proposé** : écrire RG-9.6 « Ordre proposé ». `score(e) = Σ wᵢ·fᵢ(e)` avec des fᵢ définies sur des champs existants, des poids dans les réglages, un détail `(fᵢ, wᵢ, contribution)` exposé sur toutes les surfaces, et un départage par id. Le score fixe **seulement** le rang d'insertion d'un nouvel élément, et s'applique au reste sur une action explicite « appliquer la proposition ». Un élément déplacé à la main n'est jamais reclassé par le score. INV : « hors insertion et hors application explicite, le score ne change aucun rang ». Clore CONFLIT-19 dans ce sens (voir Q4).

### [MAJEUR] F-9 : `partie_de` et `remplace` sont décidés mais sans aucune règle, et leurs interactions avec `bloque` sont indéfinies
- **Où** : arbitrage 2 ; `graphe.puml` ; RG-19.3 à RG-19.5 (`bloque` seule) ; MANQUE-8 (toujours « propositions ») ; INV-91 ; AMB-23.
- **Problème** :
  - (a) Aucun RG, INV ni PROP pour `partie_de` ou `remplace`.
  - (b) **Boucles entre sortes** : `C partie_de P` et `P bloque C` ne forment pas une boucle de `bloque`, donc RG-19.5 ne voit rien. Pourtant le parent attend ses enfants (il « ne se ferme pas seul ») pendant que l'enfant attend le parent : c'est un interblocage silencieux.
  - (c) **Arbre cassé par la synchro** : deux appareils posent `C partie_de P1` et `C partie_de P2`. La fusion LWW par arête garde les deux, d'où deux parents ou une boucle de `partie_de`. La règle « acceptée et signalée » n'existe que pour `bloque`.
  - (d) `remplace` : « l'ancien sort de la pile » sans statut défini. S'il reste `actif`, il bloque encore ses cibles en étant invisible. S'il n'est plus actif, ses cibles deviennent jouables alors que le nouveau élément ne les bloque pas : les arêtes entrantes et sortantes ne sont pas reportées. Les chaînes `A remplace B remplace C` et la suppression de A (B revient-il ?) ne sont pas définies.
  - (e) La note du graphe donne « geste rouvert » comme cas d'usage de `remplace`, alors que CONFLIT-21 rouvre le même élément (`fait → actif`). Un nouvel élément de même `(source, objet)` violerait INV-91.
  - (f) Une source qui réaffirme ses arêtes (les `blockedBy` de Claude Code) écrase à chaque lecture une arête supprimée par le pilote (RG-20.2, « champs repris »). Et aucune action ne permet de supprimer une arête pour sortir d'une boucle.
- **Scénario** : un chantier « migration » est parent de trois gestes. Le pilote pose « migration bloque geste 1 » pour marquer un préalable. Rien n'est jouable, rien n'est signalé.
- **Correctif proposé** : RG-19.7 `partie_de` : forêt, aucune incidence sur `jouable` ; « parent fait » est une question au dernier enfant fait ; acyclicité **sur l'union** `bloque ∪ partie_de` (une arête `bloque` d'un ancêtre vers un descendant est refusée localement, signalée si elle vient d'une fusion). RG-19.8 `remplace` : l'ancien passe `supprimé` (auteur = remplacement, récupérable), ses arêtes `bloque` sont reportées sur le nouveau, `remplace` est acyclique, et supprimer le nouveau ne ressuscite pas l'ancien. RG-19.9 : une arête supprimée par l'utilisateur l'emporte sur la réaffirmation par une source (marque « retirée par le pilote »). Ajouter une action « retirer une arête ». Retirer « geste rouvert » de la note de `remplace`. Si aucune story V1 ne consomme `partie_de`, l'écrire comme « structure seule, sans effet » pour qu'elle ne coûte rien.

### [MAJEUR] F-10 : la machine des sessions n'a pas de notion de fraîcheur, et ses états d'attente sont des culs-de-sac
- **Où** : RG-26.1 (`état = f(dernier rapport)`, sans âge), `session.puml`, douleur 9.
- **Problème** :
  - (a) Un rapport « active » vieux de trois heures affiche toujours « active ». C'est la douleur 9 (« occupée » à tort), simplement déplacée.
  - (b) Depuis `Attente de permission`, `Attente du pilote`, `Attente de limite` et `Inactive`, il n'existe aucune transition vers `Inconnu`, `Arrêtée` ou `Introuvable`. Une session tuée pendant une demande de permission reste affichée « en attente de permission » pour toujours.
  - (c) L'état est lu (RG-26.1) : un rapport peut donc sauter de `Perm` à `Inactive`. La machine dessine des transitions que l'outil ne respecte pas, et ce qui arrive sur une transition non dessinée n'est pas défini.
  - (d) `Introuvable → [*]` efface la session, et ses gestes deviennent orphelins sans alerte possible (contraire à RG-21.8).
  - (e) Pas de transition `Introuvable → Reprise` par rattachement manuel (RG-27.2).
  - (f) `Attente du pilote` est **déduit** des gestes déposés, contrairement à RG-26.1.
- **Correctif proposé** : `état(s) = f(dernier rapport)` si `âge(rapport) ≤ A_session`, sinon `inconnu`. Et l'état est **une fonction du rapport, pas une machine** : toute valeur rapportée est acceptée, et le diagramme ne montre que les transitions produites par l'outil lui-même (bascule, attente de limite, reprise). Supprimer `Introuvable → [*]` (conservée tant qu'un geste la référence). Ajouter le rattachement manuel. Séparer l'état rapporté de « a des gestes en attente » (valeur dérivée).

### [MAJEUR] F-11 : « par construction » pour US-29 à US-32 suppose qu'OpenArbitre lance et contrôle les sessions, ce que la spec ne dit pas (et qui revient à dépendre de Claude Code)
- **Où** : RG-29.1 (une copie de travail par session), RG-30.2 (la session *reçoit* son modèle), RG-31.3 (bascule de modèle, mise en attente et reprise automatique), RG-32.2 et AMB-35 (refus au démarrage), RG-25.6 (réponse *transmise* à la session), RG-21.2 et INV-95 (complet sans Claude Code), MANQUE-10.
- **Problème** : chacune de ces règles exige que l'outil soit **sur le chemin** de la session : il la lance, lui donne son modèle et sa copie de travail, peut la suspendre et lui envoyer un message. Un adaptateur qui lit un état (le modèle de la bande, `kanban.py`) ne peut que **constater et signaler**. Changer de modèle en cours de session, reprendre une session et injecter une réponse sont des capacités propres à chaque outil d'exécution. Aujourd'hui, en pratique, seul Claude Code les offre. Avec la seconde source (dépôt CLI/MCP, QD-2), l'état des sessions est toujours `inconnu` et aucun canal ne permet de répondre : AC-21.2 est tenue sur le papier, mais US-25 et US-26 sont vides sans Claude Code.
- **Scénario** : une session lancée à la main avec un autre modèle. RG-30.2 est violée, et RG-30.3 ne fait que la signaler. La règle n'est pas tenue par construction, elle est surveillée. De même, une session Claude Code qui écrit du code avant le plan validé n'est arrêtée par rien : OpenArbitre n'est ni dans la boucle d'outils de la session, ni dans `git commit`.
- **Correctif proposé** : écrire l'hypothèse de contrôle (Q1). Classer chaque règle en **tenue** (l'outil est sur le chemin) ou **surveillée** (constat et signalement), selon le niveau de contrôle de l'outil d'exécution. Définir un contrat d'outil d'exécution à capacités déclarées (`lire_état`, `envoyer_réponse`, `lancer(rôle, copie)`, `changer_modèle`, `suspendre`). Une règle qui exige une capacité absente devient « surveillée » pour cet outil, et le pilote le voit. Définir le canal retour de RG-25.6 pour la source CLI/MCP (lecture de la réponse par l'agent).

### [MAJEUR] F-12 : la forme « à autoriser » laisse passer, par construction, ce que la douleur 10 veut écarter
- **Où** : RG-24.2 (`à autoriser ⇒ approbation engageante`), RG-24.1, RG-22.1 (portées brouillon et préproduction), AMB-30.
- **Problème** : tout geste « go » reçoit d'office la catégorie « approbation engageante » et passe le filtre de RG-24.1. Une session prudente qui veut renvoyer au pilote une requête SQL, la fermeture d'une PR ou un rebase n'a qu'à l'emballer en « go » : c'est la douleur 10, entièrement préservée. Un go de portée `brouillon` est par définition quelque chose qu'un agent peut faire seul.
- **Correctif proposé** : `à autoriser ⇒ portée ∈ {fusion, production}`, ou une commande qui figure dans une liste d'opérations engageantes déclarée par le pilote (paramétrable, comme les règles de « récupérable »). Les portées `brouillon` et `préproduction` sont refusées et rendues à un agent, sauf si elles figurent dans cette liste. Ajouter la ligne de matrice « go brouillon “fermer la PR” → refusé, rendu à un agent ».

### [MAJEUR] F-13 : `A_max = 30 s` rend impossible l'autorisation depuis le téléphone (AC-25.7), et l'horloge de référence n'est pas définie
- **Où** : RG-25.10 et RG-23.5 (`A_max = 30 s` proposé), PROP-5 (propagation ≤ 60 s), AC-25.7, RG-25.3 (≥ 30 s depuis la dernière modification), RG-23.1 (rapprochement avant *tout* affichage).
- **Problème** : la lecture vue sur le téléphone a l'âge de la lecture faite sur la machine, plus le délai de synchro, qui peut aller jusqu'à 60 s. Dès que la synchro dépasse 30 s, toute autorisation depuis le téléphone est refusée. De plus, `âge` et « 30 s depuis la modification » sont mesurés sur l'horloge de quel appareil ? Les horloges des appareils dérivent, et la HLC ordonne sans mesurer de durée. Enfin, rapprocher chaque geste avec la forge en moins de 30 s avant chaque affichage (la bande rafraîchit toutes les secondes) épuise les quotas de l'API de la forge.
- **Correctif proposé** : les deux contrôles de durée se font **sur la machine exécutante, à l'exécution**, avec son horloge : l'autorisation signée (F-1) porte la version de l'objet et l'empreinte, et l'exécutant vérifie qu'elles sont toujours courantes. L'âge affiché sur le téléphone devient une information, plus un motif de refus. Séparer `A_affichage` (local) et `A_rapprochement` (par source, avec un budget d'appels).

### [MAJEUR] F-14 : ressources, l'attribution n'est pas définie et la règle par défaut ne rend presque rien
- **Où** : RG-28.1 (« toute ressource créée par une session de c est rattachée à c »), RG-28.2 (défaut copie = `rien de non poussé ∧ branche fusionnée`), B3.
- **Problème** : (a) Les images, les volumes, les caches de construction et les couches Docker ne portent aucune trace de la session qui les a créés, et les caches sont partagés. Sans mécanisme d'attribution (labels posés au lancement, préfixe de projet compose, répertoire par chantier), RG-28.1 n'est pas testable sur une vraie machine, et tout tombe en « orpheline », jamais rendu (RG-28.4). (b) Avec une fusion par squash (le cas des dépôts du pilote), la branche n'est jamais ancêtre de `main` : « branche fusionnée » au sens git est toujours faux. Aucune copie n'est rendue d'office, tout part dans la question, et B3 n'est pas résolu. (c) « Rendre » une session arrêtée supprime sa conversation, seule trace d'une reprise (US-27), sans qu'elle soit traitée comme une « donnée non exportée » (AC-28.3).
- **Correctif proposé** : écrire RG-28.0 « attribution » : une ressource est rattachée à un chantier seulement par un marqueur posé à sa création (label, nom, chemin), sinon elle est orpheline. Règle par défaut pour une copie : « l'objet de revue associé est fusionné selon la forge » (F-7), pas l'ascendance git. Classer la conversation d'une session comme non sauvegardée tant qu'elle n'est pas archivée.

### [MAJEUR] F-15 : la machine du chantier est figée sur six phases, alors que l'arbitrage 5 les rend amendables
- **Où** : `chantier.puml`, RG-32.1 à RG-32.5, arbitrage 5, RG-32.3.
- **Problème** :
  - (a) `EnCours → Terminé : fusion (Revue validée)` : un chantier sans phase « Revue » ne termine jamais.
  - (b) Amender les phases en cours de route n'a pas de sémantique : insérer une phase *avant* la phase courante, supprimer une phase déjà validée.
  - (c) Quand `exige_pilote(p)` est faux, qui valide ? Par défaut, l'agent, ce qui revient à une autovalidation.
  - (d) Une fusion faite hors de l'outil avant la revue (l'agent fusionne lui-même) n'a pas d'état.
  - (e) `V → C : pilote renvoie (b)` reste dans la même phase, alors que RG-32.3 (b) renvoie « à une phase antérieure ».
  - (f) Ni `Dormant → Terminé` (fusion pendant la dormance), ni `Abandonné → En cours`.
- **Correctif proposé** : terminer quand la dernière phase de la liste courante est validée et que l'objet principal est fusionné. Amender une phase = action du pilote (F-5). Insérer avant la courante ferme la courante (comme RG-32.5). Supprimer une phase validée la garde dans l'historique. `exige_pilote` vaut vrai par défaut. Fusion externe avant la dernière phase → alerte « cycle contourné », chantier `Terminé (hors cycle)`. Aligner l'option (b) de RG-32.3 sur le diagramme.

### [MAJEUR] F-16 : le périmètre V1 dépasse les priorités déclarées
- **Où** : « Priorités et parallélisme » (urgent : priorisation, bande fiable, état réel des sessions, ménage) ; SPEC-US-30, 31, 32 ; RG-30.5 (BYOK), RG-31.1 (estimation d'échéance), PROP-42 à 45.
- **Problème** : environ 25 % des nouvelles règles (US-30 à US-32 : rôles, BYOK, limites, estimation, cycle imposé) servent des besoins que Quentin n'a pas classés comme urgents, et dépendent de F-11 (contrôle des sessions), qui n'est pas défini. Les spécifier au même niveau de détail que US-21 à US-27 fige des choix (états `Attente de limite`, replis ordonnés) avant la première mesure en usage réel.
- **Correctif proposé** : tracer une ligne V1 explicite, US-19 à US-27, US-34 et US-28 (voir Q6). Passer US-29 à US-32 en `[ÉBAUCHE]`, avec leurs RG gardées mais sans INV ni PROP numérotés, pour ne pas les compter dans la synthèse C-TDD.

### [MINEUR] F-17 : les arbitrages ne sont pas reportés dans le corps de la spec
- Le glossaire (« Statut d'élément ») et RG-19.1 donnent trois statuts. `spec-formelle.md` dit encore « le statut du socle reste actif / fait / supprimé ».
- CONFLIT-19, 23, 25 et 26 sont encore « À trancher par Quentin ». La résolution proposée pour CONFLIT-19 contredit l'arbitrage 3.
- MANQUE-8 parle encore de « propositions ». RG-32.1 garde la liste d'US-32 par défaut au lieu du « cycle du dépôt ».
- MANQUE-9 et la ligne US-33 disent « en attente de la reformulation de QD-5 », alors que QD-5 est répondu dans `01_story.md`. US-33 est spécifiable dès maintenant, comme source externe.
- **Correctif** : une passe de report, chaque CONFLIT marqué « tranché le 2026-12-05, arbitrage n ».

### [MINEUR] F-18 : des règles classées `@Invariant` sont en réalité des propriétés à état, ou ne sont pas décidables
- RG-28.2 (état git au moment du rendu), RG-29.2 (`∀ t`, concurrence), RG-31.3 (limites et horloge), RG-25.4 et INV-119 (consommation) exigent un simulateur : ce sont des `@Property`.
- RG-21.3 (« nomme le dépôt et l'objet ») et RG-24.1 (véracité, AMB-30) ne sont pas décidables par une machine. Ne garder en invariant que la partie vérifiable (« non réduit à `#\d+` », catégorie présente et cohérente) et classer le reste en revue.
- Le compilateur C-TDD tire de ce classement le harnais à construire : une erreur ici fait écrire au squelette des tests sans état pour des règles qui en ont un.

### [MINEUR] F-19 : des doublons apparaissent après une reprise ou sur plusieurs appareils, et des pertes silencieuses à la source
- RG-21.5 : l'identifiant déterministe « par session et point » change quand la session est reprise sous un nouvel id (RG-27.2), et rejouer le compte rendu crée des doublons. Le clé doit reposer sur `(chantier, point)`.
- RG-23.2 : chaque appareil ouvre sa question « déjà fait ? », ce qui fait N questions après la synchro. Il faut l'équivalent d'AMB-22.
- `geste.puml`, `Refusé → rendu à la session` : pour une source asynchrone (lecture des fichiers de tâches), il n'y a aucun canal retour. Le geste refusé disparaît, contrairement à RG-G7. Le garder visible en alerte « refusé : raison ».

### [MINEUR] F-20 : divers sur la machine du geste et la vue de traitement
- `RenduAgent` est dessiné hors d'`Actif`, alors que CONFLIT-22 veut un geste qui reste `actif` avec destinataire = agent. C'est en plus un état sans sortie : avec l'arbitrage 6, l'agent ne peut pas le déclarer fait, donc il ne se ferme jamais, et ses cibles `bloque` restent bloquées.
- Décision tranchée alors que la session est introuvable : le geste est `fait`, mais la réponse n'est délivrée à personne. Garder « réponse non délivrée » en alerte.
- RG-34.2 : une question épinglée sans réponse, par exemple « déjà fait ? », masque indéfiniment une décision urgente (RENVOI-6). Prévoir au moins que l'urgence passe devant, en l'annonçant (RG-34.4).

## Axes sans faille détectée
- **Traçabilité** : chaque douleur et chaque AC a une RG, et chaque RG un INV ou une PROP. Seules les arêtes de l'arbitrage 2 et le score de l'arbitrage 3 n'ont pas de règle (F-8, F-9).
- **Indépendance des modules** : élément et relations au socle, CONFLIT-18 bien repéré pour l'architecture.
- **Caractères de contrôle et https** : CONFLIT-20 (commande jamais retouchée) est correct.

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
