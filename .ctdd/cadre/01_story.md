# Cahier des Charges — OpenArbitre, cadre global (socle, planning, decision diff, agents)

## Contexte
Un travailleur du savoir qui délègue une partie de son travail à des agents d'IA perd la maîtrise de deux choses : son temps (ce qu'il a promis, quand il le fera, si sa semaine tient) et les arbitrages pris en son nom (ce qu'un agent a décidé dans une modification de code). OpenArbitre lui rend cette maîtrise avec un outil personnel dont les données restent chez lui, utilisable depuis l'ordinateur, le téléphone, la ligne de commande et n'importe quel assistant d'IA. Ce cadre couvre aussi celui qui fait travailler plusieurs agents en parallèle : savoir ce qu'ils attendent de lui, dans quel état ils sont, ce qu'ils consomment et ce qu'ils laissent derrière eux (module agents, ajouté le 2026-12-05). Ce cahier couvre le cadre complet, dans l'ordre où il sera développé : le socle commun, puis le module planning, puis le module decision diff, puis le module agents.

## Utilisateurs cibles
- **Utilisateur solo** (persona principal) : professionnel qui jongle entre réunions, engagements datés et décisions en attente, et qui veut savoir chaque matin si sa journée et sa semaine tiennent. Il utilise l'outil sur son ordinateur et le consulte sur son téléphone.
- **Collègue de l'utilisateur** (persona passif) : voit dans l'agenda partagé les créneaux que l'utilisateur s'est réservés, sans en connaître le détail.
- **Assistant d'IA de l'utilisateur** (acteur non humain) : lit et modifie les données de l'utilisateur pour son compte, quel que soit son fournisseur.
- **Développeur qui fait travailler des agents de code** (persona du module decision diff) : relit les modifications proposées par un agent et veut contrôler les arbitrages pris plutôt que relire chaque ligne.
- **Mainteneur d'un dépôt de code** (persona du module decision diff) : déclare les règles que son code doit respecter et veut qu'elles soient vérifiées à chaque modification, sans dépendre d'une IA.
- **Pilote d'agents** (persona du module agents) : fait travailler lui-même plusieurs agents en parallèle, sur plusieurs chantiers, et n'intervient que pour ce que lui seul peut faire (autoriser, agir dans une console tierce, trancher). Il redémarre souvent sa machine ou sa session et répond depuis l'appareil qu'il a sous la main.
- **Session d'agent** (acteur non humain du module agents) : agent qui exécute un chantier pour le pilote, quel que soit son outil d'exécution (Claude Code ou un autre) ; elle produit des gestes à destination du pilote et exécute ceux qu'il autorise.

---

## User Stories

### Partie A — Socle (à développer en premier)

### US-1 : Garder ses données sur sa machine
**En tant qu'** utilisateur solo, **je veux** que toutes mes données soient stockées sur mon ordinateur et utilisables sans connexion, **afin de** rester propriétaire de mes informations et de travailler même hors ligne.

**Acceptance Criteria :**
- [ ] AC-1.1 : Ordinateur déconnecté d'internet, l'utilisateur peut consulter, créer, modifier et supprimer chacune de ses données.
- [ ] AC-1.2 : Aucune donnée de l'utilisateur n'est envoyée à un service tiers, à l'exception de l'agenda qu'il a connecté et du fournisseur d'IA qu'il a choisi, et seulement au moment où il les sollicite.
- [ ] AC-1.3 : L'utilisateur peut exporter l'intégralité de ses données dans un fichier lisible, et les réimporter sur une autre machine sans perte.
- [ ] AC-1.4 : Après une fermeture brutale de l'outil (coupure de courant, arrêt forcé), toute modification confirmée à l'utilisateur est retrouvée à la réouverture.

**Cas nominaux :**
- L'utilisateur installe l'outil, crée ses premières données, coupe le wifi dans le train et continue à travailler ; tout est là au retour.

**Edge cases identifiés :**
- Disque plein au moment d'une modification : la modification est refusée avec un message explicite, aucune donnée existante n'est altérée.
- Import d'un fichier d'export abîmé ou incomplet : l'import est refusé en entier avec un message, les données existantes restent intactes.
- Import sur une machine qui contient déjà des données : comportement à définir (remplacement, fusion, refus) — voir Questions ouvertes.

### US-2 : Retrouver ses données sur son téléphone
**En tant qu'** utilisateur solo, **je veux** retrouver sur mon téléphone les données de mon ordinateur, et inversement, **afin de** consulter et ajuster mon planning loin de mon bureau.

**Acceptance Criteria :**
- [ ] AC-2.1 : Une modification faite sur l'ordinateur apparaît sur le téléphone en moins d'une minute lorsque les deux appareils sont connectés.
- [ ] AC-2.2 : Une modification faite sur le téléphone hors ligne apparaît sur l'ordinateur au plus tard une minute après le retour de la connexion.
- [ ] AC-2.3 : Le relais de synchronisation est hébergé par l'utilisateur lui-même ; aucun service opéré par un tiers n'est nécessaire.
- [ ] AC-2.4 : Le relais ne fait que recopier ; l'outil reste entièrement utilisable sur chaque appareil quand le relais est arrêté.
- [ ] AC-2.5 : Le téléphone s'utilise sans passer par une boutique d'applications.
- [ ] AC-2.6 : Aucune modification n'est perdue silencieusement : quand deux appareils ont modifié la même donnée hors ligne, l'utilisateur voit le résultat retenu et peut retrouver l'autre version.

**Cas nominaux :**
- L'utilisateur repousse une tâche depuis son téléphone dans le métro ; en arrivant au bureau, son ordinateur l'affiche déjà repoussée.

**Edge cases identifiés :**
- Même donnée modifiée différemment sur les deux appareils hors ligne : la règle de résolution est à définir (voir Questions ouvertes), mais l'autre version reste récupérable.
- Donnée supprimée sur un appareil et modifiée sur l'autre : à trancher (voir Questions ouvertes) ; jamais de perte silencieuse.
- Relais inaccessible pendant plusieurs jours : chaque appareil continue à fonctionner ; la synchronisation reprend d'elle-même au retour du relais, et l'utilisateur voit depuis quand ses appareils ne se sont pas synchronisés.
- Un tiers non autorisé tente de lire les données sur le relais : il ne doit pas pouvoir les lire (voir Hypothèses).

### US-3 : Piloter l'outil en ligne de commande
**En tant qu'** utilisateur solo, **je veux** accéder à chaque module par une commande courte (`arbitre plan`, `arbitre diff`), **afin de** l'utiliser depuis mon terminal et de l'intégrer à mes automatisations.

**Acceptance Criteria :**
- [ ] AC-3.1 : Toute action disponible dans l'interface graphique est disponible en ligne de commande, sauf les actions réservées au pilote (AC-25.10). *Amendé le 2026-12-05 (amendement du socle).*
- [ ] AC-3.2 : Le module planning s'appelle par `arbitre plan`, le module decision diff par `arbitre diff`.
- [ ] AC-3.3 : Une commande mal formée affiche ce qui est attendu et ne modifie aucune donnée.
- [ ] AC-3.4 : Chaque commande peut produire une sortie lisible par un autre programme, en plus de la sortie lisible par un humain.
- [ ] AC-3.5 : Une commande signale son échec par un code de retour distinct du succès, pour qu'une automatisation puisse le détecter.

**Cas nominaux :**
- L'utilisateur tape `arbitre plan` le matin et voit sa journée, sa charge et les questions en attente.

**Edge cases identifiés :**
- Commande lancée pendant que l'interface graphique modifie la même donnée : aucune des deux modifications n'est perdue silencieusement.
- Commande d'un module non activé : message explicite indiquant que le module n'est pas activé.

### US-4 : Laisser un assistant d'IA agir pour moi, quel que soit son fournisseur
**En tant qu'** utilisateur solo, **je veux** que mon assistant d'IA puisse lire et modifier mes données, et choisir librement le fournisseur de cet assistant (dont un modèle qui tourne sur ma machine), **afin de** ne dépendre d'aucun fournisseur et d'en changer sans perdre mes données ni mes habitudes.

**Acceptance Criteria :**
- [ ] AC-4.1 : Un assistant d'IA compatible avec le protocole ouvert d'outils pour assistants peut effectuer chaque action disponible en ligne de commande ; les actions réservées au pilote n'y sont jamais offertes (AC-25.10).
- [ ] AC-4.2 : Lorsque l'outil sollicite lui-même un modèle d'IA, l'utilisateur choisit le fournisseur parmi au moins : Claude, GPT, Mistral et un modèle local.
- [ ] AC-4.3 : Changer de fournisseur ne demande que de modifier un réglage ; aucune donnée n'est perdue et aucune fonction ne disparaît.
- [ ] AC-4.4 : Toutes les fonctions dont la description n'exige pas un modèle d'IA restent utilisables sans aucun fournisseur configuré.
- [ ] AC-4.5 : Une action d'un assistant qui supprime ou déplace des données apparaît dans un historique consultable, avec la date et l'auteur « assistant ».

**Cas nominaux :**
- L'utilisateur demande à son assistant « ajoute la relecture du contrat pour jeudi » ; l'élément apparaît dans sa pile, avec une durée proposée.

**Edge cases identifiés :**
- Fournisseur d'IA indisponible ou clé invalide : la fonction qui en dépend affiche une erreur explicite ; les autres fonctions continuent.
- Modèle local trop lent ou absent : même comportement.
- Assistant qui demande une action invalide (date inexistante, élément introuvable) : refus explicite, aucune donnée modifiée.

### US-5 : N'activer que les modules utiles
**En tant qu'** utilisateur solo, **je veux** activer ou désactiver chaque module indépendamment, **afin de** n'avoir que les fonctions dont j'ai besoin.

**Acceptance Criteria :**
- [ ] AC-5.1 : L'utilisateur peut utiliser le module planning sans le module decision diff, et inversement.
- [ ] AC-5.2 : Désactiver un module ne supprime pas ses données ; le réactiver les retrouve intactes.
- [ ] AC-5.3 : Un module n'affiche jamais de donnée ni de fonction d'un autre module.
- [ ] AC-5.4 : Un module désactivé n'apparaît ni dans l'interface, ni en ligne de commande, ni auprès de l'assistant d'IA.

**Cas nominaux :**
- Un développeur qui n'a besoin que du decision diff installe l'outil, active ce seul module et ne voit jamais le planning.

**Edge cases identifiés :**
- Données d'un module importées alors que ce module est désactivé : elles sont conservées et deviennent visibles à l'activation.

### US-19 : Un élément commun à tous les modules, et ce qui le bloque
*Ajoutée le 2026-12-05 : l'élément générique et la relation « bloque » passent au socle, pour qu'un module puisse produire des éléments qu'un autre ordonne sans dépendre de lui.* *Périmètre : V1 du module agents.*

**En tant qu'** utilisateur solo, **je veux** que gestes, décisions en attente et engagements datés soient un seul type d'élément, quel que soit le module qui les crée, et que je voie ce qui bloque chacun, **afin de** tout retrouver dans une même pile et de savoir quel élément en débloque d'autres.

**Acceptance Criteria :**
- [ ] AC-19.1 : Un élément créé par n'importe quel module, par l'utilisateur ou par une source externe a la même forme : intitulé, type (geste, décision en attente, engagement daté), statut, origine.
- [ ] AC-19.2 : L'utilisateur voit pour chaque élément le module ou la source qui l'a créé.
- [ ] AC-19.3 : Un élément peut en bloquer d'autres ; pour chaque élément, l'utilisateur voit ce qui le bloque encore et combien d'éléments il débloque, directement ou par ricochet.
- [ ] AC-19.4 : Un élément bloqué par un élément actif est identifiable d'un coup d'œil comme non jouable.
- [ ] AC-19.5 : Désactiver le module qui a créé un élément ne supprime pas l'élément (AC-5.2).
- [ ] AC-19.6 : Un élément peut faire partie d'un autre (un seul parent) ou en remplacer un autre (reporté après la V1) ; aucune de ces relations ne rend un élément jouable ou bloqué, et un parent n'est jamais déclaré fait sans l'utilisateur. *Ajouté le 2026-12-05 ; « remplacer » reporté après la V1 (itération 3).*

**Cas nominaux :**
- Une session d'agent attend une autorisation ; l'élément correspondant entre dans la pile avec l'origine « agents » et indique qu'il débloque deux autres tâches.

**Edge cases identifiés :**
- Relation « bloque » qui forme une boucle : signalée à l'utilisateur, aucun élément de la boucle n'est présenté comme jouable, rien n'est supprimé.
- Élément bloquant supprimé ou fait : les éléments qu'il bloquait redeviennent jouables s'ils n'ont pas d'autre bloqueur.
- Élément qui en bloque un autre d'un module désactivé : la relation est conservée et redevient visible à l'activation.

### US-20 : Brancher des sources externes
*Ajoutée le 2026-12-05 : les adaptateurs de source passent au socle.* *Périmètre : V1 du module agents.*

**En tant qu'** utilisateur solo, **je veux** brancher des sources externes (agenda, outil de suivi, forge de code, outil d'exécution d'agents) qui créent et mettent à jour des éléments, **afin de** ne pas recopier à la main ce qu'un autre outil sait déjà.

**Acceptance Criteria :**
- [ ] AC-20.1 : Une source branchée crée, met à jour et clôt des éléments ; chaque élément garde la trace de la source et de l'objet d'origine.
- [ ] AC-20.2 : Ajouter, retirer ou remplacer une source ne demande aucune modification d'un module.
- [ ] AC-20.3 : Une source injoignable n'empêche pas le reste de l'outil de fonctionner ; ses éléments restent affichés, marqués non à jour avec la date de la dernière lecture réussie.
- [ ] AC-20.4 : Une source ne lit et n'écrit que ce que l'utilisateur lui a ouvert, conformément à AC-1.2.
- [ ] AC-20.5 : Seule une source qui lit l'état d'un outil tiers clôt des éléments ; un agent qui dépose un geste adressé au pilote ne peut jamais le déclarer fait ni y répondre lui-même : s'il le retire, ou ferme la tâche qui le porte dans son outil, le geste est « retiré par l'agent », jamais « répondu ». *Ajouté le 2026-12-05, précisé à l'itération 3.*

**Cas nominaux :**
- L'utilisateur branche sa forge de code : les modifications proposées qu'il doit relire apparaissent comme éléments, et disparaissent de la pile une fois fusionnées.

**Edge cases identifiés :**
- Deux sources décrivent le même objet : à trancher au cycle de la story (fusion ou doublon signalé), jamais de perte silencieuse.
- Source qui renvoie des données mal formées : l'élément concerné est refusé et signalé, les autres sont pris en compte.

### US-35 : Une mémoire partagée par projet, que chaque session lit et nourrit
*Ajoutée le 2026-12-05 (besoin B12). Au socle : la mémoire est faite d'éléments et de relations typées du socle, et toute surface ou tout module doit pouvoir la lire ; seul son branchement sur les sessions lancées relève du module agents (AC-26.6).* *Périmètre : V1 pour AC-35.1 à AC-35.9 ; AC-35.10 après la V1.*

**En tant que** pilote d'agents, **je veux** une mémoire propre à chaque projet, que toutes les sessions qui y travaillent consultent et enrichissent pendant qu'elles travaillent — ce qu'elles découvrent (un problème, un fait sur le code, une décision) comme ce que le projet sait déjà (conventions, décisions passées, pièges connus) —, **afin que** des sessions parallèles (par exemple 35 audits) croisent leurs constats au fil de l'eau, au lieu que je les recoupe à la main dans une revue transverse.

**Acceptance Criteria :**
- [ ] AC-35.1 : Une session, l'utilisateur ou son assistant peut affirmer une connaissance (constat, décision, piège, convention), dire ce qu'elle concerne (fichier, composant, dépôt) et la relier à d'autres connaissances ; une connaissance affirmée est trouvable par toute autre session du même projet dès que son auteur en a reçu la confirmation.
- [ ] AC-35.2 : Chaque connaissance porte sa provenance (session, outil d'agents, révision du code, date) et sa portée (projet et environnement : employeur ou personnel) ; aucune connaissance n'existe sans elles. Une connaissance déposée par une session qu'OpenArbitre n'a pas lancée est marquée « provenance non vérifiée ».
- [ ] AC-35.3 : On cherche dans la mémoire par mots, par sorte de connaissance, par ce qu'elle concerne et par état (à revérifier, contredite, non typée), sans IA ; une recherche ne rend jamais une connaissance d'un autre projet ni d'un autre environnement que celui demandé.
- [ ] AC-35.4 : Ces actions (chercher, lire, consulter le vocabulaire et les noms refusés, affirmer, confirmer, retirer) sont offertes par la ligne de commande et par le serveur d'outils du socle, à n'importe quel assistant ou outil d'agents, pas seulement Claude.
- [ ] AC-35.5 : Un vocabulaire de base (les sortes constat, décision, piège, convention, fichier ou composant, session ; les relations concerne, contredit, confirme, dérivé de, provenance, a pour classe) existe dès l'installation et ne peut pas être retiré. Une connaissance qui emploie une sorte ou une relation hors du vocabulaire est acceptée, marquée « non typée ».
- [ ] AC-35.6 : Quand une même sorte ou relation hors vocabulaire revient chez plusieurs sessions, une seule question « l'ajouter au vocabulaire ? » arrive dans la pile du pilote, avec ce qu'elle relie et les contraintes proposées ; acceptée, elle entre au vocabulaire, dont chaque version est conservée et consultable ; refusée, elle n'est plus proposée. La question ne porte que la définition du type, commune à tous les environnements ; ses exemples sont calculés à l'affichage dans l'environnement courant, jamais conservés. Le pilote peut modifier ou retirer une entrée ajoutée (nouvelle version) ; le vocabulaire de base reste intouchable. *(Amendé le 2026-12-05, arbitrages Q-K6, Q-M1, Q-M3.)*
- [ ] AC-35.7 : Deux connaissances actives qui se contredisent (une relation « contredit », ou une contrainte du vocabulaire violée : relation à une seule valeur, sortes incompatibles) donnent une seule question dans la pile du pilote ; en attendant sa réponse, les deux sont montrées « contredites » à toute session qui les lit.
- [ ] AC-35.8 : Une connaissance qui concerne un fichier dont le contenu a changé depuis qu'elle a été affirmée ou confirmée en dernier (même si la révision d'alors a disparu, par squash ou branche supprimée) est montrée « à revérifier », jamais « à jour » ; la session suivante qui passe par là la confirme (elle redevient à jour) ou la corrige (l'ancienne est retirée, la nouvelle en dérive).
- [ ] AC-35.9 : Retirer une connaissance ne l'efface pas : elle reste consultable, avec son auteur et sa date de retrait, et peut être rétablie (RG-7). Une connaissance de l'utilisateur retirée ou corrigée par une session lui est signalée. *(Amendé le 2026-12-05, Q-M4.)*
- [ ] AC-35.10 : Deux connaissances qui disent la même chose sont signalées et leur fusion proposée au pilote ; la recherche par le sens (et non plus par les seuls mots) s'ajoute. *(Après la V1.)*

**Cas nominaux :**
- Sur 35 sessions d'audit lancées en parallèle sur le même dépôt, la 4e constate que la fonction d'authentification ne vérifie pas l'expiration ; la 12e, qui audite un module qui l'appelle, trouve ce constat en cherchant « authentification », le relie à son propre constat et n'enquête pas une deuxième fois.
- Une convention du projet (« les migrations ne suppriment jamais une colonne ») est affirmée une fois par le pilote ; chaque session lancée sur ce projet la trouve sans qu'on la lui répète.

**Edge cases identifiés :**
- Deux sessions affirment en même temps deux connaissances contraires sur le même composant : une seule question au pilote, quelle que soit la session arrivée en second.
- La révision de provenance d'une connaissance n'existe plus (branche supprimée, historique réécrit) ou n'est pas connue : la connaissance est « à revérifier », jamais présentée comme à jour.
- Une connaissance concerne un dépôt entier (une convention) et non un fichier : elle n'est pas rendue « à revérifier » par chaque modification du dépôt.
- Une sorte ajoutée au vocabulaire avec une contrainte que des connaissances existantes violent déjà : les contradictions qui en découlent arrivent en une seule question groupée, pas une par paire.
- Le pilote cherche depuis la ligne de commande sans préciser de projet : la commande demande lequel, elle ne mélange jamais deux projets.

---

### Partie B — Module planning (à développer en second)

### US-6 : Tenir ma pile d'éléments à faire
**En tant qu'** utilisateur solo, **je veux** consigner dans une seule pile mes gestes à faire, mes décisions en attente et mes engagements datés, **afin de** ne rien oublier et de tout voir au même endroit.

**Acceptance Criteria :**
- [ ] AC-6.1 : Chaque élément a un intitulé et un type parmi : geste, décision en attente, engagement daté (élément générique du socle, US-19).
- [ ] AC-6.2 : Un engagement daté porte obligatoirement une échéance ; geste et décision en attente peuvent en porter une.
- [ ] AC-6.3 : L'utilisateur peut créer, modifier, marquer comme fait et supprimer un élément.
- [ ] AC-6.4 : Un élément marqué fait sort de la pile active et reste consultable dans un historique.
- [ ] AC-6.5 : Créer un élément depuis le téléphone, l'ordinateur, la ligne de commande ou l'assistant d'IA donne le même résultat.

**Cas nominaux :**
- En sortant d'une réunion, l'utilisateur note « envoyer le devis à X avant vendredi » ; l'élément entre dans la pile comme engagement daté.

**Edge cases identifiés :**
- Échéance déjà passée à la création : l'élément est accepté et signalé en retard.
- Engagement daté sans échéance : refusé avec un message explicite.
- Élément supprimé alors qu'un bloc existe dans l'agenda : le bloc est retiré de l'agenda.

### US-7 : Obtenir une durée pour chaque élément, et la corriger
**En tant qu'** utilisateur solo, **je veux** que l'outil me propose une durée pour chaque élément et que mes corrections soient retenues, **afin de** ne pas estimer tout à la main et d'avoir des estimations de plus en plus justes.

**Acceptance Criteria :**
- [ ] AC-7.1 : Chaque nouvel élément reçoit une durée proposée par l'outil, visible et modifiable.
- [ ] AC-7.2 : La durée corrigée par l'utilisateur remplace la durée proposée pour cet élément.
- [ ] AC-7.3 : Les corrections passées de l'utilisateur sont prises en compte dans les durées proposées pour les éléments suivants (voir Hypothèses sur ce que « semblable » veut dire).
- [ ] AC-7.4 : L'utilisateur peut voir, pour un élément, si sa durée est proposée par l'outil ou fixée par lui.
- [ ] AC-7.5 : Une durée proposée est disponible même sans aucun fournisseur d'IA configuré.

**Cas nominaux :**
- L'outil propose 1 h pour « relire le contrat » ; l'utilisateur corrige à 2 h. La semaine suivante, « relire le contrat de Y » est proposé plus près de 2 h.

**Edge cases identifiés :**
- Durée nulle ou négative saisie : refusée.
- Durée saisie supérieure à la capacité d'une journée entière : comportement à définir (voir Questions ouvertes : découpage sur plusieurs jours ?).
- Aucun historique de correction (premier usage) : une durée par défaut par type d'élément est proposée.

### US-8 : Voir ma charge par jour face à ma capacité
**En tant qu'** utilisateur solo, **je veux** voir pour chaque jour le nombre d'heures planifiées face aux heures dont je dispose réellement, **afin de** repérer d'un coup d'œil les jours qui débordent.

**Acceptance Criteria :**
- [ ] AC-8.1 : La capacité d'un jour vaut 7 h 30 moins la durée des réunions de ce jour lues dans l'agenda.
- [ ] AC-8.2 : La capacité d'un jour n'est jamais négative : un jour où les réunions dépassent 7 h 30 a une capacité de 0.
- [ ] AC-8.3 : La charge d'un jour vaut la somme des durées des éléments planifiés ce jour-là.
- [ ] AC-8.4 : Un jour dont la charge dépasse la capacité est signalé visuellement comme en débordement, avec le nombre d'heures en trop.
- [ ] AC-8.5 : Après un changement dans l'agenda (réunion ajoutée, déplacée, annulée), la capacité affichée reflète ce changement au plus tard au recalcul suivant.
- [ ] AC-8.6 : Les blocs posés par l'outil lui-même ne sont pas comptés comme des réunions dans le calcul de capacité.

**Cas nominaux :**
- Mardi compte 3 h de réunions : capacité 4 h 30. L'utilisateur y a 5 h d'éléments : mardi s'affiche en débordement de 30 min.

**Edge cases identifiés :**
- Réunions qui se chevauchent : le temps chevauché n'est compté qu'une fois.
- Réunion d'une journée entière ou absence (congé) : capacité 0 — voir Hypothèses.
- Réunion déclinée par l'utilisateur dans l'agenda : non comptée — voir Hypothèses.
- Réunion en dehors des heures de travail (soir) : à trancher (voir Questions ouvertes).
- Agenda injoignable : la dernière capacité connue est affichée, marquée comme non à jour avec sa date.

### US-9 : Consulter et reprioriser la pile entière
**En tant qu'** utilisateur solo, **je veux** consulter toute ma pile triée par ordre de priorité et la réordonner, **afin de** décider moi-même de ce qui passe en premier.

**Acceptance Criteria :**
- [ ] AC-9.1 : La pile affiche tous les éléments actifs, planifiés ou non, dans un ordre unique.
- [ ] AC-9.2 : L'utilisateur peut déplacer un élément dans l'ordre ; le nouvel ordre est conservé.
- [ ] AC-9.3 : Chaque élément affiche son type, sa durée, son échéance éventuelle et son jour planifié s'il en a un.
- [ ] AC-9.4 : Les éléments non planifiés sont identifiables d'un coup d'œil.
- [ ] AC-9.5 : La pile fait foi pour l'ordre, les durées et les éléments non planifiés : aucune modification de l'agenda ne change l'ordre de la pile.
- [ ] AC-9.6 : L'outil propose un ordre par une combinaison réglable de la priorité, du temps disponible, de l'urgence, du temps nécessaire et de ce que l'élément débloque, avec le détail du score affiché ; cette proposition ne change le rang qu'à l'arrivée d'un nouvel élément et quand l'utilisateur demande de l'appliquer. *Ajouté le 2026-12-05.*

**Cas nominaux :**
- Le lundi, l'utilisateur parcourt toute sa pile, remonte un sujet devenu prioritaire et voit son planning de la semaine se mettre à jour.

**Edge cases identifiés :**
- Pile de plusieurs centaines d'éléments : la pile reste consultable entière.
- Pile vide : un message l'indique, sans erreur.

### US-10 : Voir mes éléments comme des blocs dans mon agenda
**En tant qu'** utilisateur solo, **je veux** que les éléments planifiés apparaissent comme des blocs dans mon agenda, **afin de** protéger ce temps et de voir ma journée dans l'outil que j'utilise déjà.

**Acceptance Criteria :**
- [ ] AC-10.1 : Chaque élément planifié produit un bloc dans l'agenda de l'utilisateur, au jour planifié.
- [ ] AC-10.2 : Un bloc dure au minimum 30 minutes.
- [ ] AC-10.3 : Les éléments dont la durée est inférieure à 30 minutes ne produisent pas de bloc propre : ils sont regroupés dans un bloc quotidien unique.
- [ ] AC-10.4 : Les blocs ne chevauchent jamais une réunion existante.
- [ ] AC-10.5 : Le bloc d'un élément marqué fait ou supprimé disparaît de l'agenda ; le bloc quotidien rétrécit d'autant, sans descendre sous 30 minutes.
- [ ] AC-10.6 : L'outil ne modifie ni ne supprime jamais un événement d'agenda qu'il n'a pas créé.

**Cas nominaux :**
- Mercredi, « préparer la démo » (2 h) devient un bloc de 2 h entre deux réunions, et trois petits gestes de 10 min sont réunis dans un bloc quotidien de 30 min.

**Edge cases identifiés :**
- Aucun créneau libre assez long dans le jour planifié pour un élément : comportement à définir (découpage en plusieurs blocs ? question à l'utilisateur ?) — voir Questions ouvertes.
- Petits gestes dont la somme dépasse largement 30 min : le bloc quotidien grandit ; seuil éventuel à trancher (voir Questions ouvertes).
- Agenda injoignable au moment de poser un bloc : l'élément reste planifié dans la pile, le bloc est posé dès que l'agenda redevient joignable.

### US-11 : Montrer à mes collègues que je suis occupé, sans rien révéler
**En tant que** collègue de l'utilisateur, **je veux** voir les créneaux que l'utilisateur s'est réservés, **afin de** ne pas lui proposer de réunion par-dessus.
**En tant qu'** utilisateur solo, **je veux** que ces créneaux ne révèlent aucune information sensible, **afin de** protéger la confidentialité de mon travail.

**Acceptance Criteria :**
- [ ] AC-11.1 : Chaque bloc apparaît aux collègues comme occupé, avec le titre « Focus — <sujet> ».
- [ ] AC-11.2 : Le bloc visible des collègues ne contient ni description, ni échéance, ni type d'élément, ni aucune autre information que ce titre.
- [ ] AC-11.3 : L'utilisateur peut définir le sujet affiché publiquement indépendamment de l'intitulé de l'élément.
- [ ] AC-11.4 : Le bloc quotidien des petits gestes a un titre générique qui ne cite aucun des gestes.

**Cas nominaux :**
- L'élément « négocier l'augmentation de Z » s'affiche aux collègues « Focus — RH ».

**Edge cases identifiés :**
- Intitulé contenant une information sensible et aucun sujet public défini : le sujet affiché par défaut ne doit pas reprendre l'intitulé tel quel — règle à trancher (voir Questions ouvertes).

### US-12 : Déplacer un bloc dans mon agenda et que la pile suive
**En tant qu'** utilisateur solo, **je veux** pouvoir déplacer un bloc directement dans mon agenda et que l'outil en tienne compte, **afin de** ne pas avoir à faire la modification deux fois.

**Acceptance Criteria :**
- [ ] AC-12.1 : L'agenda fait foi pour le « quand » : un bloc déplacé à la main dans l'agenda change le jour planifié de l'élément dans la pile.
- [ ] AC-12.2 : La prise en compte a lieu au plus tard au recalcul suivant.
- [ ] AC-12.3 : Déplacer un bloc ne change ni l'ordre de la pile ni la durée de l'élément.
- [ ] AC-12.4 : Si le déplacement fait déborder le jour d'arrivée, le débordement est signalé et une question est posée à l'utilisateur ; l'outil ne déplace rien d'autre de lui-même.

**Cas nominaux :**
- L'utilisateur glisse le bloc « préparer la démo » de mercredi à jeudi dans son agenda ; la pile affiche l'élément planifié jeudi.

**Edge cases identifiés :**
- Bloc supprimé à la main dans l'agenda : comportement à définir (élément repassé en non planifié ? marqué fait ?) — voir Questions ouvertes.
- Bloc raccourci ou allongé à la main : à trancher (la durée de l'élément change-t-elle, ce qui contredirait « la pile fait foi pour les durées » ?) — voir Questions ouvertes.
- Bloc déplacé sur un week-end ou un jour de congé : accepté (l'agenda fait foi), signalé comme hors capacité.
- Bloc déplacé au-delà de l'échéance de l'élément : accepté et signalé en retard.

### US-13 : Planifier la semaine le lundi et recalculer chaque matin
**En tant qu'** utilisateur solo, **je veux** une planification de ma semaine le lundi puis un recalcul chaque matin, **afin de** commencer chaque journée avec un planning qui tient compte de ce qui a changé.

**Acceptance Criteria :**
- [ ] AC-13.1 : Le lundi, l'outil place les éléments non planifiés de la pile sur les jours de la semaine, dans l'ordre de la pile.
- [ ] AC-13.2 : Chaque matin, l'outil relit l'agenda, met à jour les capacités, prend en compte les blocs déplacés et signale les jours qui débordent.
- [ ] AC-13.3 : Un élément non urgent est placé au premier jour dont la capacité restante suffit, sans déplacer aucun élément déjà planifié.
- [ ] AC-13.4 : Un élément urgent, ou un jour qui déborde, provoque une question à l'utilisateur ; l'outil ne règle jamais seul ces situations.
- [ ] AC-13.5 : Tant que l'utilisateur n'a pas répondu à une question, rien n'est déplacé pour la résoudre, et la question reste visible.
- [ ] AC-13.6 : Une question propose des choix concrets (par exemple : repousser tel élément, accepter le débordement, réduire une durée) et la réponse de l'utilisateur est appliquée immédiatement.
- [ ] AC-13.7 : Le recalcul du matin a lieu même si l'utilisateur n'ouvre pas l'outil, et son résultat est prêt quand il l'ouvre.

**Cas nominaux :**
- Mardi matin, une réunion de 2 h a été ajoutée la veille au soir : mardi déborde d'1 h. L'outil pose la question « mardi déborde d'1 h : repousser X à mercredi, ou accepter ? » ; l'utilisateur choisit, le planning est mis à jour.

**Edge cases identifiés :**
- Élément plus long que la capacité restante de chaque jour de la semaine : il reste non planifié et l'utilisateur en est averti.
- Engagement daté dont l'échéance tombe avant le premier jour disponible : traité comme urgent, question posée.
- Lundi férié ou chômé : la planification hebdomadaire a lieu le premier jour travaillé — voir Hypothèses.
- Ordinateur éteint à l'heure du recalcul : le recalcul a lieu dès le prochain démarrage.
- Plusieurs questions en attente : elles sont toutes visibles, dans un ordre défini (voir Questions ouvertes).

---

### Partie C — Module decision diff (à développer en troisième)

### US-14 : Déclarer les invariants de mon dépôt
**En tant que** mainteneur d'un dépôt de code, **je veux** écrire dans mon dépôt, sous une forme lisible, les règles que mon code doit toujours respecter, **afin que** ces arbitrages soient explicites et partagés avec toute l'équipe, humains et agents.

**Acceptance Criteria :**
- [ ] AC-14.1 : Les invariants sont écrits dans un fichier versionné avec le code du dépôt.
- [ ] AC-14.2 : Un invariant comporte au minimum un nom, une description en langage naturel et la règle vérifiable.
- [ ] AC-14.3 : Un fichier d'invariants mal formé est refusé avec un message qui désigne l'invariant fautif et la raison.
- [ ] AC-14.4 : Un mainteneur non spécialiste comprend ce que vérifie chaque invariant en lisant sa description.

**Cas nominaux :**
- Le mainteneur déclare « le module de facturation n'appelle jamais directement le module d'envoi d'e-mails ».

**Edge cases identifiés :**
- Deux invariants portant le même nom : refusé.
- Invariant qui ne peut concerner aucun fichier du dépôt : signalé comme suspect, sans bloquer.

### US-15 : Vérifier les invariants à chaque modification, sans IA
**En tant que** mainteneur d'un dépôt de code, **je veux** que mes invariants soient vérifiés automatiquement à chaque modification proposée, sans faire appel à un modèle d'IA, **afin d'**obtenir un verdict reproductible, gratuit et fiable.

**Acceptance Criteria :**
- [ ] AC-15.1 : La vérification se lance en local (`arbitre diff`) et dans la chaîne de vérification automatique du dépôt.
- [ ] AC-15.2 : La vérification ne sollicite aucun modèle d'IA et fonctionne sans connexion internet.
- [ ] AC-15.3 : Sur le même code et les mêmes invariants, la vérification donne toujours le même verdict.
- [ ] AC-15.4 : Une modification qui viole un invariant fait échouer la vérification, avec le nom de l'invariant et l'endroit du code concerné.
- [ ] AC-15.5 : Une modification qui respecte tous les invariants fait réussir la vérification.

**Cas nominaux :**
- Un agent propose une modification qui fait appeler l'envoi d'e-mails depuis la facturation ; la vérification échoue et désigne la ligne en cause.

**Edge cases identifiés :**
- Fichier dans un langage non pris en charge : ignoré et listé comme non vérifié, sans faire échouer la vérification.
- Fichier syntaxiquement invalide : signalé comme non vérifiable.
- Dépôt sans fichier d'invariants : la vérification réussit et signale qu'aucun invariant n'est déclaré.

### US-16 : Lire les décisions prises dans une modification plutôt que son code
**En tant que** développeur qui fait travailler des agents de code, **je veux** voir la liste des décisions prises dans une modification proposée, **afin de** relire les arbitrages de l'agent plutôt que chaque ligne de code.

**Acceptance Criteria :**
- [ ] AC-16.1 : Pour une modification proposée, l'outil produit une liste de décisions, chacune résumée en une phrase et reliée aux endroits du code qui la portent.
- [ ] AC-16.2 : Chaque décision indique si elle respecte, viole ou n'est couverte par aucun invariant déclaré.
- [ ] AC-16.3 : Le relecteur peut accepter ou rejeter chaque décision individuellement.
- [ ] AC-16.4 : La liste des décisions peut être affichée sur la page de la modification proposée, dans l'outil d'hébergement du dépôt.

**Cas nominaux :**
- Une modification de 40 fichiers est présentée comme 5 décisions (« ajoute une dépendance à X », « change le format de date de l'export »…) ; le développeur en rejette une et accepte les autres.

**Edge cases identifiés :**
- Modification purement cosmétique (renommage, mise en forme) : aucune décision n'est remontée, et l'outil l'indique.
- Modification trop volumineuse : comportement et seuil à définir (voir Questions ouvertes).

### US-17 : Voir ce qui a changé entre deux itérations d'une modification
**En tant que** développeur qui fait travailler des agents de code, **je veux** voir l'écart de décisions entre deux versions successives d'une même modification proposée, **afin de** ne relire que ce que l'agent a changé depuis ma dernière relecture.

**Acceptance Criteria :**
- [ ] AC-17.1 : Entre deux itérations, l'outil liste les décisions ajoutées, retirées et modifiées.
- [ ] AC-17.2 : Une décision déjà acceptée et inchangée n'est pas présentée à nouveau comme à relire.
- [ ] AC-17.3 : Une décision déjà rejetée qui réapparaît est signalée explicitement.

**Cas nominaux :**
- Après une remarque, l'agent pousse une nouvelle version ; le développeur voit « 1 décision retirée, 1 nouvelle » et ne relit que celles-là.

**Edge cases identifiés :**
- Historique réécrit entre deux itérations : l'écart reste calculé sur le contenu, pas sur l'historique.
- Première itération : toutes les décisions sont nouvelles.

### US-18 : Démarrer avec des invariants proposés, preuves à l'appui
**En tant que** mainteneur d'un dépôt de code, **je veux** qu'on me propose des invariants à partir de mon code existant, avec des preuves et des contre-exemples, **afin de** démarrer sans écrire mes règles de zéro et de n'adopter que celles qui sont vraies.

**Acceptance Criteria :**
- [ ] AC-18.1 : L'outil propose une liste d'invariants candidats pour un dépôt.
- [ ] AC-18.2 : Chaque candidat est accompagné de preuves (endroits du code où il est respecté) et des contre-exemples existants (endroits où il est déjà violé), ou de la mention qu'il n'y en a aucun.
- [ ] AC-18.3 : Aucun candidat n'est ajouté au fichier d'invariants sans validation explicite du mainteneur.
- [ ] AC-18.4 : Un invariant adopté se vérifie ensuite sans IA, comme tout invariant déclaré (US-15).
- [ ] AC-18.5 : Cette proposition fonctionne avec le fournisseur d'IA choisi par l'utilisateur (US-4).

**Cas nominaux :**
- Sur un dépôt existant, l'outil propose « aucun appel réseau depuis le dossier domaine — 120 occurrences conformes, 0 contre-exemple » ; le mainteneur l'adopte.

**Edge cases identifiés :**
- Candidat déjà violé dans le code : proposé avec ses contre-exemples ; le mainteneur choisit de l'adopter (et doit alors corriger) ou de l'écarter.
- Dépôt vide ou minuscule : l'outil indique qu'il n'a pas assez de matière pour proposer.
- Aucun fournisseur d'IA configuré : la proposition est indisponible avec un message ; le reste du module fonctionne.

---

### Partie D — Module agents (à développer en quatrième)

Source : `.ctdd/cadre/bande-agents-2026-12-05.md` (besoins B1 à B12, douleurs 1 à 20, tirés de deux mois d'usage réel de la « bande » du harnais, premier brouillon de ce module). Ces besoins et douleurs sont des exigences : chaque douleur doit devenir impossible par construction, pas par une consigne donnée à l'agent (RG-11). Ordre interne arrêté : d'abord l'adaptateur qui verse les tâches des agents dans la pile du planning (la bande reconstruite, US-21 à US-27), puis ressources (US-28, US-29), consommation (US-30, US-31), cycle C-TDD imposé (US-32, US-33). Le module produit des gestes, il ne les ordonne pas : le planning trie et pose les questions.

**Périmètre V1 du module agents** (arbitrages du 2026-12-05, `05b_da_specs_v4.md`) : US-19 à US-28, AC-29.1 (une copie de travail par session), US-30, US-32, l'US « traiter mes gestes un par un » (QD-1) et la mémoire partagée (US-35 hors AC-35.10, AC-26.6 ; ajoutée le 2026-12-05), sur une seule machine (pas de synchronisation en V1). Juste après la V1 : US-31. Ébauche : US-29 hors AC-29.1. Hors V1 : US-33. OpenArbitre **lance** les sessions, par un adaptateur par outil d'agents (Claude Code d'abord), et **exécute** lui-même les commandes autorisées ; les actions du pilote passent par l'interface (PWA servie en local sur l'ordinateur, puis le téléphone), sous une preuve de présence. Modèle de menace : les agents sont semi-fiables ; la sécurité vise les erreurs et la traçabilité, pas un agent malveillant sous le même compte (risque accepté, la CI et la revue en sont le filet).

#### D.1 — Les gestes des agents dans la pile (première story)

### US-21 : Voir dans ma pile ce que mes agents attendent de moi, quel que soit leur outil
*Périmètre : V1.*

**En tant que** pilote d'agents, **je veux** que les gestes attendus de moi par mes sessions d'agent entrent dans ma pile, quel que soit l'outil qui fait tourner ces agents, **afin de** ne plus les chercher dans plusieurs conversations et de ne pas dépendre d'un outil d'agents particulier.

**Acceptance Criteria :**
- [ ] AC-21.1 : Chaque geste attendu par une session d'agent apparaît dans la pile comme élément du socle (US-19), avec la source « agents » et l'outil d'exécution d'origine.
- [ ] AC-21.2 : Le module fonctionne sur une machine où Claude Code n'est pas installé, avec au moins une autre source de gestes ; Claude Code est une source parmi d'autres (B1).
- [ ] AC-21.3 : Chaque geste nomme son objet en clair, en une ligne (dépôt et objet), sans numéro ni code seul ; les numéros restent consultables dans le détail.
- [ ] AC-21.4 : Chaque geste indique ce qu'il débloque (nombre de tâches, directement ou par ricochet) et la session qui l'attend.
- [ ] AC-21.5 : Une session qui rend compte n'ajoute rien à la pile si rien ne reste à faire ni ne bloque ; sinon elle ajoute une seule ligne par point restant.
- [ ] AC-21.6 : Les questions de cadrage qu'une session rend à la fin d'une phase arrivent groupées en un seul lot, rattaché à cette session.
- [ ] AC-21.7 : Un geste fait sort de la pile active dans la minute et reste consultable dans l'historique (AC-6.4).

**Cas nominaux :**
- Trois sessions travaillent en parallèle ; l'une attend une autorisation de fusion, l'autre une valeur de secret à saisir dans une console. Les deux gestes apparaissent dans la pile, chacun en une ligne qui dit l'objet et ce qu'il débloque ; la troisième session, qui n'attend rien, n'ajoute rien.

**Edge cases identifiés :**
- Geste dont la session d'origine n'existe plus : affiché avec une alerte « session introuvable », jamais supprimé en silence.
- Geste sans forme reconnue (US-22) : affiché en alerte, non jouable.
- Source d'agents injoignable : AC-20.3.

### US-22 : Des gestes de trois formes, sans remplissage
*Périmètre : V1.*

**En tant que** pilote d'agents, **je veux** que chaque geste ait l'une de trois formes — une commande que j'autorise et que l'agent exécute, une action à faire moi-même à la main, une décision à trancher parmi des options —, et rien de plus que ce qui sert à agir, **afin de** comprendre et traiter chaque geste en quelques secondes.

**Acceptance Criteria :**
- [ ] AC-22.1 : Un geste « à autoriser » porte la commande exacte, sa portée (brouillon, préproduction, fusion, production ; production par défaut) et sa cible. Un geste « à autoriser » sans commande est refusé. Une portée brouillon ou préproduction n'est acceptée que pour une opération que le pilote a déclarée engageante ; une cible que le pilote a déclarée critique est toujours de portée production. *Amendé le 2026-12-05.*
- [ ] AC-22.2 : Un geste « à la main » porte une adresse web et 2 à 4 étapes (écran, valeur à saisir) ; il n'est pas réduit à une seule ligne de commande.
- [ ] AC-22.3 : Un geste « décision » porte une question et au moins deux options désignées par une lettre.
- [ ] AC-22.4 : Un geste se compose de la commande ou des étapes, plus une ligne sur ce qu'il débloque ; aucune justification de la règle ni description de la façon dont l'agent interprétera le résultat n'est affichée.
- [ ] AC-22.5 : Une commande trop longue pour être collée d'un seul tenant (seuil à fixer en spécification) est refusée comme geste tant qu'elle n'a pas été remplacée par un script court à lancer.
- [ ] AC-22.6 : Une adresse web n'est acceptée que sous une forme stricte en https ; les caractères de contrôle sont retirés de tout texte affiché.
- [ ] AC-22.7 : Un geste désigne les objets qu'il vise (revue de code, exécution de chaîne d'intégration, autre) par leur sorte, leur identifiant et la version vue ; c'est obligatoire pour une fusion, une mise en production et une approbation. *Ajouté le 2026-12-05.*

**Cas nominaux :**
- Une session a besoin qu'on ajoute un secret dans une console tierce : le geste affiche l'adresse de la page, puis « ouvrir l'onglet Secrets », « ajouter X », « coller la valeur » ; une ligne dit qu'il débloque le déploiement.

**Edge cases identifiés :**
- Geste « à la main » avec une seule étape ou plus de quatre : refusé et signalé à la session qui l'a produit.
- Adresse en http ou de forme inattendue : le geste est affiché sans adresse, avec une alerte.

### US-23 : Une pile juste, rapprochée de la réalité avant tout affichage
*Périmètre : V1.*

**En tant que** pilote d'agents, **je veux** que chaque geste soit confronté à l'état réel de l'outil concerné (forge, chaîne d'intégration, droits d'accès, base de données) avant de m'être montré, **afin de** ne jamais traiter un geste déjà fait ni voir réapparaître un objet clos.

**Acceptance Criteria :**
- [ ] AC-23.1 : Chaque geste vérifiable est rapproché de l'outil qui en détient l'état, à une fréquence bornée qui ménage les quotas de cet outil ; ceux qui sont faits sont clos automatiquement et ne s'affichent pas ; ceux dont la lecture est trop ancienne sont affichés comme d'état inconnu. *Amendé le 2026-12-05.*
- [ ] AC-23.2 : Les gestes dont l'état ne peut pas être lu sont regroupés en une seule question « déjà fait ? », jamais posée geste par geste.
- [ ] AC-23.3 : Quand un objet est clos (modification fusionnée, secret posé), toute référence à cet objet dans les gestes encore actifs est retirée ou signalée ; un objet clos ne remonte jamais en tête de pile.
- [ ] AC-23.4 : Un « fait » donné par le pilote sur un geste à la main clôt le geste immédiatement, sans réserve affichée ni contre-vérification.
- [ ] AC-23.5 : L'âge de la dernière lecture est toujours visible ; une pile vide dont la lecture n'est pas à jour s'affiche comme « non à jour », jamais comme « rien à faire ».

**Cas nominaux :**
- Le matin, la pile contenait la veille huit gestes ; quatre concernaient des modifications fusionnées pendant la nuit. Ils sont clos avant l'affichage ; deux gestes non vérifiables sont réunis dans une seule question.

**Edge cases identifiés :**
- Outil de référence injoignable pendant le rapprochement : les gestes concernés restent affichés, marqués non vérifiés, avec l'heure de la dernière vérification réussie.
- Geste fait côté outil puis rouvert : le geste revient dans la pile avec une alerte.

### US-24 : Ne recevoir que ce que moi seul peux faire
*Périmètre : V1.*

**En tant que** pilote d'agents, **je veux** que mes sessions ne m'envoient que les gestes qu'un agent ne peut pas faire à ma place, **afin de** ne plus être le goulot de tâches qu'un agent sait exécuter.

**Acceptance Criteria :**
- [ ] AC-24.1 : Un geste n'est adressé au pilote que s'il relève d'une de ces catégories : action dans une console tierce, authentification forte, saisie d'une valeur secrète, approbation qui engage le pilote, décision réelle.
- [ ] AC-24.2 : Un geste adressé au pilote hors de ces catégories est refusé avec la raison, et rendu à une session d'agent.
- [ ] AC-24.3 : Chaque geste adressé au pilote affiche sa catégorie.
- [ ] AC-24.4 : Le pilote peut renvoyer un geste à une session d'agent depuis la vue ; le geste quitte sa pile.

**Cas nominaux :**
- Une session veut confier au pilote la fermeture d'une modification proposée obsolète : refusé, cette action est rendue à un agent ; la demande de saisie d'un mot de passe dans une console tierce, elle, arrive au pilote.

**Edge cases identifiés :**
- Geste qui mêle une partie exécutable par l'agent et une partie que seul le pilote peut faire : seule la seconde arrive au pilote, comme geste distinct qui bloque la première.

### US-25 : Autoriser et répondre depuis la vue, sans ambiguïté
*Périmètre : V1 (ordinateur ; téléphone après la V1).*

**En tant que** pilote d'agents, **je veux** autoriser, déclarer fait ou trancher directement depuis la vue où je vois le geste, depuis n'importe lequel de mes appareils, avec une autorisation qui porte exactement sur ce que j'ai vu, **afin de** ne jamais recopier une commande d'un écran à l'autre ni autoriser par erreur.

**Acceptance Criteria :**
- [ ] AC-25.1 : Depuis la vue du geste, le pilote peut ouvrir l'adresse, autoriser, déclarer fait, choisir une option et passer au geste suivant, sans recopier de texte ailleurs.
- [ ] AC-25.2 : Une autorisation porte sur une empreinte de tout ce qui sera exécuté (commande, portée, cible, dépôt et sa révision, répertoire, contenu des scripts, version de l'objet) tel qu'affiché ; si l'un change, l'autorisation ne vaut plus. *Amendé le 2026-12-05.*
- [ ] AC-25.3 : Une autorisation de portée production exige une confirmation complète et explicite (pas de raccourci), et est refusée si le geste a changé moins de 30 secondes auparavant.
- [ ] AC-25.4 : Une autorisation donnée reste valable pour toute session du même chantier qui en demande l'exécution, la commande étant inchangée ; aucune seconde autorisation n'est demandée si la première session est bloquée. L'outil exécute la commande lui-même, une seule fois à la fois. *Amendé le 2026-12-05.*
- [ ] AC-25.5 : Une approbation au nom du pilote est confirmée objet par objet, jamais sur un numéro de liste, et refusée si l'objet a changé depuis la relecture du pilote.
- [ ] AC-25.6 : Un « fait » ou une réponse du pilote est transmis à la session qui porte le sujet ; aucune autre session ne vérifie à sa place.
- [ ] AC-25.7 : Le pilote peut autoriser ou trancher depuis son téléphone comme depuis son ordinateur (US-2), avec les mêmes règles ; le téléphone vient après la V1. *Amendé le 2026-12-05.*
- [ ] AC-25.8 : Un geste bloqué affiche ce qu'il attend et ne peut être ni autorisé ni déclaré fait.
- [ ] AC-25.9 : Une preuve biométrique (Touch ID, passkey) ouvre une fenêtre d'autorisation (15 min par défaut ou jusqu'au verrouillage de l'écran, réglable) pendant laquelle une action du pilote se donne d'un clic ; un go sur une cible critique redemande la preuve à chaque fois ; sans fenêtre ouverte, la machine qui exécute n'accepte aucune action du pilote. La fenêtre protège des erreurs et des clics accidentels, pas d'un agent malveillant du même compte (risque accepté). *Ajouté le 2026-12-05, corrigé à l'itération 3.*
- [ ] AC-25.10 : Les actions réservées au pilote forment une liste fermée, offerte par l'interface seulement, jamais par la ligne de commande ni par le serveur d'outils des agents. *Ajouté le 2026-12-05.*
- [ ] AC-25.11 : Une exécution qui échoue ne consomme l'autorisation que sur une cible critique. *Ajouté le 2026-12-05.*

**Cas nominaux :**
- Le pilote voit « fusionner la modification X — débloque le déploiement », autorise depuis son téléphone ; la session bloquée par un bug d'outil ne peut pas l'exécuter, une autre session l'exécute sans redemander.

**Edge cases identifiés :**
- Réponse « go pour 2 » sur une liste numérotée : refusée, l'objet doit être désigné.
- Deux appareils répondent différemment au même geste avant synchronisation : la première réponse appliquée fait foi, la seconde est signalée au pilote, rien n'est exécuté deux fois. *(Après la synchronisation, hors V1.)*
- Autorisation donnée sur une lecture qui n'est plus à jour : refusée si l'objet ou la commande a changé depuis, avec la raison ; le seul délai de synchronisation n'est pas un motif de refus. *Amendé le 2026-12-05.*

### US-26 : Voir l'état réel de chaque session, et les lancer
*Périmètre : V1.*

**En tant que** pilote d'agents, **je veux** voir l'état réel de chaque session d'agent — active, en attente d'une permission, en attente de moi, arrêtée — et le modèle qui la fait tourner, **afin de** savoir sans aller voir qu'une session est bloquée.

**Acceptance Criteria :**
- [ ] AC-26.1 : L'état affiché de chaque session est lu dans l'outil d'exécution de l'agent, jamais déduit de l'absence de notification.
- [ ] AC-26.2 : Une session bloquée sur une demande de permission est signalée au pilote en moins d'une minute, même si elle tourne en arrière-plan.
- [ ] AC-26.3 : Pour chaque session, le pilote voit son chantier, son rôle et le modèle assigné.
- [ ] AC-26.4 : Une session arrêtée mais encore présente sur la machine est listée comme telle.
- [ ] AC-26.5 : Le pilote lance une session depuis l'outil (chantier, rôle, copie de travail, bac à sable ou non, à son choix), à travers un adaptateur par outil d'agents (Claude Code d'abord) ; une règle que l'outil d'agents ne permet pas de tenir est affichée comme seulement surveillée. *Ajouté le 2026-12-05 ; bac à sable au choix ajouté à l'itération 3.*
- [ ] AC-26.6 : Une session lancée par l'outil a accès, par défaut et sans réglage, à la mémoire du projet de son chantier (US-35), et à elle seule ; ses connaissances y portent son identité de session. *Ajouté le 2026-12-05 (B12).*

**Cas nominaux :**
- Une session en arrière-plan attend une permission depuis deux minutes ; le pilote en est averti alors que l'outil d'agents la présentait comme occupée.

**Edge cases identifiés :**
- Outil d'exécution qui n'expose pas l'état réel, ou dernier état trop ancien : la session est affichée « état inconnu », jamais « active ».

### US-27 : Reprendre où on en était après un redémarrage
*Périmètre : V1.*

**En tant que** pilote d'agents, **je veux** retrouver après un redémarrage (machine, coupure, contexte effacé) l'état complet des gestes et des sessions, et reprendre sur une simple demande « où en étions-nous », **afin de** ne rien perdre de ce qui était en cours.

**Acceptance Criteria :**
- [ ] AC-27.1 : Après redémarrage, la pile, les autorisations données et l'état connu des sessions sont retrouvés sans saisie (AC-1.4).
- [ ] AC-27.2 : Une session reprise sous un nouvel identifiant est rattachée à ses gestes et à son chantier ; aucun geste n'est orphelin du fait de la reprise.
- [ ] AC-27.3 : La demande « où en étions-nous » renvoie ce qui reste et ce qui attend le pilote, sans ce qui est fait.

**Cas nominaux :**
- La machine redémarre en pleine journée ; à la reprise, les trois gestes en attente et les sessions qui les attendent sont là.

**Edge cases identifiés :**
- Session reprise sans lien retrouvable avec l'ancienne : ses gestes sont affichés en alerte « session introuvable », le pilote peut les rattacher.

#### D.2 — Ressources

### US-28 : Savoir ce que chaque chantier a créé, et le rendre à sa fin
*Périmètre : V1.*

**En tant que** pilote d'agents, **je veux** que l'outil sache tout ce que chaque chantier a créé sur ma machine (copies de travail, conteneurs, images et volumes, caches de construction, sessions arrêtées) et le rende à la fin du chantier, **afin de** ne plus trier à la main des dizaines de gigaoctets.

**Acceptance Criteria :**
- [ ] AC-28.1 : Pour chaque chantier, le pilote voit la liste de ce qu'il a créé et l'espace disque occupé.
- [ ] AC-28.2 : À la fin d'un chantier, ce qu'il a créé est rendu sans tri manuel (voir Questions ouvertes D pour la part automatique).
- [ ] AC-28.3 : Rien qui contient un travail non sauvegardé ailleurs (modification non poussée, donnée non exportée) n'est rendu sans l'accord explicite du pilote (RG-7).
- [ ] AC-28.4 : Ce qui a été créé hors de tout chantier connu est listé à part, jamais rendu automatiquement.
- [ ] AC-28.5 : Le pilote voit l'espace total occupé par les ressources des chantiers, et celui libéré à chaque fin de chantier.

**Cas nominaux :**
- Un chantier se termine par une fusion ; ses deux copies de travail, son projet de conteneurs et ses sessions arrêtées sont rendus ; le pilote voit « 6 Go libérés ».

**Edge cases identifiés :**
- Ressource partagée par deux chantiers : rendue seulement quand le dernier se termine.
- Chantier abandonné sans fin déclarée : signalé au-delà d'une durée d'inactivité à fixer en spécification, une question est posée. *(Après la V1.)*

### US-29 : Un seul écrivain par ressource partagée
*Périmètre : AC-29.1 en V1 ; le reste après la V1, ébauche.*

**En tant que** pilote d'agents, **je veux** que deux sessions ne puissent jamais écrire en même temps dans la même ressource (copie de travail d'un dépôt, environnement, fichier d'état partagé), et voir qui tient chaque ressource, **afin d'**éviter que des sessions parallèles se piétinent.

**Acceptance Criteria :**
- [ ] AC-29.1 : Deux sessions qui travaillent sur le même dépôt n'utilisent jamais la même copie de travail.
- [ ] AC-29.2 : Une ressource partagée n'a qu'un seul écrivain à la fois ; une seconde session qui veut y écrire attend ou est refusée, jamais en silence.
- [ ] AC-29.3 : Pour chaque ressource tenue, le pilote voit qui la tient, quoi, depuis quand et pourquoi elle est encore tenue.
- [ ] AC-29.4 : Une ressource tenue par une session arrêtée est signalée au pilote, qui peut la libérer.

**Cas nominaux :**
- Deux sessions travaillent sur le même dépôt : chacune a sa copie ; la seconde qui veut modifier le fichier d'état partagé attend que la première l'ait rendu.

**Edge cases identifiés :**
- Session tenant une ressource depuis plus longtemps qu'un seuil à fixer : signalée, rien n'est libéré sans le pilote.

#### D.3 — Consommation

### US-30 : Un modèle par rôle, posé une fois
*Périmètre : V1 (modèles de repli : US-31).*

**En tant que** pilote d'agents, **je veux** déclarer une fois quel modèle et quel niveau de réflexion servent chaque rôle (lecteur, codeur, relecteur, décideur…), et que chaque session l'applique, **afin de** garder le modèle coûteux pour décider et raisonner sur la spécification, et le reste sur des modèles peu coûteux.

**Acceptance Criteria :**
- [ ] AC-30.1 : Le pilote déclare, pour chaque rôle, un modèle et un niveau de réflexion ; la déclaration vaut pour toutes les sessions.
- [ ] AC-30.2 : Une session reçoit le modèle de son rôle à son lancement (AC-26.5), sans réglage propre ; le pilote voit pour chaque session le modèle effectivement utilisé (AC-26.3). *Amendé le 2026-12-05.*
- [ ] AC-30.3 : Une session dont le modèle effectif diffère de celui de son rôle est signalée.
- [ ] AC-30.4 : Le niveau de réflexion peut être ajusté pour une tâche donnée sans changer la déclaration du rôle.
- [ ] AC-30.5 : Les modèles déclarés peuvent venir de fournisseurs différents (RG-5). *(Après la V1.)*

**Cas nominaux :**
- Le pilote assigne un modèle peu coûteux aux lecteurs et codeurs, le modèle le plus capable au décideur ; une nouvelle session de relecture démarre avec le modèle des relecteurs.

**Edge cases identifiés :**
- Rôle sans déclaration : la session démarre avec un modèle par défaut affiché comme tel, et le pilote est averti.
- Modèle déclaré indisponible : comportement d'US-31.

### US-31 : Voir venir les limites, et que le travail continue sans moi
*Périmètre : juste après la V1.*

**En tant que** pilote d'agents, **je veux** voir venir les limites d'usage et de coût avant qu'elles ne bloquent mes sessions, et que le travail continue sans moi quand l'une d'elles est atteinte, **afin de** ne pas retrouver des sessions arrêtées faute de quota.

**Acceptance Criteria :**
- [ ] AC-31.1 : Le pilote voit, pour chaque fournisseur, sa consommation courante face à chaque limite connue, et le moment estimé où elle sera atteinte au rythme actuel.
- [ ] AC-31.2 : Le pilote est averti avant qu'une limite soit atteinte (seuil à fixer en spécification), pas seulement après.
- [ ] AC-31.3 : Quand une limite est atteinte, une session poursuit sur un autre modèle autorisé pour son rôle, ou attend la fin de la limite puis reprend d'elle-même, sans action du pilote (voir Questions ouvertes D).
- [ ] AC-31.4 : Chaque bascule ou mise en attente est visible : quelle session, quel modèle avant et après, jusqu'à quand.

**Cas nominaux :**
- À 80 % de sa limite, le pilote est averti ; la limite est atteinte une heure plus tard, deux sessions de codeur basculent sur le modèle de repli de leur rôle, la session de décideur attend et reprend à la levée de la limite.

**Edge cases identifiés :**
- Aucun modèle de repli et limite levée seulement dans plusieurs jours : la session attend, le pilote est averti une fois.
- Fournisseur qui n'expose pas sa limite : la consommation est affichée sans estimation, marquée comme telle.

#### D.4 — Cycle C-TDD imposé

### US-32 : Un cycle C-TDD imposé et suivi pour chaque chantier
*Périmètre : V1.*

**En tant que** pilote d'agents, **je veux** que chaque chantier suive le cycle C-TDD (par défaut celui que j'ai réglé dans l'outil, sinon besoin, spécifications, avocat du diable, plan, code, revue) et qu'une phase ne s'ouvre qu'une fois la précédente validée, **afin que** le cycle tienne par l'outil et non par la bonne volonté de l'agent.

**Acceptance Criteria :**
- [ ] AC-32.1 : Le pilote voit pour chaque chantier sa phase courante et l'état des phases passées.
- [ ] AC-32.2 : Une phase ne peut pas démarrer tant que la précédente n'est pas validée ; une tentative est refusée avec la raison.
- [ ] AC-32.3 : La validation d'une phase qui l'exige revient au pilote sous forme de geste (US-22).
- [ ] AC-32.4 : Les mesures de chaque phase (durée, consommation) sont conservées par chantier. *(Après la V1.)*
- [ ] AC-32.5 : Le pilote, et lui seul, peut amender la liste des phases d'un chantier en cours de route ; cette liste est gardée dans l'outil, jamais lue dans un fichier de la branche du chantier. *Ajouté le 2026-12-05, précisé à l'itération 3.*
- [ ] AC-32.6 : Un chantier se termine quand la dernière phase de sa liste est validée et sa modification fusionnée ; une fusion faite avant, hors de l'outil, termine le chantier « hors cycle » avec une alerte. *Ajouté le 2026-12-05.*

**Cas nominaux :**
- Une session de codeur est lancée alors que le plan n'est pas validé : refusé ; le pilote reçoit le geste « valider le plan du chantier X ».

**Edge cases identifiés :**
- Retour arrière (revue qui renvoie aux spécifications) : la phase rouverte et celles qui en dépendent repassent à valider, l'historique est conservé.

### US-33 : Les règles de la spécification vérifiées pour de vrai
*Périmètre : hors V1 (le compilateur n'a pas encore de dépôt).*

**En tant que** pilote d'agents, **je veux** que les règles d'une spécification (invariants, propriétés) soient changées en contraintes exécutables qui conditionnent la validation des phases, **afin que** ces règles soient vérifiées et non seulement données en consigne à l'agent.

**Acceptance Criteria :**
- [ ] AC-33.1 : Les règles de la spécification d'un chantier sont vérifiées par le compilateur C-TDD existant de l'utilisateur, repris et non réécrit.
- [ ] AC-33.2 : La phase code d'un chantier ne peut pas être validée tant qu'une règle vérifiable de sa spécification échoue ; le pilote voit la règle en échec.
- [ ] AC-33.3 : Une règle que le compilateur ne sait pas vérifier est listée comme non vérifiée, sans bloquer.

**Cas nominaux :**
- La spécification déclare un invariant ; le code d'un agent le viole ; la phase code reste ouverte et le pilote voit l'invariant fautif.

**Edge cases identifiés :**
- Compilateur indisponible : la validation de la phase code est suspendue et signalée, jamais accordée par défaut.

#### Questions ouvertes — Partie D
- **QD-1 — Affichage des gestes un par un.** Les douleurs 1, 2, 3 et 5 (un geste et une question à la fois, question en attente épinglée, pile triée consultable à la demande, saut de file annoncé, ce qui est fait renvoyé au récapitulatif du soir) relèvent de l'ordre et de l'affichage, donc du planning. Faut-il ajouter une US à la partie B ? *Recommandation : oui, une US « traiter mes gestes un par un » dans la partie B, écrite au cycle de la première story du module agents : le planning ordonne (décision du 2026-12-05), et sans elle la bande reconstruite n'a pas de vue.*
- **QD-2 — Seconde source dès la première story.** AC-21.2 exige une source autre que Claude Code. Laquelle ? *Recommandation : des gestes déposés par n'importe quel agent via la ligne de commande et le serveur d'outils du socle (US-3, US-4) ; c'est déjà prévu, ne coûte presque rien et prouve dès le départ que le module ne dépend pas de Claude Code.*
- **QD-3 — Part automatique de la restitution des ressources.** B3 demande de rendre sans tri manuel, RG-6 dit que l'utilisateur arbitre. *Recommandation : rendre d'office ce qui est prouvé récupérable (fusionné, rien de non poussé, session arrêtée) et regrouper le reste en une seule question, comme le « déjà fait ? » d'AC-23.2.*
- **QD-4 — Bascule de modèle sans le pilote.** Changer de modèle change coût et qualité. *Recommandation : basculer seulement vers un modèle de repli déclaré à l'avance pour le rôle (US-30) ; sans repli déclaré, attendre et reprendre. Le pilote décide une fois, à la déclaration, pas à chaud.*
- **QD-5 — Place du compilateur C-TDD.** Le module decision diff a déjà un compilateur d'invariants sans IA, et les modules ne dépendent pas l'un de l'autre. *Recommandation : US-33 consomme le verdict du compilateur C-TDD existant comme une source externe (US-20), sans le fusionner avec celui de decision diff ; rapprocher les deux seulement quand ils existent tous les deux.*

#### Traçabilité Douleur → US

| Douleur (fiche §9) | Couverte par |
|---|---|
| 1. Tout arrive en même temps | Module planning (QD-1) ; AC-21.5, AC-21.6 |
| 2. Ne pas cacher la pile, saut de file annoncé | Module planning : US-9, US-13 (QD-1) ; AC-21.4 |
| 3. Seulement ce qui reste | AC-21.5, AC-21.7, AC-27.3 ; récapitulatif du soir : module planning (QD-1, hors-scope B10) |
| 4. Codes et numéros illisibles | AC-21.3 |
| 5. Questions de cadrage en lot, questions en direct une par une | AC-21.6 ; affichage une par une : module planning (QD-1) |
| 6. La pile grossit et ne se ferme jamais | AC-23.1, AC-23.2 |
| 7. Geste périmé qui revient en tête | AC-23.3 |
| 8. « Fait » sur un geste à la main = fait | AC-23.4 |
| 9. Blocage invisible | US-26 (AC-26.1, AC-26.2) |
| 10. Trop de gestes renvoyés à l'humain | US-24 |
| 11. Autorisation déjà donnée mais agent bloqué | AC-25.4 |
| 12. « Fait » → prévenir la session qui porte le sujet | AC-25.6 |
| 13. Autorisation ambiguë | AC-25.5, AC-25.2 |
| 14. Pas de remplissage | AC-22.4, AC-21.4 |
| 15. Les actions de console sans forme | AC-22.2 |
| 16. Agir depuis la vue | AC-25.1 |
| 17. Commandes courtes à coller | AC-22.5 |
| 18. Redémarrages fréquents | US-27 |
| 19. Sessions parallèles sur le même dépôt, copies qui s'accumulent | AC-29.1, US-28 |
| 20. Un seul écrivain par ressource partagée | US-29 |

---

## Règles métier globales
- **RG-1 — Ordre de développement** : socle, puis planning, puis decision diff, puis agents (place exacte dans `04_plan.md`). Aucune story d'un module ne démarre avant que les stories du socle dont elle dépend soient livrées.
- **RG-2 — Indépendance des modules** : un module ne dépend que du socle, jamais d'un autre module. Aucune donnée ni fonction ne passe directement d'un module à l'autre ; les éléments génériques du socle (US-19) sont le seul lieu d'échange : un module y dépose des éléments, un autre les ordonne.
- **RG-3 — Une seule logique, plusieurs surfaces** : chaque règle métier est définie une fois et se comporte à l'identique sur l'ordinateur, le téléphone, la ligne de commande, l'assistant d'IA et, plus tard, l'application installable.
- **RG-4 — Local-first** : les données appartiennent à l'utilisateur et vivent sur ses appareils ; le relais de synchronisation ne fait que recopier.
- **RG-5 — Indépendance vis-à-vis de l'IA** : aucune fonction n'est liée à un fournisseur d'IA particulier ; toute fonction qui n'exige pas d'IA marche sans IA.
- **RG-6 — L'utilisateur arbitre** : l'outil propose, l'utilisateur décide. Aucune situation de conflit (urgence, débordement, invariant candidat, décision d'agent) n'est tranchée sans lui.
- **RG-7 — Pas de perte silencieuse** : aucune action (synchronisation, recalcul, déplacement, import) ne fait disparaître une donnée sans que l'utilisateur puisse le voir et la retrouver.
- **RG-8 — Garde-fou produit** : *retirée le 2026-12-05* (l'outil sert d'abord son auteur). Numéro conservé pour la traçabilité.
- **RG-9 — Ouvert dès le départ** : tout ce qui est décrit dans ce cahier est public, sous licence Apache 2.0. Aucun secret ne doit entrer dans l'historique du dépôt public.
- **RG-10 — Indépendance vis-à-vis de l'outil d'agents** : aucune fonction ne dépend d'un outil d'exécution d'agents particulier, ni de sa liste de tâches, ni de son système d'extensions ; Claude Code est une source parmi d'autres.
- **RG-11 — Par construction, pas par consigne** : une règle du module agents (forme d'un geste, destinataire, autorisation, cycle) est tenue par l'outil ; une consigne donnée à l'agent ne suffit jamais à la satisfaire.
- **RG-12 — L'humain autorise, l'agent exécute** : seul le pilote autorise ; ce qu'il autorise est exactement ce qui lui a été montré ; aucune autorisation n'est déduite d'un silence ou d'une lecture périmée.

## Hors-scope
- Les fonctions Enterprise : auto-hébergement géré, graphe de dépendances entre plusieurs dépôts, export de preuves. Elles vivent hors du dépôt public.
- L'application installable (ordinateur et téléphone) : prévue plus tard, avec la même interface ; ce cahier ne couvre que l'usage par navigateur.
- Module agents : l'isolation des contextes (employeur, personnel, futurs clients), sans aucun passage de données de l'un à l'autre, synchronisation comprise (B11) — prévue en V2.
- Module agents : savoir quel chantier a consommé quoi, pour s'améliorer (B5 b) — plus tard ; seule la consommation par fournisseur et par session est en V1.
- Module agents : les destinataires de gestes qui ne pilotent aucun agent (B2) ; seul le pilote d'agents est visé.
- Module agents : l'ordre des gestes et leur affichage un par un, la planification de la journée, la gestion des interruptions et la priorisation (B9) : portés par le module planning (QD-1).
- Module agents : l'intégration des outils de capture et des rituels existants (interruption, idée, priorité ; plan du jour, plan hebdomadaire, récapitulatif du soir, rétrospective, B10) : à placer au module planning, hors de ce cahier.
- Mémoire partagée (US-35) : la fusion des doublons et la recherche par le sens (AC-35.10) — après la V1 ; une base de données de graphe externe et un moteur de raisonnement — exclus ; la mémoire est faite d'éléments et de relations du socle, vérifiée par des règles simples.
- Mémoire partagée (US-35) : prévenir une session en cours qu'une connaissance qui la concerne vient d'arriver — hors V1 ; une session cherche dans la mémoire quand elle en a besoin, et les sessions peuvent aussi se parler par l'orchestrateur principal.
- Mémoire partagée (US-35) : l'isolation complète entre environnements (B11) reste en V2 ; seule la clé d'environnement (employeur, personnel) de chaque connaissance existe dès la V1.
- Module agents : la livraison des livrables (B9) : aucun module ne la porte encore ; à placer au backlog.
- Module agents : la réécriture du compilateur C-TDD de l'utilisateur ; il est repris tel quel (US-33).
- Le travail en équipe sur le planning : planning partagé, délégation d'éléments, vue d'un manager. Le planning est personnel ; les collègues ne voient que des créneaux occupés.
- La gestion des réunions elles-mêmes (création, invitation, acceptation) : l'outil lit les réunions, il ne les organise pas.
- Le suivi du temps réellement passé (chronométrage).
- Un service de synchronisation opéré par OpenArbitre pour le compte des utilisateurs.
- La correction automatique du code qui viole un invariant : l'outil signale, il ne corrige pas.
- La relecture du code ligne à ligne par une IA : le module decision diff présente des décisions, il ne remplace pas une revue de code.
- La politique de contribution externe (DCO ou CLA) et le choix du nom de domaine : décisions de gouvernance, pas des fonctions.
- La mise en place du dépôt déjà faite : licence, fichier d'exclusion, détection de secrets avant commit. Seule la protection contre l'envoi de secrets côté hébergeur reste à activer (geste de configuration, pas une story).

## Hypothèses
- [HYPOTHÈSE] L'utilisateur solo a un seul agenda professionnel, et l'agenda visé est celui de son employeur, partagé avec ses collègues.
- [HYPOTHÈSE] Les jours travaillés sont du lundi au vendredi ; samedi et dimanche ont une capacité de 0. Quand le lundi est férié, la planification hebdomadaire a lieu le premier jour travaillé.
- [HYPOTHÈSE] Les 7 h 30 de capacité sont une valeur unique pour tous les jours, non réglable dans ce cycle.
- [HYPOTHÈSE] Un événement « journée entière » ou un congé dans l'agenda ramène la capacité du jour à 0 ; une réunion déclinée n'est pas comptée.
- [HYPOTHÈSE] « Petit geste » = élément de moins de 30 minutes.
- [HYPOTHÈSE] « Élément semblable » pour la mémorisation des corrections de durée = même type d'élément et intitulé proche ; la règle exacte est laissée à la spécification.
- [HYPOTHÈSE] Le module planning fonctionne entièrement sans IA, y compris la proposition de durées ; l'IA peut améliorer ces propositions sans être requise.
- [HYPOTHÈSE] Un élément est urgent si l'utilisateur le marque comme tel, ou si son échéance tombe avant le premier jour où il pourrait être placé sans débordement.
- [HYPOTHÈSE] Les données recopiées sur le relais de synchronisation sont illisibles pour quiconque n'est pas l'utilisateur, y compris l'hébergeur du relais.
- [HYPOTHÈSE] Le module decision diff vise d'abord les dépôts hébergés sur GitHub et le langage Python, d'après les outils d'analyse cités dans le cadrage ; d'autres langages suivent.
- [HYPOTHÈSE] Le plan « Startup decision diff » du 2026-10-02, auquel renvoie le cadrage, n'a pas été relu pour ce cahier (introuvable dans le dépôt) ; les US-14 à US-18 sont tirées du seul résumé du cadrage.
- [HYPOTHÈSE] Le « skill d'onboarding » du cadrage est la fonction de proposition d'invariants (US-18), utilisable depuis l'assistant d'IA de l'utilisateur.
- [HYPOTHÈSE] Les seuils chiffrés de la partie D (signalement en moins d'une minute, 30 secondes avant une autorisation de production) reprennent la bande du harnais ; ceux laissés « à fixer en spécification » le sont au cycle de chaque story.
- [HYPOTHÈSE] Un chantier est une unité de travail suivie par un cycle C-TDD, à laquelle se rattachent des sessions, des gestes et des ressources ; sa fin est déclarée (fusion, abandon) ou constatée par le pilote.
- [HYPOTHÈSE] Un projet est déclaré par le pilote (un nom, un environnement, un ou plusieurs dépôts) ; un chantier appartient au projet de son dépôt. La forme exacte est une question de la spec formelle (US-35).
- [HYPOTHÈSE] Une connaissance affirmée par une session sur une branche non fusionnée est « à jour » pour qui lit à une révision où le fichier concerné n'a pas changé depuis ; la révision de référence est une question de la spec formelle (US-35).
- [HYPOTHÈSE] Les règles de sécurité de la bande (empreinte, portée production, https strict, aucun caractère de contrôle, lecture périmée jamais rassurante) sont reprises dans les US-22, US-23 et US-25, renforcées le 2026-12-05 (empreinte de tout ce qui est exécuté, fenêtre de présence, actions du pilote par l'interface seule).

## Questions ouvertes
- **Agenda** : quel(s) fournisseur(s) d'agenda doivent être pris en charge en premier ? Un utilisateur peut-il avoir plusieurs agendas (pro et perso) à cumuler dans le calcul de capacité ?
- **Heures de travail** : une réunion hors des heures de travail (le soir) réduit-elle la capacité du jour ? Faut-il définir une plage horaire de travail pour placer les blocs ?
- **Élément plus long qu'une journée** : un élément de 10 h est-il découpé en plusieurs blocs sur plusieurs jours, ou refusé tant que l'utilisateur ne l'a pas découpé lui-même ?
- **Créneau insuffisant** : si un jour a assez de capacité au total mais aucun créneau continu assez long, l'élément est-il découpé en plusieurs blocs ?
- **Bloc supprimé à la main dans l'agenda** : l'élément repasse-t-il en non planifié, ou est-il considéré comme fait ?
- **Bloc redimensionné à la main** : la nouvelle durée devient-elle la durée de l'élément (et compte-t-elle comme une correction mémorisée) ? Cela entre en tension avec « la pile fait foi pour les durées ».
- **Sujet public par défaut** : quand l'utilisateur n'a pas défini de sujet public, que montre « Focus — <sujet> » ? Un sujet générique, une catégorie, ou l'intitulé (risque de fuite) ?
- **Bloc quotidien des petits gestes** : à quelle heure de la journée se place-t-il ? A-t-il une taille maximale au-delà de laquelle une question est posée ?
- **Questions en attente** : dans quel ordre sont-elles présentées ? Une question non répondue expire-t-elle ?
- **Recalcul** : à quelle heure a lieu le recalcul du matin et la planification du lundi ? Sont-elles réglables ?
- **Conflits de synchronisation** : quelle version est retenue quand deux appareils modifient la même donnée hors ligne (la plus récente ? question à l'utilisateur ?), et quand l'un supprime ce que l'autre modifie ?
- **Import sur une machine non vide** : remplacement, fusion ou refus ?
- **Decision diff — forme des invariants** : quelles familles de règles doivent être exprimables dès la première version (dépendances interdites entre dossiers, fonctions interdites, conventions de nommage…) ?
- **Decision diff — extraction des décisions** : l'extraction des décisions d'une modification (US-16) se fait-elle sans IA, avec IA, ou les deux ? Le cadrage n'exige l'absence d'IA que pour la vérification des invariants.
- **Decision diff — taille** : au-delà de quelle taille une modification est-elle jugée trop volumineuse pour en extraire les décisions, et que fait l'outil alors ?
- **Decision diff — persistance des acceptations** : où vivent les décisions acceptées ou rejetées (dans le dépôt, sur la page de la modification, sur la machine du relecteur) pour que l'écart entre itérations (US-17) soit le même pour tous les relecteurs ?
- **Plan du 2026-10-02** : peut-on joindre le plan « Startup decision diff » au dépôt pour confirmer ou corriger les US-14 à US-18 avant la spécification ?

## Arbitrages de Quentin (2026-11-02)

Réponses aux questions ouvertes qui touchent l'architecture ou la découpe. Elles font foi.

- **Stockage** : SQLite local (rusqlite côté natif). SQLite dans le navigateur (PWA en WASM, OPFS) est à valider par un spike avant d'en dépendre.
- **Conflits de synchronisation** : la dernière écriture gagne, champ par champ, selon une horloge par champ. Une suppression est une écriture datée comme une autre : la plus récente l'emporte, suppression ou modification.
- **Import sur une machine non vide** : fusion, par le même mécanisme que la synchronisation. Pas de mode remplacement.
- **Agendas** : plusieurs agendas en lecture (la capacité les cumule), un seul en écriture pour les blocs. Google Calendar d'abord, CalDAV ensuite, derrière la même frontière d'adaptateur. Le socle ne voit jamais une règle de récurrence, seulement des occurrences datées.
- **Decision diff — extraction** : une base structurelle sans IA (tree-sitter : dépendances, API publique, migrations, modules, config), déterministe et utilisable en CI sans clé. L'IA s'y ajoute en option par l'adaptateur du socle ; ses décisions sont marquées « proposé par IA » et ne bloquent jamais.
- **Decision diff — persistance des acceptations** : dans le dépôt, en fichiers versionnés (par ex. `.arbitre/decisions/`), commités avec la PR.
- **Plan du 2026-10-02** : copie de travail dans `.ctdd/cadre/inputs/plan-decision-diff-2026-10-02.md` (hors dépôt public). Il fait référence pour la partie C. Là où il contredit `CADRAGE.md` (Python, MIT, ordre de build), le cadrage l'emporte. Familles d'invariants v1, reprises de ce plan : frontières d'import, usage des types du domaine, appels interdits.

**Renvoyées au cycle de chaque story** (non tranchées ici, ne pas proposer d'option au niveau global) : élément plus long qu'une journée, créneau insuffisant, bloc supprimé ou redimensionné à la main, sujet public par défaut, bloc des petits gestes, ordre et expiration des questions, heure du recalcul, plage de travail, taille maximale d'une modification pour decision diff.

## Arbitrages de Quentin (2026-12-05)

Ils font foi ; source : `.ctdd/cadre/bande-agents-2026-12-05.md`, `.ctdd/cadre/reprise-module-agents.md`.

- OpenArbitre est l'application de gestion du travail agentique ; la bande du harnais en est le premier brouillon.
- Le garde-fou « aucun nouveau module avant 10 entretiens » est retiré (RG-8).
- Un module agents distinct. Le socle porte l'élément générique, la relation « bloque » et les adaptateurs de source (US-19, US-20) ; le module agents porte l'exécution ; le planning trie et pose les questions.
- Ordre dans le module agents : l'adaptateur qui verse les tâches des agents dans la pile du planning, puis ressources, consommation, cycle C-TDD imposé.
- Les besoins B1 à B11 et les 20 douleurs de la fiche sont des exigences. B11 est en V2.

### Réponses aux questions ouvertes de la partie D (2026-12-05)

- **QD-1 :** oui, une US « traiter mes gestes un par un » dans la partie B.
- **QD-2 :** oui, gestes déposés par n'importe quel agent via la ligne de commande et le serveur d'outils du socle.
- **QD-3 :** oui, rendre d'office ce qui est prouvé récupérable et grouper le reste en une question ; les règles de « récupérable » sont **paramétrables et extensibles** (nouvelles sortes de ressources ajoutées sans toucher au cœur).
- **QD-4 :** oui, repli déclaré à l'avance par rôle, sinon attendre et reprendre. Va dans le sens de RG-10 : plusieurs fournisseurs, avec des clés fournies par l'utilisateur (BYOK) en plus.
- **QD-5 :** deux outils séparés pour l'instant. L'app lance le compilateur C-TDD et affiche son verdict par chantier, comme un résultat de CI (source externe, US-20). Il va de la spec vers le code ; decision diff relit une PR déjà faite. Rapprochement possible plus tard s'il vérifie des invariants de dépôt. Le compilateur n'a pas encore de dépôt : ses bases sont posées dans une suite d'articles de Quentin, source à lire avant le cycle d'US-33 : https://quentin209.substack.com/p/are-our-development-methodologies et https://quentin209.substack.com/p/c-tdd-contract-driven-test-development.

### Priorités et parallélisme (2026-12-05)

- Urgent pour le travail de Quentin, dans l'ordre : la priorisation de la journée et des gestes (planning), une pile de gestes fiable (bande refaite), l'état réel des sessions, le ménage des chantiers. Le téléphone vient après.
- **Decision diff n'est pas retardé** : il sert déjà en local, sans téléphone. Les voies avancent en parallèle.
- Le graphe des dépendances entre éléments est **plus riche que la seule relation « bloque »** : d'autres sortes d'arêtes sont attendues, à définir dans la spec formelle avec Quentin.
- La spec formelle (machines à états, graphe des dépendances) est co-écrite avec Quentin et rendue en PDF avec UML avant tout code ; une passe de réglage des définitions d'agents précède l'implémentation autonome.

### Arbitrages de Quentin sur la revue des specs v4 (2026-12-05)

Texte complet dans `05b_da_specs_v4.md`, section finale. Ils font foi et sont reportés ci-dessus (AC marqués « 2026-12-05 ») :
1. OpenArbitre lance les sessions, par un adaptateur par outil d'agents (Claude Code d'abord), sans dépendre d'un seul (AC-26.5, AC-30.2).
2. Preuve de présence sur le modèle de `sudo` (AC-25.9).
3. Surface d'autorisation avant le téléphone : l'interface Leptos/WebAssembly du cadrage, servie en local sur l'ordinateur, avancée dans le plan (AC-25.10, AC-3.1, AC-4.1).
4. Le score ne change le rang qu'à l'insertion et sur « appliquer » (AC-9.6).
5. Un échec consomme l'autorisation seulement sur une cible critique, déclarée par l'utilisateur (AC-22.1, AC-25.11).
6. Périmètre V1 : voir l'en-tête de la partie D.

### Arbitrages de Quentin sur l'itération 2 (2026-12-05)

Texte complet dans `05b_da_specs_v4.md`. Ils font foi et sont reportés ci-dessus (AC marqués « itération 3 ») :
- OpenArbitre exécute lui-même les commandes autorisées, sous bail exclusif ; une copie de travail par session dès la V1 (AC-29.1).
- Modèle de menace : agents semi-fiables ; la sécurité de V1 vise les erreurs et la traçabilité, pas un agent malveillant du même compte (AC-25.9).
- Bac à sable au choix de l'utilisateur, par session (AC-26.5).
- Issue inconnue d'une exécution : relançable sans le pilote sur une cible non critique ; sur une cible critique, le pilote tranche.
- Agents lancés hors d'OpenArbitre acceptés ; leurs gestes peuvent mener à une exécution, toujours par le go du pilote.
- Liste des phases d'un chantier gardée dans l'outil, modifiable par le pilote seul (AC-32.5).
- « Remplacer » reporté après la V1 (AC-19.6) ; pas de synchronisation en V1.

### Arbitrages de Quentin sur l'itération 3 (2026-12-05)

Texte complet dans `05b_da_specs_v4.md` ; règles dans `02_specs.md` :
- Une commande autorisée s'exécute dans la copie de travail de la session, fichiers ignorés compris, si sa révision et ses fichiers suivis n'ont pas bougé depuis le dépôt (Q6 b) ; sinon la session redépose et le pilote redonne un go.
- Ménage V1 (US-28) : copies de travail, sessions et projets Docker Compose lancés depuis une copie du chantier ; images et volumes après la V1.
- « Interrompre une exécution » est une action réservée au pilote (AC-25.10).

### Arbitrages de Quentin sur la mémoire partagée (2026-12-05)

Besoin B12 ajouté le 2026-12-05 (US-35, AC-26.6). Ils font foi :
- Pas de base de données de graphe externe : la mémoire réutilise l'élément générique et les relations typées du socle ; une connaissance est une nouvelle sorte d'élément.
- Séparation **TBox / ABox**, du bas vers le haut : les agents affirment librement dans l'ABox, y compris avec des sortes ou relations absentes de la TBox (acceptées, marquées « non typé ») ; une sorte ou relation récurrente est **proposée à la promotion** dans la TBox (domaine, portée, contraintes), sous forme de question dans la pile du pilote ; les changements de TBox sont versionnés.
- Une **petite TBox de départ obligatoire**, nécessaire à la détection des contradictions et à la fraîcheur : classes constat, décision, piège, convention, fichier/composant, session ; relations concerne, contredit, confirme, dérivé_de, provenance. Les contraintes de la TBox (relation à une seule valeur, classes disjointes) alimentent la détection des contradictions. Pas de raisonneur OWL : des règles simples. Les arêtes du socle (`bloque`, `partie_de`) sont décrites dans la même TBox, gelées en V1, pour pouvoir unifier les graphes plus tard.
- Chaque connaissance porte sa provenance (session, outil d'agents, révision, date), sa portée (projet et environnement ; la clé employeur/personnel existe dès la V1, l'isolation complète B11 reste en V2) et ce qu'elle concerne (fichier, composant, dépôt).
- Accès par le serveur d'outils (MCP) et la ligne de commande du socle (chercher, lire, affirmer), pour tout outil d'agents ; chaque session lancée par OpenArbitre reçoit par défaut la mémoire de son projet.
- Amélioration au fil des passages : contradiction détectée → question dans la pile du pilote ; fraîcheur liée au code (un fichier concerné change → « à revérifier », la session suivante confirme ou corrige) ; doublons détectés et fusion proposée.
- **V1** : affirmer, lire, chercher (plein texte SQLite seulement), provenance, portée, fraîcheur, contradiction → question, TBox de départ et proposition de promotion. **Après la V1** : fusion des doublons, recherche sémantique (plongements).
- Inspiration seulement : le modèle du serveur MCP de mémoire de référence (entités, relations, observations).
