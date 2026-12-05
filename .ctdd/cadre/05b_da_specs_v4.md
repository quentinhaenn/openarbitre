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

## Revue itération 2

Avocat du diable, 2026-12-05, sur le commit `dc47669`. Relu : la résolution ci-dessus, `02_specs.md` (modèle de contrôle, SPEC-US-19 à 34, RG-3.1, RG-4.1, RG-9.6, RG-9.7, conflits, ambiguïtés, synthèse), les AC amendés de `01_story.md`, `formal/*.puml` et `spec-formelle.md`. Les arbitrages (OpenArbitre lance les sessions et exécute les commandes autorisées, fenêtre sur le modèle de `sudo`, PWA locale, score, échec consommant sur cible critique, V1 élargie, un worktree par session) ne sont pas rediscutés. Les failles ci-dessous montrent des conséquences de ces arbitrages ou des trous dans leur report.

### Verdict

**BLOQUÉ**, avec un chemin court.

La révision est sérieuse : F-4, F-7 à F-10, F-13, F-16, F-19 et F-20 sont réglés par construction. Trois trous restent sur le cœur RG-G12 :
- **N-1** : la vérification par la machine exécutante repose sur des ancres de confiance (authentificateurs enrôlés, clés de fenêtre, nonces vus) rangées là où une session non restreinte peut écrire. Pendant que la fenêtre est ouverte, une session peut aussi piloter l'interface. AC-25.9 promet qu'« un agent de la même machine ne peut pas en fabriquer une ». Ce n'est vrai qu'avec `restreindre`, une capacité que la spec ne définit pas et rend facultative.
- **N-2** : l'exécuteur détient des identifiants que la session n'a pas. Il lance du code que la session contrôle et que l'empreinte ne couvre pas : fichiers ignorés, configuration git, `PATH`, copie de travail encore modifiable.
- **N-3** : l'outil d'exécution est rangé parmi les « sources qui lisent ». Un agent clôt donc son propre geste en fermant sa tâche, ce qui est F-5 par un autre chemin.

Chacun se corrige en une règle (voir les correctifs). La V1 reste faisable, à condition de couper ce qu'elle ne peut pas exercer (voir « Sur-spécification »).

### Statut des failles de l'itération 1

| F | Statut | Raison |
|---|---|---|
| F-1 | PARTIEL | Hors fenêtre, rien ne se forge par l'interface. Mais sans `restreindre`, la session peut écrire les ancres de confiance, ou automatiser l'interface pendant la fenêtre (N-1). |
| F-2 | PARTIEL | La réécriture d'un script suivi est réglée (copie propre, HEAD dans l'empreinte). Restent les fichiers ignorés (`.env`, `node_modules`), la config et les hooks git dans le répertoire commun, le `PATH`, et la course entre le recalcul et la lecture du script dans une copie partagée (N-2, N-11). |
| F-3 | PARTIEL | Bail, prise atomique et retrait sont écrits. Mais le bail suit la vie de l'exécuteur, pas celle de la commande : un processus orphelin donne une double exécution, et une commande bloquée garde le bail pour toujours, sans retrait possible (N-4). |
| F-4 | RÉSOLU | `inconnu` est dérivé, bloque et reste dans la pile ; la région de fraîcheur est supprimée. Il reste une imprécision sur un échec local face à une date synchronisée (N-18). |
| F-5 | PARTIEL | La liste fermée et RG-20.7 sont bonnes. Mais RG-20.2 range l'outil d'exécution parmi les sources qui clôturent, et son état est écrit par l'agent (N-3). |
| F-6 | RÉSOLU | PWA locale arbitrée, amendement du socle écrit dans RG-3.1, RG-4.1, AC-3.1, AC-4.1 et CONFLIT-27. Le test de parité gelé reste à amender par le Planner. |
| F-7 | RÉSOLU | `objets(g)` est typé, avec un objet principal ; RG-23.x et RG-25.5 sont réécrites dessus. |
| F-8 | RÉSOLU | RG-9.6 et RG-9.7 sont stables face aux variations. Les rafales viennent maintenant des insertions (N-10). |
| F-9 | RÉSOLU | `parent` est un champ, `remplace` a ses règles, l'arête retirée l'emporte. La règle de fusion de la marque « retirée » manque (N-18). |
| F-10 | RÉSOLU | L'état est une fonction du rapport, avec `A_session` ; une session introuvable est conservée tant qu'on la référence. |
| F-11 | RÉSOLU | Lanceur à capacités déclarées, règles tenues ou surveillées. La capacité `restreindre` n'est pas définie (N-1). |
| F-12 | PARTIEL | Brouillon et préproduction sont filtrés. Mais la portée est déclarée par la session : un « fermer la PR » déclaré `fusion` passe, et cette limite n'est pas listée (N-15). |
| F-13 | RÉSOLU | Les contrôles se font à l'acceptation, sur l'horloge de la machine exécutante ; `A_max` est supprimé. |
| F-14 | PARTIEL | Le marqueur et la fusion squash sont pris en compte. Mais « aucun commit absent de la branche distante » échoue quand la forge supprime la branche après fusion (N-9). |
| F-15 | PARTIEL | Les phases et l'amendement sont bien définis. RG-32.2(b) contredit la matrice US-32, ligne 5 (N-8). Le cycle par défaut est lu dans un fichier que l'agent modifie (N-6). |
| F-16 | RÉSOLU | Ligne V1 tracée. Le dernier arbitrage (RG-29.1 en V1) n'est pas reporté (N-12). |
| F-17 | PARTIEL | Le report est fait pour l'itération 1, pas pour les arbitrages de l'itération 2 (N-12). |
| F-18 | RÉSOLU | Reclassements faits. Il reste quelques règles à état classées `@Invariant` (N-13). |
| F-19 | RÉSOLU | Clé `(chantier, point)`, une seule question, refus visible. L'identité d'un « point » reste à définir (N-13). |
| F-20 | RÉSOLU | Le geste renvoyé est dans `Actif` et se ferme ; « réponse non délivrée » est en alerte ; un urgent n'est jamais masqué. |

### Failles nouvelles

#### [BLOQUANT] N-1 : la machine exécutante vérifie contre des données que la session peut écrire, et la fenêtre ouverte se pilote par automatisation
- **Où** : RG-25.13 (« enrôler… », « nonce jamais vu »), RG-25.14 (« Sans la capacité → RG-25.13 tient toujours »), RG-25.11 (clé de fenêtre engendrée par l'interface), RG-26.5 (`restreindre` cité, jamais défini), AC-25.9 (« un agent de la même machine ne peut pas en fabriquer une »).
- **Problème** :
  - (a) Pour vérifier, la machine exécutante lit la liste des authentificateurs enrôlés, la clé publique des fenêtres ouvertes et les nonces vus. Si ces données sont dans le stockage d'OpenArbitre, une session non restreinte y ajoute **sa propre clé**, puis signe ce qu'elle veut. La règle d'enrôlement de RG-25.13 ne protège que le *chemin* d'enrôlement, pas la table. Effacer la liste rouvre aussi le chemin « premier authentificateur », et une « présence physique » n'est pas vérifiable.
  - (b) Même problème pour le binaire `arbitre` et les fichiers de la PWA : avec une installation par `cargo install`, ils sont dans `~/.cargo/bin`, que l'utilisateur peut écrire. Il en va de même pour le cache du service worker dans le profil du navigateur. Un JavaScript modifié affiche une commande et en signe une autre.
  - (c) Fenêtre ouverte, une session qui hérite des droits d'automatisation du terminal (Accessibilité, Apple Events : cas courant chez un développeur) clique sur « go » dans le navigateur, ou exécute du JavaScript dans l'origine de la PWA (`do JavaScript`). Elle s'autorise ainsi pendant 15 min tout go non critique, fusions et production non critique comprises.
  - (d) Une clé de fenêtre gardée en IndexedDB pour survivre à un rechargement est un fichier du profil, donc copiable.
  - (e) Une clé publique d'authentificateur logiciel (authentificateur virtuel du navigateur, passkey sans biométrie) déclare elle-même son drapeau « vérification de l'utilisateur ». La biométrie n'est réelle que si l'enrôlement est sain.
- **Scénario** : la session est lancée sans `restreindre` (la spec le permet et se contente de l'afficher). Elle insère une ligne dans la table des authentificateurs, ouvre sa propre fenêtre et signe un go de production non critique. RG-25.13 voit une signature valide.
- **Correctif** :
  - Écrire que **sans `restreindre`, RG-25.11 à RG-25.13 sont surveillées, pas tenues**. Retirer la phrase de RG-25.14 et corriger AC-25.9 en conséquence.
  - Définir `restreindre` par une liste vérifiable : pas d'écriture hors de la copie de travail ; pas de lecture du stockage, des clés, des identifiants ni du profil du navigateur ; pas d'Apple Events ni d'Accessibilité ; pas d'écriture du binaire, des fichiers de l'interface ou des répertoires du `PATH`.
  - Placer les ancres de confiance hors du stockage synchronisé : authentificateurs enrôlés au trousseau, avec un accès limité au binaire signé ; clés de fenêtre et nonces **en mémoire seulement**, avec des nonces émis par la machine exécutante et à usage unique. RG-27.1 est déjà cohérent avec ce choix.
  - Voir Q1 (sandbox obligatoire en V1).

#### [BLOQUANT] N-2 : l'exécuteur lance, avec ses propres identifiants, du code que la session contrôle et que l'empreinte ne fixe pas
- **Où** : RG-25.2 (copie propre, « contenu de tout script fixé par la révision », exécutable hors du dépôt), RG-25.4, RG-25.14 (la session n'a pas les identifiants), `securite.puml` (« exécute dans la copie de travail de la session »).
- **Problème** : l'arbitrage fait de l'exécuteur le seul détenteur des identifiants de fusion et de production. Toute entrée que la session contrôle devient donc une **élévation de privilège**.
  - (a) « Copie propre » ne regarde pas les fichiers **ignorés** : `.env` (qui désigne la cible réelle), `node_modules`, `target/`, `.venv` sont du code ou de la configuration exécutés par `npm run`, `make` ou `cargo run`.
  - (b) La configuration git et les hooks d'un worktree vivent dans le répertoire commun, que la session doit pouvoir écrire pour valider ses commits. Un `core.hooksPath` ou un `core.sshCommand` y est donc posable, et un `git push` de l'exécuteur lance du code de la session.
  - (c) `gh`, `kubectl` et `make` sont résolus par le `PATH`. Ce sont des fichiers que l'empreinte ne couvre pas.
  - (d) L'exécuteur lance dans la copie **vivante** de la session : entre le recalcul de l'empreinte et la lecture du script (bash lit un script au fil de l'exécution), la session peut encore l'écrire.
  - (e) Le pilote signe `./scripts/deploy.sh` à la révision X sans voir le contenu du script, que la session a écrit. « On autorise ce qui a été montré » n'est vrai que pour la ligne de commande.
- **Scénario** : go de production sur `make deploy`, puis la session modifie `.env` (ignoré, donc copie propre) pour viser une autre base. L'exécuteur, avec les identifiants de production, déploie sur cette base.
- **Correctif** :
  - L'exécuteur lance depuis **sa propre extraction** de la révision signée, dans un répertoire que les sessions ne peuvent pas écrire, avec un environnement assaini : `PATH` fixe, chemins absolus des exécutables et leur condensé dans l'empreinte, hooks désactivés, config git du dépôt ignorée pour les clés sensibles, aucun fichier ignoré.
  - Pour un script du dépôt, afficher et signer son **écart avec la branche protégée** ; en production, exiger que le script soit identique à celui de la branche protégée.
  - Cette extraction propre à l'exécuteur règle aussi N-11.

#### [BLOQUANT] N-3 : l'outil d'exécution est une « source qui lit », donc un agent clôt son propre geste en fermant sa tâche
- **Où** : RG-20.2 (« … agenda, **outil d'exécution** » parmi les sources qui lisent ; « objet clos → fait, auteur = source »), RG-20.7 (c), `geste.puml` (« source dépose (CLI/MCP, outil d'exécution) »).
- **Problème** : l'état lu dans l'outil d'exécution (les tâches de Claude Code, par exemple) est **écrit par l'agent**. Un geste créé par cette source se clôt par RG-20.2 quand son objet d'origine se ferme, sans passer par l'objet principal que vise RG-20.7 (c). Les deux règles se contredisent, et c'est F-5 qui revient.
- **Scénario** : la session dépose une décision par sa liste de tâches, puis marque la tâche « terminée ». La source la lit close, le geste passe `fait` (auteur = source), et la session continue sans le pilote.
- **Correctif** : distinguer les **sources écrites par un agent** (dépôt CLI/MCP, outil d'exécution) des **sources tierces** (forge, CI, suivi, agenda). Une source écrite par un agent crée et retire, elle ne clôt jamais un geste adressé au pilote. RG-20.7 (c) se limite aux sources tierces, sur l'objet principal d'une sorte de `sortes_lisibles`. Ajouter la ligne de matrice « tâche fermée par l'agent → geste toujours actif ».

#### [MAJEUR] N-4 : le bail suit l'exécuteur, pas la commande
- **Où** : RG-25.4 (« bail expiré sans issue (exécuteur arrêté, machine redémarrée) → issue inconnue » ; retrait « refusé pendant En exécution »), matrice US-25, ligne 13.
- **Problème** :
  - (a) Si l'exécuteur meurt mais que la commande survit (rattachée à `launchd`), le bail expire et le geste repasse `Autorisé` pour une cible non critique. Une seconde prise lance la même commande **pendant** que la première tourne : c'est la double exécution que F-3 voulait écarter.
  - (b) Une commande qui attend une saisie (invite de `gh`, clé d'hôte `ssh`, `terraform` sans `-auto-approve`) garde un processus vivant. Le bail est renouvelé indéfiniment et le pilote ne peut ni retirer ni interrompre : c'est la douleur 11, déplacée dans l'exécuteur.
  - (c) L'issue `inconnue` sur une cible non critique ramène à `Autorisé`, et toute session du chantier relance sans le pilote. Après un kill survenu juste après le succès, la commande s'exécute deux fois.
- **Correctif** : le bail est tenu par le groupe de processus de la commande (verrou détenu par l'enfant). Au redémarrage, chercher un groupe survivant avant de conclure à une issue `inconnue`. Exécution non interactive (stdin fermé, variables qui désactivent les invites), durée maximale par portée, et action du pilote « interrompre ». Pour l'issue `inconnue`, voir Q2.

#### [MAJEUR] N-5 : un dépôt « déposant non vérifié » peut obtenir l'exécution avec les identifiants de l'exécuteur
- **Où** : RG-21.10, RG-22.1 (« cible absente → la copie de travail de la session »), RG-25.4 (« session du chantier »), modèle de contrôle (« une session lancée hors d'OpenArbitre n'est jamais tenue »).
- **Problème** : un processus quelconque dépose un « à autoriser » non vérifié. Il n'a ni chantier, ni copie de travail connue, et peut nommer n'importe quel répertoire. Le pilote voit l'étiquette « non vérifié » au milieu de vrais gestes et clique dans sa fenêtre. L'exécuteur lance alors, avec ses identifiants, une commande dont on ne connaît ni l'auteur ni le lieu.
- **Correctif** : un déposant non vérifié ne peut déposer que des gestes « à la main » et « décision » ; son « à autoriser » est refusé. Voir Q3.

#### [MAJEUR] N-6 : le cycle imposé est lu dans un fichier que l'agent modifie, et créer un chantier n'est pas réservé
- **Où** : RG-32.1 (« par défaut le cycle déclaré par le dépôt »), RG-25.12 (créer un chantier ne figure pas dans la liste), RG-26.5 (une session en lance une autre).
- **Problème** : la session modifie la déclaration de cycle dans sa branche (sans phase « avocat du diable » ni « plan »), crée un nouveau chantier (action non réservée) et y lance un codeur. US-32 (« par l'outil, pas par la bonne volonté de l'agent ») tombe, par le même mécanisme que CONFLIT-12 pour les invariants.
- **Correctif** : le cycle par défaut se lit sur la **branche protégée**, jamais sur la branche de la session. Une modification du fichier de cycle remonte comme décision. Voir Q4 sur la création de chantier.

#### [MAJEUR] N-7 : le serveur local de la PWA n'a aucune règle d'exposition
- **Où** : modèle de contrôle et RG-25.12 (« PWA servie en local » ; actions non réservées sans authentification : lancer une session, déposer, déplacer, appliquer).
- **Problème** : un serveur sur localhost est joignable par n'importe quelle page web du navigateur du pilote (rebinding DNS, requêtes simples sans contrôle préalable) et peut être encadré par une autre page (clickjacking du « go » dans une fenêtre ouverte). Les actions non réservées n'exigent rien : une page distante peut **lancer des sessions d'agent** et déposer des gestes, ou lire la pile.
- **Correctif** : écrire une RG d'exposition : écoute sur 127.0.0.1 seulement ; contrôle des en-têtes `Host` et `Origin` ; `frame-ancestors 'none'` ; jeton par lancement pour toute action, même non réservée ; aucune action d'écriture par GET. Ajouter les lignes de matrice correspondantes.

#### [MAJEUR] N-8 : RG-32.2(b) autorise la fusion pendant la revue, contrairement à la matrice et à la fin du chantier
- **Où** : RG-32.2(b) (« fusion acceptée si toutes les phases **avant la dernière** sont validées »), matrice US-32, ligne 5 (« go fusion, revue non validée → refus »), RG-32.7 (terminé = dernière phase validée ∧ revue fusionnée), cycle par défaut `…, code, revue`.
- **Problème** : avec la revue en dernière phase, RG-32.2(b) accepte la fusion dès que le code est validé, donc avant la revue. La matrice dit l'inverse. Le squelette tirera de l'un ou de l'autre un INV-146 faux.
- **Correctif** : choisir et écrire l'une des deux formes, « fusion ⇒ toutes les phases validées » ou « la fusion est la dernière phase », puis aligner RG-32.7, `chantier.puml` et la matrice.

#### [MAJEUR] N-9 : la règle par défaut d'une copie ne rend rien quand la forge supprime la branche après fusion
- **Où** : RG-28.2 (« aucun commit absent de la branche distante ∧ revue fusionnée »), `ressource.puml`.
- **Problème** : avec une fusion par squash et la suppression automatique de la branche de tête (le réglage courant), la branche distante n'existe plus. Chaque commit local en est « absent », la règle échoue, et tout part dans la question : B3 n'est pas résolu, comme en F-14 (b).
- **Correctif** : « HEAD local = tête de la revue fusionnée, selon la forge, ou ancêtre de celle-ci ». Ajouter la ligne de matrice « fusion squash, branche supprimée → rendue ».

#### [MAJEUR] N-10 : une insertion au-dessus du geste courant change ce dernier, et les agents insèrent sans arrêt
- **Où** : RG-9.7 (insertion par score), RG-34.1, RG-34.4, PROP-46.
- **Problème** : un geste qui débloque beaucoup obtient un score élevé (`f_débloque`, `f_urgence`) et s'insère devant le courant. Avec plusieurs sessions qui rendent compte, chaque dépôt peut déclencher une annonce : on revient à la douleur 1, par les insertions cette fois et non plus par les variations.
- **Correctif** : le geste courant est collant. Une insertion se place au plus juste après lui, sauf pour un élément urgent (RG-13.3), qui est annoncé.

#### [MAJEUR] N-11 : la validité d'un go dépend de la bonne volonté de la session, qui doit ne plus toucher sa copie
- **Où** : RG-25.2 (copie propre et HEAD dans l'empreinte, calculés sur la copie de la session), RG-25.10.
- **Problème** : la session continue de travailler après son dépôt, ce que fait Claude Code. Le moindre fichier modifié ou commit rend l'autorisation caduque, et les go du pilote sont refusés pour une raison qu'il ne peut pas corriger. Le geste n'est valide que tant que l'agent se tient tranquille, ce qui revient à une consigne.
- **Correctif** : figer la révision au dépôt (empreinte sur `(dépôt, révision)` et non sur l'état de la copie). C'est l'extraction propre à l'exécuteur de N-2 qui lance, et la session peut continuer.

#### [MINEUR] N-12 : arbitrages de l'itération 2 non reportés
- RG-29.1 est en V1 selon l'arbitrage. Pourtant, l'en-tête de SPEC-US-29 (« après V1, ébauche »), `INV-133 [hors V1]`, la ligne V1 de `01_story.md`, `spec-formelle.md` (« Ébauche : US-29 ») et l'arbitrage n° 6 de `02_specs.md` le placent hors V1.
- « OpenArbitre exécute lui-même » n'apparaît pas dans la section « Arbitrages de Quentin sur la revue des specs v4 » de `02_specs.md`.

#### [MINEUR] N-13 : classement et définitions
- RG-25.13 (« nonce jamais vu », fenêtre ouverte), RG-19.7 (question au dernier enfant fait) et RG-32.6 (transitions d'amendement) dépendent d'un état et sont à classer `@Property`.
- L'identité d'un « point » de RG-21.5 n'est pas définie : deux sessions d'un même chantier qui écrivent le même texte sont-elles fusionnées ?
- RG-25.2, « exécutable hors du dépôt → refus » : lu à la lettre, cela refuse `gh` et `kubectl`. Il faut écrire « chemin explicite vers un exécutable hors du dépôt ».

#### [MINEUR] N-14 : production d'un clic dans la fenêtre contre « confirmation complète » (RG-25.3, fiche §5 « go #n »)
- Préciser que la fenêtre dispense de la biométrie, pas de l'écran de confirmation complète. Le clic se fait sur l'écran dédié, commande complète affichée.

#### [MINEUR] N-15 : la portée déclarée n'est pas listée parmi les limites
- Un agent déclare `fusion` pour un `gh pr close` et passe le filtre de RG-22.1 : la douleur 10 revient par le haut. Ajouter la véracité de la portée à AMB-30 et AMB-38, ainsi qu'au paragraphe « hors de la construction ». Avec F-7, on peut aussi exiger que le principal d'une portée `fusion` soit une revue.

#### [MINEUR] N-16 : `f_tient` dépend de la capacité d'agenda (RG-8.2, US-8), absente de la V1 du module agents
- Définir la valeur quand la capacité est inconnue (facteur neutralisé et affiché comme tel), et l'écrire dans les dépendances.

#### [MINEUR] N-17 : la sortie de l'exécuteur est rendue à la session (`securite.puml`, RG-25.6)
- Elle peut contenir des secrets lus avec des identifiants que la session n'a justement pas (sortie de `terraform`, `kubectl`). Elle partirait alors chez le fournisseur du modèle. Il faut une règle : sortie bornée, gardée localement, résumée ou masquée avant d'être livrée.

#### [MINEUR] N-18 : fusion de la marque « arête retirée », et `inconnu` sur plusieurs appareils
- RG-19.9 : sous la dernière écriture, une réaffirmation plus récente venue d'un autre appareil bat la marque. Il faut une marque collante, qui ne cède qu'à un auteur non source.
- RG-19.10 mêle « dernière lecture échouée », un fait local, et l'âge d'une date synchronisée. Dire laquelle fait foi sur un appareil qui ne lit pas la source.

#### [MINEUR] N-19 : lancement de sessions par une session, sans borne
- RG-26.5 : aucune limite de nombre ni de coût. RG-30.4 (`ajuster_réflexion`) n'est pas réservé : un agent règle sa propre réflexion au maximum. Fixer un plafond de sessions par chantier.

#### [MINEUR] N-20 : un « à autoriser » clos par la forge sans passage par l'exécuteur n'est pas signalé
- Si l'agent fusionne lui-même (outil sans `restreindre`), RG-23.1 passe le geste `fait` en silence. Seule la revue principale d'un chantier déclenche « hors cycle ». Ajouter l'alerte « fait hors exécuteur ».

### Sur-spécification (à couper ou reporter de la V1)

- **Plusieurs machines** : RG-25.9 et PROP-34 (deux appareils et relais), RG-25.7, la question unique sur plusieurs appareils de RG-23.2, et le « go depuis l'ordinateur perso » de la matrice US-26. La V1 n'a ni synchronisation ni téléphone (la PWA passe avant la synchronisation), donc rien de tout cela n'est exerçable. RG-26.6 se réduit à « cette machine ». Marquer ces règles `[après synchro]`.
- **`remplace` (RG-19.8, INV-155)** : aucun producteur en V1 (ni source, ni dépôt, ni action listée). C'est arbitré V1, donc à confirmer (Q5).
- **RG-30.5 (plusieurs fournisseurs, BYOK)** : le seul lanceur de la V1 (Claude Code) ne lance que des modèles Anthropic. La règle n'est pas testable de bout en bout en V1.
- **RG-32.4 (mesures par phase), RG-32.6 (insertion avant la courante), dormance et réouverture d'un chantier abandonné (RG-28.7, RG-32.7)** : utiles, mais aucune douleur urgente ne les exige. Une ligne « amender = remplacer la liste des phases non validées » suffit en V1.
- **`partie_de` comme forêt générale** : le seul usage V1 est le lot de cadrage. Garder le champ `parent` sans les règles d'ancêtres tant qu'aucun lot n'a de descendant.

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

Avocat du diable, 2026-12-05, sur le commit `353fd89` (dernière itération permise, `da_max_iterations = 3`). Relu : la résolution de l'itération 3, l'arbitrage Q6 (b) (fin de `02_specs.md`), le modèle de menace et de contrôle, SPEC-US-19 à 34, la synthèse, les AC amendés de `01_story.md`, `formal/*.puml` et `spec-formelle.md`. Arbitrages tenus pour acquis : agents semi-fiables, un agent malveillant du même compte est un risque accepté, bac à sable au choix, déposant non vérifié accepté, issue inconnue relançable sur cible non critique, exécution dans la copie de la session (Q6 b). Aucune faille ci-dessous ne suppose un agent malveillant.

### Verdict

**PASSE AVEC RÉSERVES.**

Le modèle de menace est écrit une fois et appliqué partout. Les règles qui prétendaient arrêter un agent du même compte sont retirées. La V1 est tracée et cohérente. Rien n'est bloquant au sens « la V1 serait fausse sans arbitrage nouveau ». Deux corrections sont pourtant **des conditions d'entrée au squelette**, parce que le squelette tirerait sinon des tests faux. Toutes deux sont mécaniques :
- **N3-1** : l'arbitrage Q6 (b) n'est reporté qu'à moitié. Deux lignes de matrice, INV-117 et `securite.puml` décrivent encore l'extraction propre, et la ligne 3 de la matrice US-25 attend l'inverse de la nouvelle règle.
- **N3-2** : un geste autorisé qui redevient bloqué (bloqueur ajouté, rouvert ou `inconnu`) reste exécutable. C'est le « go périmé » que le modèle de menace vise explicitement.

### Statut des points ouverts de l'itération 2

| Point | Statut | Raison |
|---|---|---|
| F-1 | ACCEPTÉ | Modèle de menace. La fenêtre garde des erreurs, AC-25.9 est corrigé. |
| F-2 | ACCEPTÉ | Fichiers ignorés, config git et `PATH` relèvent du risque résiduel. Le contenu des fichiers suivis est fixé par le contrôle tête et fichiers suivis (Q6 b). |
| F-3 | RÉSOLU | Bail par groupe de processus, reprise au redémarrage, `D_exec`, entrée fermée. Il reste les sorties d'`Actif` pendant l'exécution (N3-4). |
| F-5 | RÉSOLU | Sources tierces et sources écrites par un agent sont séparées (RG-20.2 b, RG-20.7, matrice US-20, ligne 9). |
| F-12 | RÉSOLU | Portée fusion ⇒ objet principal = revue. La véracité de la portée est ACCEPTÉE (AMB-38). |
| F-14 | RÉSOLU | Marqueur à la création, HEAD = tête de la revue ou ancêtre. |
| F-15 | RÉSOLU | Phases stockées, amendement par remplacement, fin alignée. |
| F-17 | PARTIEL | Report de Q6 (b) incomplet (N3-1). |
| N-1 | ACCEPTÉ | Modèle de menace, risque écrit une fois. |
| N-2 | ACCEPTÉ | Modèle de menace, puis Q6 (b). |
| N-3 | RÉSOLU | RG-20.2 (b) : une tâche fermée par l'agent donne « retiré par l'agent ». |
| N-4 | RÉSOLU | Il manque seulement une action « interrompre » (N3-8). |
| N-5 | ACCEPTÉ | Réponse Q3. Étiquette visible sur l'écran du go. |
| N-6 | RÉSOLU | Phases jamais lues dans la branche (RG-32.1, matrice US-32, ligne 10). |
| N-7 | RÉSOLU | RG-25.15. |
| N-8 | RÉSOLU | Go de fusion ⇒ toutes les phases validées. RG-32.7 et `chantier.puml` sont alignés. |
| N-9 | RÉSOLU | RG-28.2, matrice US-28, ligne 9. |
| N-10 | RÉSOLU | Geste courant collant (RG-9.7, RG-34.1). |
| N-11 | ACCEPTÉ (Q6 b), conséquences non écrites | L'exécution dans la copie de la session rend le go dépendant de l'inactivité de la session. Ce choix est assumé, mais les cas qu'il crée ne sont pas spécifiés (N3-3). |
| N-12 | RÉSOLU | RG-29.1 est en V1 partout. |
| N-13 | RÉSOLU | Reclassements faits, identité d'un point définie, « chemin explicite ». |
| N-14 | RÉSOLU | RG-25.3. |
| N-15 | RÉSOLU | RG-22.1, matrice US-22, ligne 13. |
| N-16 | RÉSOLU | `f_tient` = 0, affiché. |
| N-17 | ACCEPTÉ | Agents semi-fiables. |
| N-18 | RÉSOLU | Reporté `[après synchro]`. En V1, la machine locale fait foi. |
| N-19 | RÉSOLU | `N_sessions`. |
| N-20 | RÉSOLU | Alerte « fait hors exécuteur ». Elle peut se déclencher à tort pendant une exécution (N3-4). |

### Failles nouvelles

#### [MAJEUR] N3-1 : Q6 (b) n'est reporté qu'à moitié, et une ligne de matrice attend l'inverse de la règle *(condition d'entrée au squelette)*
- **Où** :
  - matrice US-25, ligne 3 : « script réécrit, non validé → exécuté tel qu'à la révision signée, go toujours valable ». Avec Q6 (b), un fichier suivi modifié rend le go **caduc**.
  - matrice US-25, ligne 23 : un commit après le dépôt donne « go valable, exécution depuis l'extraction ». Or tête déplacée ⇒ caduque.
  - INV-117 : « recalculée sur l'extraction propre à l'exécuteur ».
  - RG-25.2 : la dernière phrase dit encore « recalculée sur l'extraction ».
  - RG-28.2 : la dernière phrase parle de « l'extraction propre… supprimée après chaque exécution ».
  - la table des dépendances (« depuis sa propre extraction ») et l'arbitrage n° 1 de l'itération 2 (« RG-25.2 (extraction propre à l'exécuteur) »).
  - `securite.puml`, message 41 (« extraction propre de (dépôt, révision) »).
  - `spec-formelle.md`, puce « Empreinte et extraction propre » : « la session peut continuer de travailler sans rendre le go caduc ». C'est l'inverse de Q6 (b).
- **Problème** : l'arbitrage dit « toute règle qui exigeait une extraction… est remplacée », mais le squelette lit INV-117 et les matrices, pas la clause de remplacement. Les lignes 3 et 23 produiraient deux tests qui valident le comportement abandonné.
- **Correctif** : une passe de report. Ligne 3 → « autorisation caduque (fichier suivi modifié) ». Ligne 23 → « commit après dépôt → caduque » (voir aussi N3-3). INV-117 → « vérifié dans la copie de la session : tête = révision ∧ fichiers suivis non modifiés ». Corriger aussi le message 41 de `securite.puml` et la puce de `spec-formelle.md`. Supprimer la phrase de RG-28.2.

#### [MAJEUR] N3-2 : un geste autorisé qui redevient bloqué reste exécutable *(condition d'entrée au squelette)*
- **Où** : RG-25.8 et INV-122 (« non jouable → ni autorisé ni fait », contrôlé **au go** seulement), RG-25.4 (`prendre(g)` : `Autorisé → En exécution`, sans condition de jouabilité), `geste.puml` (aucune transition `Autorisé → Bloqué`), RG-19.3 et RG-19.10 (« un bloqueur `inconnu` bloque »), RG-23.7 (objet rouvert → actif).
- **Problème** : la jouabilité est vérifiée quand le pilote donne le go, jamais quand l'exécution est prise. Un bloqueur peut arriver entre les deux : arête `bloque` ajoutée par le pilote, run de CI rouvert par la source (RG-23.7), source qui tombe et rend un bloqueur `inconnu`. Une session demande alors l'exécution et l'obtient. C'est un go périmé, cas cité en toutes lettres par le modèle de menace. L'empreinte ne couvre que la version de l'objet **principal**, pas les bloqueurs.
- **Scénario** : go sur « déployer » pendant que « migration relue » est faite. La relecture est rouverte, ou la forge tombe et la relecture devient `inconnu`. Une session demande l'exécution, et le déploiement part.
- **Correctif** : `prendre(g) ⇒ jouable(g)`, sinon refus « bloqué depuis le go » avec les bloqueurs affichés. Ajouter la transition `Autorisé → Bloqué` (l'autorisation est gardée et redevient utilisable quand le geste est de nouveau jouable, ou bien elle devient caduque : au choix du Planner, les deux sont sûrs). Ajouter la ligne de matrice « bloqueur rouvert après le go → exécution refusée ».

#### [MAJEUR] N3-3 : avec Q6 (b), le go ne vaut que si la session ne touche plus à sa copie, et les cas qui en découlent ne sont pas écrits
- **Où** : RG-25.2 (révision figée au dépôt, « tête déplacée ou fichier suivi modifié → caduque » ; cas d'erreur « geste repasse à autoriser »), RG-21.10 (« révision nommée par le déposant »), matrice US-25, ligne 1 (« session A bloquée, B demande »).
- **Problème** :
  - (a) **Boucle sans issue.** Une fois le go caduc parce que la tête a bougé, le geste « repasse à autoriser » avec la **même** révision figée. Un nouveau go recalcule une empreinte qui ne correspondra jamais à la copie. Le pilote clique, l'exécuteur refuse, et ainsi de suite.
  - (b) **Caduc dès l'arrivée.** Une session qui dépose alors que sa copie a des fichiers suivis modifiés (cas courant) crée un geste inexécutable, que le pilote autorise pour rien.
  - (c) **Révision nommée ≠ tête.** L'option « révision nommée par le déposant » ne peut jamais passer le contrôle « tête = révision » si elle diffère de la tête.
  - (d) **La douleur 11 n'est réglée qu'à moitié.** Dans la matrice US-25, ligne 1, la session A est « bloquée », souvent au milieu d'une modification. L'exécution demandée par B dans la copie de A est donc refusée.
- **Correctif** : dépôt sur une copie dont les fichiers suivis sont modifiés → refus immédiat, rendu à la session (pas de go voué à l'échec). Révision nommée ≠ tête → refus au dépôt (ou suppression de l'option). Caduc par tête déplacée : voir Q1. Corriger la ligne 1 de la matrice : « copie de A inchangée depuis le dépôt ». Ajouter les lignes « copie modifiée au dépôt → refus » et « go caduc, nouveau go → … » (selon Q1).

#### [MAJEUR] N3-4 : les sorties d'`Actif` sont permises pendant `En exécution`, ce qui orpheline le bail et fausse la trace
- **Où** : `geste.puml` (`Actif --> Fait` par source tierce, par le pilote, par « déjà fait ? » ; `Actif --> Supprime` « retiré par l'agent »), toutes tirées depuis le super-état et donc valables depuis `Exec` ; RG-23.1 (alerte « fait hors exécuteur ») ; RG-20.7 (retrait).
- **Problème** : `gh pr merge` en cours. La forge voit la fusion avant que la commande rende son issue, et RG-23.1 passe le geste `fait` par la source, avec l'alerte « fait hors exécuteur », qui est fausse. L'issue de l'exécuteur arrive ensuite sur un geste déjà `fait` : sur un échec d'une étape suivante en cible non critique, le diagramme dit `Exec → Autorisé`, alors que le geste n'est plus actif. De même, une session qui retire son geste pendant l'exécution le passe `supprimé` alors que le groupe de processus tourne encore : le bail n'a plus de geste.
- **Correctif** : pendant `En exécution`, toute sortie d'`Actif` est différée jusqu'à l'issue. La lecture de la source est notée, puis appliquée après l'issue. Le retrait est refusé, comme le retrait par le pilote. « Fait hors exécuteur » ne se déclenche que si aucune prise n'a eu lieu. Ajouter une ligne de matrice.

#### [MAJEUR] N3-5 : la copie de la session peut disparaître ou changer sous l'exécuteur
- **Où** : RG-28.2 (copie récupérable si revue fusionnée, etc.), RG-32.7 (le chantier est terminé dès la fusion), Q6 (b), RG-25.2 (cas d'erreur sans « copie absente »).
- **Problème** :
  - (a) Le cas courant « fusionner, puis déployer » : la fusion termine le chantier, le rendu supprime la copie, puis le go de production attend une copie qui n'existe plus. Pire, si le rendu tombe **pendant** l'exécution, la commande tourne dans un répertoire en cours de suppression.
  - (b) La session n'est pas suspendue pendant l'exécution. Un commit ou une édition de sa part en plein `make deploy` modifie ce que la commande lit, après le contrôle (bash lit un script au fil de l'exécution). C'est une erreur ordinaire, pas une malveillance.
- **Correctif** : une copie référencée par un geste `Autorisé` ou `En exécution` n'est pas récupérable (règle par défaut de RG-28.2). Ajouter « copie absente → refus » aux cas d'erreur de RG-25.2. Après l'issue, l'exécuteur refait le contrôle (tête et fichiers suivis) et, s'il a changé, pose l'alerte « copie modifiée pendant l'exécution » (traçabilité seulement, sans blocage).

#### [MINEUR] N3-6 : « déclarer fait » est restreint dans le diagramme
- Dans `geste.puml`, `Actif --> Fait : « fait » du pilote [à la main ∧ jouable]`. Or RG-25.4 (échec ou issue inconnue sur cible critique : « le pilote tranche : déclarer fait ») et RG-19.10 (déclarer fait un élément `inconnu`) l'exigent pour d'autres formes. Élargir la garde à `RG-25.12`, en gardant RG-23.4 (« fait immédiat, sans réserve ») pour « à la main ».

#### [MINEUR] N3-7 : la copie d'un déposant non vérifié n'est pas définie
- RG-21.10 dit « sans chantier connu, il nomme son dépôt et sa révision ». Avec Q6 (b), il faut aussi la **copie de travail** où lancer. Écrire qu'il la nomme (chemin absolu), qu'elle est affichée sur l'écran du go et soumise au même contrôle de tête et de fichiers suivis.

#### [MINEUR] N3-8 : aucune action « interrompre »
- Une commande lancée par erreur (mauvaise cible vue trop tard) tourne jusqu'à `D_exec` (30 min proposées), et le retrait est refusé pendant l'exécution. Voir Q3.

#### [MINEUR] N3-9 : traces historiques ambiguës
- `spec-formelle.md`, « Arbitrages… sur la spec formelle » : « `bloque`, `partie_de`, `remplace` en V1 », sans la mention « `remplace` reporté » qui suit plus bas. AC-19.6 garde « ou en remplacer un autre » en tête de phrase. Ajouter « (reporté) » sur place pour qu'un lecteur partiel ne l'implémente pas.

#### [MINEUR] N3-10 : production lancée depuis une branche de travail
- Avec Q6 (b), la révision d'un go de production est la tête de la copie de la session, c'est-à-dire la branche du chantier, pas la branche protégée après une fusion squash. Afficher sur l'écran du go si la révision est sur la branche protégée. C'est une information, pas un refus.

### Sur-spécification restante (V1)

La V1 est cohérente : socle et graphe, gestes, rapprochement, go et exécuteur, sessions et lanceur, reprise, ménage, une copie par session, rôle → modèle, cycle tenu en deux points, vue un par un. Les gros morceaux sont la PWA avec WebAuthn, l'exécuteur, le lanceur Claude Code et la source forge, et tous sont nécessaires. À alléger :
- **RG-28.0 et RG-28.1 (conteneurs, images, volumes, caches)** : l'attribution Docker par étiquette est un chantier à part. En V1, les sortes « copie de travail » et « session », que le lanceur crée et marque lui-même, suffisent pour B3 côté worktrees. Voir Q2.
- **RG-9.6** : cinq facteurs dont un neutralisé (`f_tient` = 0). Livrer d'abord priorité, urgence et débloque, puis ajouter le temps disponible et le temps nécessaire avec la capacité d'agenda.
- **RG-32.3 « une option par phase antérieure »** : « valider / reprendre / renvoyer à… » suffit, avec une liste déroulante. Ce n'est pas une règle à tester par phase.

### Réserves pour l'architecture et le plan

1. Faire N3-1 et N3-2 avant le squelette (report et une règle).
2. N3-3 : refus au dépôt sur copie modifiée ou révision ≠ tête, et sortie de la boucle « caduc » (selon Q1).
3. N3-4 : différer les sorties d'`Actif` pendant `En exécution`, et ne déclencher « fait hors exécuteur » qu'en l'absence de prise.
4. N3-5 : copie référencée par un geste autorisé ou en exécution non récupérable, « copie absente → refus », contrôle après exécution avec alerte.
5. Amender le test de parité gelé (`catalogue(GUI) \ actions_pilote`) et avancer la PWA dans le plan (déjà dit en F-6, toujours au Planner).
6. Valeurs [À DÉFINIR] à fixer au cycle de chaque story : `A_source`, `A_session`, `D_exec`, `L_max`, `N_sessions`, critère décidable de RG-21.3.
7. N3-6, N3-7, N3-9, N3-10 : corrections de texte, à faire au passage.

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

Avocat du diable, 2026-12-05. Objet : US-35 et AC-26.6 (`01_story.md`) ; SPEC-US-35 (RG-35.1 à RG-35.16), RG-26.7, RG-19.1 et RG-25.12 amendées, INV-167 à 178, PROP-59 à 62, CONFLIT-28 à 31, AMB-39 à 42, MANQUE-11 (`02_specs.md`) ; `formal/connaissance.puml`, `formal/connaissance-cycle.puml` (dont `promotion-cycle`) et la section « Mémoire partagée » de `spec-formelle.md`. Font foi : les arbitrages [ARB-K], les arbitrages de modélisation (Q-K1 à Q-K6 : TBox commune, ABox cloisonnée) et le modèle de menace (agents semi-fiables, erreurs et traçabilité).

### Verdict : PASSE AVEC RÉSERVES

Le noyau tient : connaissance = élément hors pile, tout dérivé (non typée, contredite, à revérifier, confirmée) calculé et jamais stocké, contradictions en fonction pure, trace sans effacement. C'est le bon choix pour une V1 urgente : la plupart des failles ci-dessous se corrigent en une phrase justement parce que rien n'est stocké en double. Aucune ne rend la mémoire fausse au point de bloquer ; sept majeures la rendent bruyante ou trompeuse dans le cas d'usage visé (35 audits parallèles) et sont à corriger avant le plan.

### Majeures

**K-1 — La décision Q-K6 n'est pas reportée, et RG-35.10 la contredit.**
- *Où :* RG-35.10 (« elle montre … des exemples, le domaine et le codomaine observés, `une_seule_valeur` proposée si aucun sujet n'a jamais eu deux valeurs ») ; [AMB-41] (« une TBox par environnement ») ; `connaissance.puml` (`portée : par environnement ? [Q-K6]`) ; `spec-formelle.md` Q-K6 (recommandation (b) affichée sans l'arbitrage) ; RG-35.10 « État externe : … de la portée ».
- *Scénario :* le Planner lit `connaissance.puml` et AMB-41, construit une TBox par environnement. Ou, avec une TBox commune, la question de promotion de `client_contrat` cite trois énoncés d'un projet employeur, et cette question (un élément stocké) devient la trace qui a fait entrer le type dans la TBox partagée, ce que Q-K6 interdit (« jamais les faits de l'ABox qui l'ont suscitée »). De plus, rien ne dit si `N_promo` se compte dans une portée ou sur toutes : par portée, le même nom donne une question par projet pour une TBox unique ; sur toutes, les exemples mélangent les environnements.
- *Correction :* reporter Q-K6 dans AMB-41, RG-35.8 (TBox sans clé d'environnement), `connaissance.puml` et `spec-formelle.md` ; dans RG-35.10, compter sur toutes les portées, une question par nom au plus ; la version `n+1` de la TBox et la question stockée ne gardent que `(nom, sorte, domaine, codomaine, contraintes)`. Les exemples : voir Q-M1.

**K-2 — La fraîcheur s'appuie sur des commits que le squash et le ménage font disparaître.**
- *Où :* RG-35.13 (`réf(k)` = révision de l'attestation ; « réf introuvable ⇒ à revérifier ») ; RG-35.3 (révision = tête de la copie de travail de la session) ; US-28 (le ménage rend les copies de travail).
- *Scénario :* les 35 audits attestent à la tête de leur branche. La PR est fusionnée en squash, la branche supprimée, la copie rendue par le ménage ; une fois la copie supprimée ou le commit élagué par le ramasse-miettes, `réf(k)` est introuvable et **toute** la mémoire produite par le chantier passe « à revérifier », même si aucun fichier n'a changé. La fraîcheur devient un bruit constant, la vraie alerte est noyée, et il faut tout reconfirmer après chaque chantier. Effet voisin : une session qui affirme sur un fichier modifié mais pas encore commité atteste à une tête qui ne contient pas ce qu'elle a lu.
- *Correction :* à l'écriture de l'attestation, OpenArbitre enregistre l'empreinte de contenu (identifiant de blob git, ou hash) de chaque chemin concerné, lue dans la copie de travail, modifications non commitées comprises ; `à_revérifier(k, R) ⇔ ∃ p : empreinte(p, attestation) ≠ empreinte(p, R)`. La révision reste stockée pour information. Cette règle survit au squash (même contenu ⇒ même blob), ne dépend plus de l'historique, et coûte un `git ls-tree R` par lecture au lieu d'un diff par connaissance. Les edges « révision disparue » deviennent « empreinte absente ».

**K-3 — Motif (c) : la TBox de départ produit des faux positifs, et la réponse n'a rien à retirer.**
- *Où :* RG-35.8 (six classes de départ « deux à deux disjointes », dont `fichier/composant`) ; RG-35.5 (un individu à clé cumule les classes qu'on lui affirme) ; RG-35.11 c (« la paire est celle des deux affirmations de classe ») ; RG-35.12 (« garder x (y retiré) ») ; signature de `affirmer` en RG-35.4 ; matrice ligne 23.
- *Scénario :* une session étiquette `src/migrations/` comme `piège` (geste naturel). L'individu est `fichier/composant` par construction, `disjointes(fichier/composant, piège)` est violée, et une question part dès la TBox de départ. Sur 35 audits, la pile du pilote se remplit avant toute promotion. Le pilote répond « garder fichier/composant » : une « affirmation de classe » n'est ni un élément ni une arête et n'a pas d'attestation propre, donc il n'y a rien à retirer, sauf l'individu entier. Le retirer coupe toutes les arêtes `concerne` (RG-35.13 ne lit que les individus actifs), et le prochain `concerne` sur ce chemin crée un nouvel individu : l'historique est scindé. Enfin, aucune opération de la surface (RG-35.7) ne permet d'affirmer une classe sur un individu à clé : la signature de `affirmer` ne le prévoit pas, et la ligne 23 n'est pas jouable.
- *Correction :* une affirmation de classe sur un individu à clé est une arête typée `a_classe(individu, C)` avec sa propre attestation (retirable comme toute arête) ; elle est nommée dans la surface ; la disjonction de départ ne s'applique qu'entre les quatre classes de connaissance et entre `fichier/composant` et `session`, jamais entre une classe d'individu à clé et une étiquette.

**K-4 — Motif (b) compare des identités et non des valeurs : un même fait affirmé deux fois devient une contradiction.**
- *Où :* RG-35.11 b (`r(s, v1) ∧ r(s, v2) ∧ v1 ≠ v2`) ; RG-35.1 (arêtes `(nom, de, vers)` entre connaissances, sans valeur littérale) ; matrice ligne 10 (`version_min(service, 1.2)`) ; doublons hors V1 (RG-35.16).
- *Scénario :* le modèle n'a pas de littéraux, donc `1.2` est une connaissance. Deux sessions affirment chacune « version minimale 1.4 » (deux connaissances, pas de dédoublonnage en V1) et chacune relie `version_min(service, k_i)` : `k_1 ≠ k_2`, d'où une contradiction, alors qu'elles sont d'accord. Dans le cas d'usage visé (sessions parallèles qui trouvent la même chose), toute relation promue avec `une_seule_valeur` génère des fausses questions en proportion du nombre de sessions. Et la ligne 10 de la matrice n'est pas représentable telle qu'écrite.
- *Correction :* soit `v1 ≠ v2` porte sur l'énoncé normalisé (minuscules, espaces) et non sur l'identité, soit `une_seule_valeur` n'est pas proposée en V1 (la retirer de la question de promotion). Récrire la ligne 10 avec des connaissances.

**K-5 — Aucun garde-débit : promotions et contradictions peuvent inonder la pile.**
- *Où :* RG-35.10 (une question par nom candidat, `N_promo` = 3 auteurs distincts) ; RG-35.12 (une question par paire ; groupement seulement « par version de TBox ») ; motif (a) libre pour tout agent.
- *Scénario :* 35 audits lancés sur un même prompt inventent `dette`, `dette_technique`, `tech_debt`, `vuln`, `perf`… ; chaque nom atteint trois auteurs en quelques minutes, d'où une question par nom et par variante. Les contradictions nées de l'ABox (motif a, ou b sur une relation déjà promue) ne sont jamais groupées : 35 sessions qui posent chacune un `contredit` produisent 35 questions. Or la pile est la ressource que tout le produit protège (une question à la fois, RG-13.7).
- *Correction :* un parent par portée et par sorte, ouvert tant qu'il a des enfants : « vocabulaire : n noms proposés » et « mémoire : n contradictions », avec les enfants en `partie_de` (RG-19.7 le permet déjà). Seuil compté sur des chantiers distincts plutôt que sur des sessions (Q-M2).

**K-6 — Une promotion acceptée est irréversible en V1.**
- *Où :* RG-35.8 (« en V1, la TBox ne change que par une promotion acceptée ») ; RG-35.10 (accepter avec contraintes modifiables) ; RG-G7.
- *Scénario :* le pilote accepte `dépend_de` avec `une_seule_valeur` par erreur. Les contradictions arrivent (sept tout de suite, ligne 12, puis à chaque nouvelle affirmation). « Les deux tiennent » ne vaut que pour une paire ; il n'existe ni retrait ni correction de l'entrée. L'erreur du pilote produit des questions sans fin, ce qui contredit « récupérable » (RG-G7) et le but de la V1 (les erreurs).
- *Correction :* une action du pilote « modifier ou retirer une entrée non gelée » qui crée la version `n+1`. Le coût est nul, puisque `non_typée` et `contradictions` sont dérivées de la TBox courante ; les questions devenues sans objet sont « levées par le pilote » (Q-M3).

**K-7 — Les sessions ne peuvent pas lire le vocabulaire.**
- *Où :* RG-35.7 (surface : chercher, lire, affirmer, confirmer, corriger, retirer, rétablir) ; RG-26.7 (ce que reçoit une session lancée).
- *Scénario :* une session ne connaît ni la TBox ni les noms refusés ; elle invente donc ses noms. Résultat : de plus en plus de connaissances « non typées », des variantes de noms qui alimentent K-5, et des noms refusés qui reviennent sans fin (le refus n'a aucun retour vers les agents). La recherche par classe (AC-35.3) rate tout ce qui a été écrit sous un synonyme.
- *Correction :* ajouter `vocabulaire` (TBox courante, noms refusés) à la surface, pour la CLI et le MCP, et le donner à la session lancée avec la mémoire (RG-26.7).

### Mineures

- **K-8 — Chemin renommé ou supprimé, puis confirmé : « à jour » pour toujours.** RG-35.13 : après `confirmer` à une révision où `src/auth.rs` n'existe plus, `contenu(p, réf) = contenu(p, R) = absent` pour tous les lecteurs suivants. Correction : un chemin absent à `R` ⇒ « à revérifier » ; `confirmer` refuse un chemin absent et renvoie vers `corriger`.
- **K-9 — Projet à plusieurs dépôts : la révision du lecteur est celle d'un seul dépôt.** RG-35.13 définit un seul `R`, alors que Q-K1 admet plusieurs dépôts : un constat sur le dépôt d'infrastructure, lu depuis une session du dépôt de code, est comparé à la mauvaise révision et toujours « à revérifier ». Correction : `R` par dépôt (la copie de travail du lecteur pour son dépôt, la branche par défaut du clone local pour les autres).
- **K-10 — Une session peut retirer ou corriger une convention du pilote sans que le pilote le sache.** RG-35.15 et RG-35.14 : « tout auteur de la portée », trace seulement. Retirer par erreur « les migrations ne suppriment jamais une colonne » est exactement le genre d'erreur que vise la V1. Correction : alerte au pilote quand la cible a une attestation de l'utilisateur (Q-M4).
- **K-11 — On ne sait pas qui est un « auteur distinct ».** RG-35.3 : `assistant` est-il une identité unique ? Une session non vérifiée qui déclare son propre identifiant fausse `N_promo` et `confirmée` dans les deux sens. Correction : auteur non vérifié = `(outil, identifiant déclaré)`, marqué ; `N_promo` ne compte que les auteurs vérifiés et l'utilisateur.
- **K-12 — Individu à clé : forme commune incomplète.** `connaissance.puml` fait de l'individu un sous-type de connaissance, qui exige donc un énoncé non vide et une attestation (RG-35.1), mais `concerne` le crée implicitement (RG-35.5) sans dire ce que valent son énoncé et son attestation. Même lacune pour `origine` et `destinataire` (RG-19.1), et pour `créateur = socle`, absent de la liste des créateurs de RG-19.1. L'individu `session` doublonne la session du module agents et se scinde quand une session est reprise sous un nouvel identifiant (AC-27.2). Correction : une phrase par point ; l'individu `session` suit le rattachement de RG-27.
- **K-13 — CONFLIT-28 n'exclut la connaissance que de la pile, de `jouable`, de `débloque` et du score.** Les autres consommateurs d'« élément actif » (« où en étions-nous », AC-27.3 ; les compteurs et les vues de l'interface) ne sont pas nommés. Correction : exclusion par défaut de tout ce qui quantifie sur les éléments, sauf mention contraire.
- **K-14 — Retirer puis rétablir fait osciller la promotion.** Le cycle `SansObjet → Candidat → Proposée` de `promotion-cycle` n'a pas d'amortisseur : une même question peut s'ouvrir et se fermer en boucle. Correction : une question « sans objet » ne se rouvre pas avant un nouvel auteur distinct.

### Axes sans faille

- Concurrence des écritures : SQLite sérialise les écritures, `contradictions` est une fonction pure et les questions ont une clé `(paire, motif)`. L'edge « deux sessions au même instant » est donc tenu par construction, à condition que la réconciliation des questions se fasse dans la transaction de l'écriture (à dire au plan).
- Cloisonnement de l'ABox : une seule portée par recherche, aucune arête entre portées, session bornée par RG-26.7 ; c'est cohérent et testable.
- Intégrité de la provenance : la révision est lue par OpenArbitre pour une session lancée, et une attestation n'est jamais modifiée. C'est suffisant au regard du modèle de menace.

### Réserves pour l'architecture

- **Plein texte :** FTS5 avec `unicode61 remove_diacritics 2` ne racinise pas : « authentification » ne trouve ni « authentifier » ni « auth ». Le cas nominal 1 n'est vrai que si l'énoncé contient le mot. Il faut choisir le tokeniseur (trigramme en plus, pour les sous-chaînes) et le tester sur le cas 1. Il faut aussi borner et ordonner les résultats (BM25, limite par défaut) : 35 audits produisent des centaines de connaissances, et une réponse MCP non bornée sature le contexte de l'agent.
- **Coût des états dérivés :** `à_revérifier` et `contredite` sont recalculés à chaque résultat. Avec K-2 (empreintes), une recherche coûte un `ls-tree` par dépôt ; `contradictions` doit être maintenue de façon incrémentale (par sujet touché), pas recalculée sur toute la portée à chaque écriture.
- **`concerne` par préfixe :** chercher `concerne = src/auth` doit-il trouver ce qui concerne `src/auth/jwt.rs` ? Ce n'est pas spécifié ; le plus simple est d'inclure les descendants.
- **Doublons en V1 :** hors V1 par arbitrage, mais c'est le premier symptôme visible dans le cas des 35 audits. Le moins cher est de montrer, au moment d'affirmer, les trois connaissances les plus proches par plein texte dans la même portée, sans rien fusionner ; l'agent peut alors confirmer au lieu de dupliquer.
- **Sur-spécification :** la TBox décrit `bloque` et `partie_de`, gelées et sans effet (CONFLIT-29), et `provenance (attestation → session)` n'est pas une arête entre connaissances. Ce sont trois entrées à porter et tester pour une unification future. On peut les garder, mais le Planner ne doit leur donner aucun code de détection.
- **Testabilité :** PROP-59 à 62 sont jouables avec un dépôt git simulé et des sessions simulées. Avec K-2, PROP-61 devient une propriété sur des empreintes, plus simple, sans réécriture d'historique à simuler.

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
