# Requirements: ST-41, Shared memory (assert, read, search)

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-41; `01_story.md` US-35 (AC-35.1 to 35.5, 35.9 for withdraw/restore; "Arbitrages de Quentin sur la memoire partagee"); `02_specs.md` SPEC-US-35 (RG-35.1 to 35.7, 35.9 for the derived `untyped` state, 35.15; INV-167 to 173, 175, 177; CONFLIT-28, 30; MANQUE-11); `05b_da_specs_v4.md` memory reservations; `03_archi.md` "Memoire". Code read at `7d54ff7` (ST-37 merged; `Git::fingerprints` still a stub). Written in English. Phase 1 applied by hand: the `story-writer` skill returned instructions only; its rules were followed (business level only, explicit out of scope, marked assumptions), in the ST-37 file layout.

## Context

Parallel agent sessions (35 audits at once) find facts about the same project and today the pilot cross-checks them by hand. This story gives each project a memory: any session or the pilot writes down a piece of knowledge (finding, decision, trap, convention), says which file or component it concerns, and any other session of the same project finds it again by words, with its provenance. Contradictions, vocabulary evolution and freshness against the code are the next story (ST-42).

## Target users

- **An agent session** (any tool, not only Claude): records what it learned, looks for what others learned.
- **The pilot**: reads and writes the same memory; declares the projects and which repositories belong to them.

## User Stories

### US-1 : Record a piece of knowledge, with where it comes from
**As** a session or the pilot, **I want** to record a piece of knowledge about a project, **so that** the other sessions of that project can use it.

**Acceptance Criteria:**
- [ ] AC-1.1 : A finding, decision, trap or convention can be recorded with its kinds, its statement, what it concerns (file, folder, component, whole repository) and links to other knowledge of the same project. Any other session of the project finds it as soon as the author has the confirmation.
- [ ] AC-1.2 : Every piece of knowledge shows who wrote it, with which agent tool, at which code revision (when inside a repository), on which date, and its project and environment (employer or personal). None exists without author, date, project and environment.
- [ ] AC-1.3 : Knowledge recorded by a session OpenArbitre did not launch is marked "provenance not verified". Until sessions are launched by OpenArbitre (ST-38a), every session is in that case.
- [ ] AC-1.4 : A record is all or nothing: an unknown link target, a target in another project, an empty statement, no kind, or an unknown project refuses the whole record and writes nothing.
- [ ] AC-1.5 : A kind or relation outside the base vocabulary is accepted and shown "untyped". A record is never refused for a typing reason.
- [ ] AC-1.6 : A record answers with the three closest pieces of knowledge of the project, for information. Nothing is merged.
- [ ] AC-1.7 : A file, folder or repository can be given an extra kind without a new piece of knowledge; each label has its own author and date and can be withdrawn.

**Cases:**
- Nominal: session 4 records "auth tokens are not refreshed" about `src/auth.rs`; session 12 finds it and sees session 4's provenance.
- Edge: knowledge about the whole repository (convention): found by all sessions of the project.

### US-2 : Find and read knowledge of one project
**As** a session or the pilot, **I want** to search by words, kind or concerned path, **so that** I only get what applies to my project.

**Acceptance Criteria:**
- [ ] AC-2.1 : A search names exactly one project; without it, it is refused and lists the projects. A search never returns knowledge of another project or environment.
- [ ] AC-2.2 : Searching "authentification" finds a statement containing "authentifier". Results are ordered by relevance, at most 20 per page, with a way to get the next page.
- [ ] AC-2.3 : Searching what concerns a folder also finds what concerns a file under it.
- [ ] AC-2.4 : Each result shows kinds, statement, last author with verified or not, and "untyped" when it applies. Reading one piece also shows all its attestations and links.
- [ ] AC-2.5 : No match is an empty answer, not an error. Withdrawn knowledge appears only when asked for.
- [ ] AC-2.6 : "To recheck", "contradicted" and "confirmed" are not computed in this story; a result says "not evaluated" and never shows "up to date" in their place. Filtering on them is refused with the reason.
- [ ] AC-2.7 : The base vocabulary and the refused names can be read from any surface, without a project.

**Cases:**
- Nominal: 1,000 pieces over several projects; a search of one project returns only its own, first 20 by relevance.
- Edge: accents ("securite" finds "sécurité"); a search term of one or two letters.

### US-3 : Withdraw and restore, never erase
**As** a session or the pilot, **I want** to withdraw wrong knowledge and restore it if I was wrong, **so that** it stops misleading without being lost.

**Acceptance Criteria:**
- [ ] AC-3.1 : A withdrawn piece stays readable with who withdrew it and when; it can be restored, also traced. Nothing is physically erased; a full export contains it.
- [ ] AC-3.2 : Any author of the project may withdraw or restore (trace, not permission).
- [ ] AC-3.3 : A session that withdraws knowledge attested by the pilot raises an alert visible to the pilot in the reading; no new channel.

### US-4 : The pilot declares the projects
**As** the pilot, **I want** to declare a project, its environment and its repositories, **so that** knowledge has a project to belong to.

**Acceptance Criteria:**
- [ ] AC-4.1 : A project has a name, an environment and one or more repositories; a repository belongs to at most one project.
- [ ] AC-4.2 : Only the pilot declares or changes projects, through the interface; no session, CLI or agent tool can. Any caller can list them.
- [ ] AC-4.3 : Knowledge keeps the environment it was recorded with, even if the project is changed afterwards.

### US-5 : Knowledge is never work
**As** the pilot, **I want** knowledge never to appear in my stack, counts or score, **so that** 1,000 pieces do not drown my gestures.

**Acceptance Criteria:**
- [ ] AC-5.1 : Knowledge is in no stack, never playable or blocked, in no count of active items, and cannot be linked by "blocks" or "part of".
- [ ] AC-5.2 : With 1,000 pieces recorded, the display time of the stack and of a search is measured, and the threshold above which a derived projection is needed is fixed.
- [ ] AC-5.3 : The actions of this story are offered by the command line and the tool server; only the project declaration is pilot-only.

## Business rules

- A project is the scope: knowledge, links and searches never cross two projects. One search, one project.
- A record never changes after being written; withdrawing, restoring and labels add records.
- No AI in search; words only (meaning-based search and duplicates: after V1).

## Out of scope

- Confirm and correct, contradictions and their questions, freshness against file content, promotion of recurring kinds, vocabulary changes by the pilot, "compatible" pairs, a launched session receiving its project's memory (ST-42).
- Identity of launched sessions that makes provenance "verified" (ST-38a); restricting a launched session to its project (RG-26.7).
- Merging duplicates, search by meaning, isolation by environment (V2).
- Screens for the memory (CLI and tool server only here).

## Assumptions

- [HYPOTHESE] Withdraw/restore by any author and "alert without new channel" follow the frame as written.
- [HYPOTHESE] The statement is plain text of bounded size; the bound is fixed in the specs.
- [HYPOTHESE] The base vocabulary is a built-in version 1, read-only, in this story; stored versions come with ST-42.
- [HYPOTHESE] A caller outside any repository can still record (revision absent).

## Open questions

- Q-ST41-1 : split of surfaces (confirm, correct) and derived states between ST-41 and ST-42: `arbitrations.md`.
- Q-ST41-2 : real file fingerprints at write time in this story: `arbitrations.md`.
