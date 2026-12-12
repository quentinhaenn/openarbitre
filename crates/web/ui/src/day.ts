// The day proposal of Today: pure mappers and rules, no DOM (ST-13, `.ctdd/stories/ST-13/`). Tested by day.test.ts. Days only, never times (A-1).
import { list, num, str, strings, type Obj, type Result } from './api.ts'
import { outcomeLine } from './card.ts'
import { hm } from './model.ts'
import { dayLabel } from './week.ts'

export type Load = { load: number; over: number }
export type DayLine = { id: string; title: string; duration: number; why: string; from?: string; to?: string }
export type Option = { key: string; label: string }
export type Question = { id: string; title: string; options: Option[]; state: string }
export type Warning = { id: string; title: string; duration: number; reason: string }
export type DayProposal = {
  date: string
  agenda: string
  capacity: number
  before: Load
  after: Load
  free: number
  stay: DayLine[]
  moves: DayLine[]
  questions: Question[]
  warnings: Warning[]
  changes: string[]
}

const load = (o: Obj, k: string): Load => {
  const l = (o[k] && typeof o[k] === 'object' ? o[k] : {}) as Obj
  return { load: num(l, 'load') ?? 0, over: num(l, 'over') ?? 0 }
}

const line = (o: Obj): DayLine[] => {
  const id = str(o, 'id')
  const title = str(o, 'title')
  return id && title ? [{ id, title, duration: num(o, 'duration') ?? 0, why: str(o, 'why') ?? '', from: str(o, 'from'), to: str(o, 'to') }] : []
}

/** `plan.arbitrate`; null when the answer is not a day proposal. */
export function toDayProposal(o: Obj): DayProposal | null {
  const date = str(o, 'date')
  const capacity = num(o, 'capacity')
  if (!date || capacity === undefined) return null
  return {
    date,
    agenda: str(o, 'agenda') ?? 'none',
    capacity,
    before: load(o, 'before'),
    after: load(o, 'after'),
    free: num(o, 'free') ?? 0,
    stay: list(o, 'stay').flatMap(line),
    moves: list(o, 'moves').flatMap(line),
    questions: list(o, 'questions').flatMap((q) => {
      const id = str(q, 'id')
      const title = str(q, 'title')
      if (!id || !title) return []
      const options = list(q, 'options').flatMap((x) => (str(x, 'key') && str(x, 'label') ? [{ key: str(x, 'key')!, label: str(x, 'label')! }] : []))
      return [{ id, title, options, state: str(q, 'state') ?? 'new' }]
    }),
    warnings: list(o, 'warnings').flatMap((w) => {
      const l = line(w)[0]
      return l ? [{ id: l.id, title: l.title, duration: l.duration, reason: str(w, 'reason') ?? '' }] : []
    }),
    changes: strings(o, 'changes'),
  }
}

/** The reason of a line in words; a slipped item says its old day. */
export function whyWords(l: Pick<DayLine, 'why' | 'from'>): string {
  switch (l.why) {
    case 'urgent': return 'Urgent'
    case 'slipped': return l.from ? `Slipped from ${dayLabel(l.from)}` : 'Slipped'
    case 'new': return 'New'
    case 'planned': return 'Planned for today'
    default: return l.why
  }
}

export const warningWords = (w: Pick<Warning, 'reason'>): string =>
  w.reason === 'too_long' ? 'Longer than the room of any day: not planned.' : w.reason === 'no_room' ? 'No room in the next seven days: not planned.' : w.reason

/** "3 h of 5 h, 1 h too much". */
export const loadWords = (l: Load, capacity: number): string => `${hm(l.load)} of ${hm(capacity)}${l.over > 0 ? `, ${hm(l.over)} too much` : ''}`

/** The `<id>@<day>` change a line is bound to (the id may itself hold an `@`); undefined when the line writes nothing. */
export const changeOf = (id: string, changes: string[]): string | undefined => changes.find((c) => c.slice(0, c.lastIndexOf('@')) === id)

export type Row = { id: string; title: string; duration: number; words: string; change?: string }

/** What stays and what moves, each row with its checkable change when it has one. */
export function rows(p: DayProposal): { stay: Row[]; moves: Row[] } {
  const row = (l: DayLine, extra: string): Row => ({ id: l.id, title: l.title, duration: l.duration, words: extra ? `${whyWords(l)} · ${extra}` : whyWords(l), change: changeOf(l.id, p.changes) })
  return {
    stay: p.stay.map((l) => row(l, '')),
    moves: p.moves.map((l) => row(l, l.to ? `moves to ${dayLabel(l.to)}` : '')),
  }
}

/** Unticked changes (all are ticked by default): flipping one. */
export function toggle(off: ReadonlySet<string>, change: string): Set<string> {
  const n = new Set(off)
  if (!n.delete(change)) n.add(change)
  return n
}

/** The input of `plan.arbitrate.apply`: exactly the shown changes that are ticked; an empty text means none, never all. */
export const applyInput = (p: DayProposal, off: ReadonlySet<string>) => ({ changes: p.changes.filter((c) => !off.has(c)).join(',') })

/** Questions to show as buttons: only stored, open ones (a `new` one is stored by Apply). */
export const openQuestions = (p: DayProposal): Question[] => p.questions.filter((q) => q.state === 'open')

/** What the Apply control shows: it still works with nothing ticked when it has questions to store. */
export function controls(p: DayProposal, off: ReadonlySet<string>) {
  const ticked = p.changes.filter((c) => !off.has(c)).length
  const fresh = p.questions.filter((q) => q.state === 'new').length
  return {
    ticked,
    fresh,
    canApply: ticked > 0 || fresh > 0,
    label: ticked > 0 ? `Apply (${ticked})` : fresh > 0 ? `Ask ${fresh} question${fresh === 1 ? '' : 's'}` : 'Apply',
  }
}

const n = (k: number, one: string, many: string) => `${k} ${k === 1 ? one : many}`

/** What to say after Apply (the screen re-reads in every case). */
export function applyOutcome(r: Result): { ok: boolean; text: string } {
  if (r.ok) {
    const parts = [
      [num(r.data, 'planned') ?? 0, 'task planned', 'tasks planned'],
      [num(r.data, 'asked') ?? 0, 'question asked', 'questions asked'],
      [num(r.data, 'retired') ?? 0, 'question retired', 'questions retired'],
    ] as const
    const said = parts.filter(([k]) => k > 0).map(([k, one, many]) => n(k, one, many))
    return { ok: true, text: said.length ? `${said.join(', ')}.` : 'Nothing to change.' }
  }
  if (r.id === 'proposal_changed') return { ok: false, text: 'Your list changed since this proposal. Here is the new one: check it, then apply again.' }
  return outcomeLine(r)
}

const REFUSED: Record<string, string> = {
  question_closed: 'This question was already answered.',
  question_stale: 'The situation changed, so this question no longer applies. Here is the current proposal.',
  option_invalid: 'That choice is not offered any more. Here is the current proposal.',
  not_a_question: 'That is not a question.',
  item_not_found: 'That task no longer exists.',
  pilot_only: 'Only you can answer, from this page.',
}

/** What to say after answering a question. */
export function answerOutcome(r: Result): { ok: boolean; text: string } {
  if (r.ok) {
    const day = str(r.data, 'planned')
    return { ok: true, text: day ? `Planned for ${dayLabel(day)}.` : 'Answered.' }
  }
  const text = REFUSED[r.id]
  return text ? { ok: false, text: `Refused: ${text}` } : outcomeLine(r)
}

/** Answering is the pilot's alone: it needs the open Touch ID window and never prompts for it (A-4). */
export const answerWait = (offered: boolean, open: boolean | undefined): string | null =>
  !offered ? 'This server cannot take answers yet.' : open ? null : 'Open the Touch ID window to answer: only you may decide this.'

/** Where an agent item of the list leads: memory groups to Knowledge, phase decisions to Progress, any other to its request (ST-69 A-2). */
export const requestLink = (id: string): { page: 'knowledge' | 'roadmap' | 'cockpit'; g?: string } =>
  id.startsWith('mg-') ? { page: 'knowledge' } : /^(ph|cl)-/.test(id) ? { page: 'roadmap' } : { page: 'cockpit', g: id }
