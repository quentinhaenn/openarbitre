# Requirements: ST-42, Shared memory (vocabulary, contradictions, freshness)

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-42; `01_story.md` US-35 (AC-35.6 to 35.9) and US-26 (AC-26.6); `02_specs.md` SPEC-US-35 (RG-35.8 to 35.14, RG-35.15 for the user-knowledge alert; INV-174 to 176; PROP-59 to 62; matrix rows 6 to 17, 21, 23 to 33) and RG-26.7 (INV-178, matrix rows 12, 13 of US-26); `05b_da_specs_v4.md` (Q-M1, Q-M3, Q-M4, K-2, K-10, K-11, K-14); `.ctdd/stories/ST-41/` (what exists). Code read at `71ed474` (ST-41 and ST-38a merged). Written in English. Phase 1 applied by hand: the `story-writer` skill returned instructions only; its rules were followed (business level only, explicit out of scope, marked assumptions), in the ST-41 file layout.

## Context

ST-41 gave every project a memory that sessions write to and search, but the memory does not yet improve with use. Two sessions can state opposite things and nobody notices; a statement about a file stays "not evaluated" even after the file changed; sessions invent names for the same kind of thing (a "debt", a "tech_debt") and the pilot never learns it; and a session started by OpenArbitre has to be told by hand which project it works on. This story makes the memory correct itself with the pilot as arbiter: contradictions and recurring names become questions in the pilot's stack, freshness is read against the real content of the files, and a launched session gets its project's memory without setup.

## Target users

- **The pilot**: answers the questions the memory raises (which of two statements holds, whether a recurring name joins the vocabulary), edits the vocabulary, and is warned when a session touches what the pilot wrote.
- **An agent session**: reads which statements are contradicted or to recheck, confirms or corrects them, reads the vocabulary, and, when launched by OpenArbitre, works in its project's memory only.

## User Stories

### US-1 : The vocabulary grows from what sessions actually write
**As** the pilot, **I want** a recurring unknown kind or relation to come to me as one question, **so that** the shared vocabulary follows the real work without me watching the memory.

**Acceptance Criteria:**
- [ ] AC-1.1 : When a kind or relation outside the vocabulary has been used by at least N distinct trusted authors of one project (the pilot, or sessions OpenArbitre launched; N fixed in the specs), one question "add it to the vocabulary?" reaches the pilot's stack. There is never more than one open question per name, even if several projects reach the threshold.
- [ ] AC-1.2 : The question carries only the proposed definition (name, what it links, constraints). Its examples are computed when the pilot looks, from the pilot's current environment, and are never stored.
- [ ] AC-1.3 : Accepting adds the entry as a new version of the vocabulary (domain, codomain and constraints adjustable first); knowledge that used the name stops being "untyped" without being rewritten. Refusing records the name as refused: it is never proposed again and is listed to sessions.
- [ ] AC-1.4 : If the name falls below the threshold before the answer (knowledge withdrawn), the question disappears as "moot", traced, and does not come back until a new distinct author uses the name.
- [ ] AC-1.5 : Every version of the vocabulary stays readable. The starting entries cannot be changed or removed; the pilot can change or remove an entry added later (new version); a removed name becomes refused.

**Cases:**
- Nominal: three launched sessions each write a "debt" finding; the pilot sees one question with examples, accepts; the three findings are no longer "untyped".
- Edge: the same name reaches the threshold in an employer project then a personal one: still one question; opened from the personal environment it shows no employer example.

### US-2 : Contradictions are questions, never silent
**As** the pilot, **I want** two active statements that contradict each other to come to me as one question, **so that** sessions stop acting on opposite facts.

**Acceptance Criteria:**
- [ ] AC-2.1 : Contradictions come from three situations only: a statement explicitly marked "contradicts" another; a relation the vocabulary says has one value given two different values; a kind pair the vocabulary says is exclusive given to the same file or component. Two statements that agree (same value) never contradict.
- [ ] AC-2.2 : Each contradiction is one open question; while it is open, both statements are shown "contradicted" to every session that reads them. The result does not depend on which session wrote first.
- [ ] AC-2.3 : The pilot can keep one side (the other is withdrawn), keep both ("both hold": that pair is never raised again for that situation), or leave it open.
- [ ] AC-2.4 : If a session withdraws or corrects one of the two, the question closes as "lifted by <who>", with an alert; it is never shown as "decided".
- [ ] AC-2.5 : A vocabulary change that makes a contradiction disappear closes its question "lifted by the pilot".
- [ ] AC-2.6 : Answering a question already lifted is refused and withdraws nothing.

**Cases:**
- Nominal: two sessions state "minimum version 1.2" and "minimum version 1.4" for one service with a one-value relation: one question; the pilot keeps "1.4".
- Edge: two sessions write the opposite statements at the same moment: one question. Two sessions state "1.4" and "1.4": no question.

### US-3 : Freshness follows the content of the files
**As** a session or the pilot, **I want** a statement about a file to be marked "to recheck" when that file changed, **so that** I do not trust an outdated finding.

**Acceptance Criteria:**
- [ ] AC-3.1 : A statement concerning a file is "to recheck" when the content of that file, as the reader sees it, differs from the content when the statement was last asserted or confirmed; a folder counts as changed when a file under it did. A file now absent (deleted or renamed) is "to recheck".
- [ ] AC-3.2 : The mark does not depend on any commit surviving: after a squash merge, a deleted branch or a removed working copy, a statement about an unchanged file is still "up to date".
- [ ] AC-3.3 : A launched session sees its own working copy, including uncommitted changes; any other reader sees the default branch of the local clone. A sibling reading at the same commit without the author's uncommitted change sees "to recheck".
- [ ] AC-3.4 : A statement concerning no file (whole repository, convention) is never "to recheck" because of code. When the repository cannot be read the answer is "to recheck" with the reason, never "up to date".
- [ ] AC-3.5 : A session can confirm a statement (it becomes up to date again, and "confirmed" once a second distinct trusted author confirmed it) or correct it (a new statement derived from the old one replaces it in one step, no question to the pilot). Confirming a statement whose file is absent from the confirmer's copy is refused and points to "correct".
- [ ] AC-3.6 : A session that withdraws or corrects a statement the pilot attested raises an alert the pilot sees in the reading. Nothing is blocked.

**Cases:**
- Nominal: session 4 states a finding about `src/auth.rs`; the file is edited on the default branch; session 12 reads it "to recheck", confirms from its copy; the finding is up to date and has two authors.
- Edge: the repository is on another volume that is unmounted: "to recheck (repository unreadable)".

### US-4 : A launched session gets its project's memory
**As** the pilot, **I want** a session OpenArbitre launches to find its project's memory ready and to stay inside it, **so that** parallel audits share facts and never leak across projects or environments.

**Acceptance Criteria:**
- [ ] AC-4.1 : A session launched on a repository of a declared project can search, read and write that project's memory without naming the project, and can read the current vocabulary and the refused names.
- [ ] AC-4.2 : Such a session cannot read or write any other project's memory: the attempt is refused.
- [ ] AC-4.3 : What the session writes is recorded as verified provenance (launched by OpenArbitre) with the head of its own working copy read by OpenArbitre.
- [ ] AC-4.4 : A repository belonging to no project launches a session without memory, and the pilot is told "no project for this repository" at launch.
- [ ] AC-4.5 : A tool that cannot wire the memory into its sessions has this rule shown as "watched"; the session keeps the command line.

**Cases:**
- Nominal: a session on repository R of project A searches without a project name and gets A's knowledge; naming project B is refused.
- Edge: repository R moves from project A to project B between two launches: the new session is bound to B, the old one keeps A until it ends.

## Business rules

- The vocabulary is one for the whole installation: it holds definitions only, never a statement, a file name or an example.
- Contradiction, "to recheck", "confirmed", "untyped" and "contradicted" are derived at reading; only the questions (and their answers) are stored.
- A question is written in the same step as the write that raised it; no write leaves a contradiction without its question.
- Only trusted authors (the pilot, launched sessions) count towards a promotion or a confirmation; a session OpenArbitre did not launch can still write, read and withdraw.
- The pilot answers questions through the interface only; no session or CLI can answer, change the vocabulary or declare a project.

## Out of scope

- Grouping questions under a parent, or a threshold counted over distinct work items instead of authors (Q-M2: refused, an early flood of questions is accepted). [see arbitrations A-4 for the one row of the frame that still groups]
- Finer freshness than the whole file (line range, symbol): backlog BL-5, to design once this story shows how noisy file grain is.
- Duplicate detection and merge, search by meaning (after V1).
- Screens for questions and vocabulary (the stack shows the question; ST-45 and the interface stories own the screens; here CLI and tool server, plus the pilot-only actions the interface will call).
- Isolation by environment as a security boundary (V2); the environment only decides which examples a question shows.
- Anything that stops a session from writing (no blocking): alerts only.

## Assumptions

- [HYPOTHESE] N (distinct trusted authors to raise a promotion) is a setting with default 3 (AMB-42 "proposed 3, to fix in the story").
- [HYPOTHESE] "The pilot's current environment" for question examples is given by the caller of the reading (the interface passes it); no global environment setting exists yet.
- [HYPOTHESE] Project repositories are declared as paths of local clones; an entry that is not a readable directory makes freshness answer "to recheck (repository unreadable)".
- [HYPOTHESE] The "default branch" of a clone is its remote default when set, otherwise its checked-out head (ST-41 adapter behaviour).
- [HYPOTHESE] An alert about the pilot's knowledge is read in the reading (no new channel), as in ST-41.

## Open questions

All in `arbitrations.md`: A-1 (who counts as a trusted author), A-2 (value of N), A-3 (how the pilot answers questions), A-4 (grouping of contradiction questions), A-5 (how a launched session receives the vocabulary), A-6 (repository entries and freshness), A-7 (story size), A-8 (surfacing of alerts).
