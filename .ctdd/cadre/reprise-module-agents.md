# Reprise : module « agents » (cadrage du 2026-12-05)

Prompt à donner tel quel à la session de travail sur ce dépôt.

---

On reprend le cadrage du module « agents » d'OpenArbitre. La source est
`.ctdd/cadre/bande-agents-2026-12-05.md` ; lis-la en entier avant toute chose,
puis `CADRAGE.md`, `.ctdd/cadre/04_plan.md` (v3) et `.ctdd/cadre/backlog.md`.

**Ce qui est acquis (ne pas rouvrir) :**
- OpenArbitre est l'app de gestion agentique ; la bande du harnais en est le
  premier jet.
- Le garde-fou « aucun nouveau module avant 10 entretiens » est retiré.
- Un module « agents » à part. Le socle porte l'élément générique (geste,
  décision, engagement), la relation « bloque » et les adaptateurs de source ;
  le module agents porte l'exécution (chantiers et cycle C-TDD, état des
  sessions, modèle par rôle, ressources, consommation LLM) ; le module planning
  trie et pose les questions.
- Ordre dans le module agents : d'abord l'adaptateur qui verse les tâches des
  agents dans la pile du planning (la bande refaite), puis ressources,
  consommation, cycle C-TDD imposé.
- Les besoins B1 à B11 et les 20 douleurs de la fiche sont des exigences, pas
  des suggestions. B11 (cloisonnement des contextes) est en V2.

**À faire, dans cet ordre, une étape validée avant la suivante :**
1. Reporter les décisions dans le dépôt : `CADRAGE.md` (retrait du garde-fou,
   module agents dans le tableau d'architecture et l'ordre de développement),
   `backlog.md` (une entrée BL-2 « module agents » au format de BL-1, besoins
   bruts seulement). Une PR, rien d'autre dedans.
2. Placer le module agents dans `04_plan.md` au prochain recalibrage : voie,
   dépendances au socle (élément générique et relation « bloque » partagés
   avec BL-1), première story.
3. Mener le cycle C-TDD complet de la première story dans
   `.ctdd/stories/ST-xx/` : story → specs → archi → plan → avocat du diable →
   squelette → implémentation → revue. Mesures dans `state.json` comme les
   autres stories.

**Comment travailler avec moi :**
- Besoins d'abord, options ensuite, puis avocat du diable, puis décision. Pas
  de solution préchoisie dans une question.
- Une question par message, en clair, sans codes (pas de « B4 » ni « L1-L5 »
  dans les messages, seulement dans les fichiers).
- Rien de codé avant mon accord sur le plan de la story.
- Ce qui est fait ne m'est pas montré en cours de route ; seulement ce qui
  reste et ce qui m'attend.
- Une PR assez bonne part telle quelle ; le reste va dans une PR de suite
  ouverte aussitôt.
