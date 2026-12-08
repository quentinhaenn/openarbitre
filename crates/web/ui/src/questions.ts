// Memory questions and alerts on the Knowledge screen (ST-69). No I/O here.
import { list, str, strings, type Obj } from './api.ts'

export const QUESTION_NEEDS: Record<"list" | "show" | "answer" | "seen" | "confirm" | "correct", string[]> = { list: ['arbitre.memory.question.list'], show: ['arbitre.memory.question.show'], answer: ['arbitre.memory.answer'], seen: ['arbitre.memory.seen'], confirm: ['arbitre.memory.confirm'], correct: ['arbitre.memory.correct'] }

export type Question = { id: string; kind: string; key: string; state: string; sort?: string; domain: string[]; codomain: string[]; first?: string; second?: string; motif?: string }

/** The open questions of `question.list`; a row without id or key is dropped. */
export const toQuestions = (d: Obj): Question[] =>
  list(d, 'questions').flatMap((o) =>
    str(o, 'id') && str(o, 'key')
      ? [{ id: str(o, 'id')!, kind: str(o, 'kind') ?? '', key: str(o, 'key')!, state: str(o, 'state') ?? 'open', sort: str(o, 'sort'), domain: strings(o, 'domain'), codomain: strings(o, 'codomain'), first: str(o, 'first'), second: str(o, 'second'), motif: str(o, 'motif') }]
      : [],
  )

const classes = (xs: string[]) => (xs.length ? xs.join(', ') : 'any')

/** The proposed shape of a promotion, in words; empty for a contradiction. */
export const proposal = (q: Question): string =>
  q.kind !== 'promotion' ? '' : q.sort === 'relation' ? `Proposed: a relation from ${classes(q.domain)} to ${classes(q.codomain)}.` : `Proposed: a ${q.sort ?? 'class'}.`

const ALERT: Record<string, string> = {
  user_knowledge_withdrawn: 'A session withdrew a note you confirmed.',
  user_knowledge_corrected: 'A session corrected a note you confirmed.',
  user_edge_retired: 'A session retired a link you confirmed.',
}

/** The alert of a note (`alert`, `alert_seen`), in words; `null` without alert. `seen` hides the button. */
export const alertOf = (o: Obj): { text: string; seen: boolean } | null => {
  const a = str(o, 'alert')
  return a ? { text: ALERT[a] ?? a, seen: o.alert_seen === true } : null
}

/** The corrected statement to send; `null` when empty (refused in the page). */
export const statementOf = (typed: string): string | null => typed.trim() || null

export const CONFIRM_NOTE = 'Confirm attests the note as read on the default branch.'

export const NOTE_KINDS = ['finding', 'decision', 'trap', 'convention'] as const
export const NOTE_MAX = 2000

/** The input of `arbitre.memory.assert` from the form; `null` while the text is blank or over the limit. `files`: one `<repo>:<path>` per line, optional. */
export const assertInput = (project: string, kind: string, typed: string, files: string) => {
  const statement = statementOf(typed)
  return statement && [...statement].length <= NOTE_MAX ? { project, kinds: [kind], statement, concerns: files.split('\n').map((f) => f.trim()).filter(Boolean), links: [] } : null
}

/** Statements shown for a question in one environment, by project (`question.show`). */
export const toExamples = (d: Obj): { project: string; statements: string[] }[] =>
  list(d, 'examples').flatMap((o) => (str(o, 'project') ? [{ project: str(o, 'project')!, statements: strings(o, 'statements') }] : []))

/**
 * [first, second] statements when they can be told apart: an explicit pair shown in one project
 * (ids are listed in order, first id first). Edge motifs and pairs split across projects or
 * environments give `null`: the server does not say which statement is which (crates/memory, Full zone).
 */
export const sidesOf = (q: Question, ex: { project: string; statements: string[] }[]): [string, string] | null =>
  q.motif === 'explicit' && ex.length === 1 && ex[0].statements.length === 2 ? [ex[0].statements[0], ex[0].statements[1]] : null

export const SIDES_UNKNOWN = 'The statements of each side cannot be told apart here: only Both is offered.'
