// Needs you: the group, the reasons and the order of each entry, and the diagnoses of the records (ST-232). Pure, from served facts only. Tested by urgency.test.ts.
import { deferredLine, isDeferred, type Card } from './card.ts'
import { todayIso } from './cockpit.ts'
import { dayWords, type Left } from './left.ts'
import { SHOWN, shownOf, type Session } from './model.ts'
import { and } from './needs.ts'
import { stateOf, titleOf, waitingStep, type Story } from './progress.ts'
import { NO_PROJECT } from './projects.ts'
import { asking, asksDecision, owesSettling, replaced, sessionWait, since, type SessionView, type Wait, type WorkRow } from './work.ts'

export type Group = 'now' | 'you' | 'tidy'
/** The groups in order: title, and what being in it means. */
export const GROUPS: { id: Group; title: string; why: string }[] = [
  { id: 'now', title: 'Blocks work now', why: 'An agent is stopped on a question, or other work is stopped, until you act.' },
  { id: 'you', title: 'Waits for you', why: 'A decision or a check, or a request you postponed.' },
  { id: 'tidy', title: 'Records to tidy', why: 'These records contradict themselves or cannot be read. No agent is stopped on them.' },
]
export const ORDER = 'In each group: critical and production first, then what most other work waits for, the nearest deadline, what an agent waits on, the oldest.'

export type Deadline = { day: string; what: string }
export type Rank = { group: Exclude<Group, 'tidy'>; critical: boolean; production: boolean; waiting: string[]; deadline?: Deadline; declared: boolean; since?: number; reasons: string[] }
/** One diagnosis shared by records: `row` gives the project and the link, `detail` what this record says. */
export type Diagnosis = { key: 'passed' | 'unreadable'; question: string; clears: string; items: { id: string; title: string; detail: string; row: WorkRow }[] }

/** The nearest deadline of each story of `repo` (lowercase id; any repository when unknown): the end of its epic or the target of its milestone. */
export function deadlines(left: Left, repo = ''): Map<string, Deadline> {
  const out = new Map<string, Deadline>()
  for (const m of left.blocks.filter((b) => !repo || !b.repo || b.repo === repo).flatMap((b) => b.milestones)) {
    for (const e of m.epics) {
      const found = [{ day: e.end, what: `Epic “${e.title || e.name}”` }, { day: m.target, what: `Milestone “${m.milestone}”` }].filter((d): d is Deadline => !!d.day)
      for (const s of e.stories) {
        for (const d of found) {
          const k = s.id.toLowerCase()
          if (!out.has(k) || d.day < out.get(k)!.day) out.set(k, d)
        }
      }
    }
  }
  return out
}

const nameOf = (r: WorkRow) => r.story?.story ?? r.view?.chantier ?? r.key
const projectOfRow = (r: WorkRow) => r.view?.project || r.story?.project || ''

/** The work items that wait for `row`, as the engine names them in `launch_refused`. */
export function waiters(row: WorkRow, all: WorkRow[]): string[] {
  const [name, project] = [nameOf(row).toLowerCase(), projectOfRow(row)]
  return all.filter((r) => r.view?.refusal?.after?.toLowerCase() === name && (!project || !projectOfRow(r) || projectOfRow(r) === project)).map(nameOf)
}

/** The session is stopped until the pilot answers. */
const stopped = (s: Session, wait: Wait = sessionWait(s)) => wait.band === 'you' && asking(s)

const STOPPED = 'An agent is stopped on it'
const HELD = 'Its agent gets no other message until you settle one'

/** A deadline is past only once its day is over. */
const deadlineLine = (d: Deadline, now: number) => `${d.what} ${d.day < todayIso(new Date(now)) ? 'was due' : d.what.startsWith('Epic') ? 'ends' : 'is due'} ${dayWords(d.day)}`

/** What a session that does not ask is doing. */
function doing({ s }: SessionView, attempt?: number): string {
  if (shownOf(s) === 'finished' || s.lifecycle === 'ended' || s.lifecycle === 'released') return 'Its session has ended'
  if (replaced(s, attempt)) return 'Its session was replaced'
  if (s.lifecycle === 'lost') return 'Its session is lost'
  if (s.observation === 'unavailable') return 'Its session cannot be observed'
  return `Its session is ${SHOWN[shownOf(s)].label.toLowerCase()}`
}

export const plain = { critical: false, production: false, waiting: [] as string[], declared: false }

export function rankRow(row: WorkRow, now: number, all: WorkRow[], due: Map<string, Deadline>): Rank {
  const asks = row.sessions.some((v) => stopped(v.s, v.wait))
  const held = row.sessions.some((v) => owesSettling(v.s))
  const waiting = waiters(row, all)
  const deadline = due.get(nameOf(row).toLowerCase())
  const declared = !row.view?.blocking && row.sessions.length === 0
  const last = row.progress?.at
  const linked = row.sessions.find((v) => v.wait.band !== 'done') ?? row.sessions[0]
  const reasons = [
    asks ? STOPPED : held ? HELD : linked && asksDecision(row) && doing(linked, row.view?.attempt),
    waiting.length > 0 && `${and(waiting)} ${waiting.length === 1 ? 'waits' : 'wait'} for it`,
    deadline && deadlineLine(deadline, now),
    declared && asksDecision(row) && 'No known session',
    last !== undefined && `Last progress ${since((now - last) / 1000)} ago`,
  ].filter((x): x is string => !!x)
  return { ...plain, group: asks || held || waiting.length > 0 ? 'now' : 'you', waiting, deadline, declared, since: row.view?.blocking?.since ?? last, reasons }
}

export function rankSession(s: Session, now: number): Rank {
  const asks = stopped(s)
  const held = owesSettling(s)
  const reasons = asks ? [STOPPED] : held ? [HELD] : []
  return { ...plain, group: asks || held ? 'now' : 'you', since: s.silentSecs === undefined ? undefined : now - s.silentSecs * 1000, reasons }
}

/** `session` is the one that deposited the request, when known. */
export function rankCard(c: Card, now: number, session?: Session): Rank {
  const later = isDeferred(c, now)
  const gone = !!session && (shownOf(session) === 'finished' || ['ended', 'released', 'lost'].includes(session.lifecycle ?? ''))
  return {
    ...plain,
    group: c.state === 'waiting' && c.kind !== 'by_hand' && !later && !gone ? 'now' : 'you',
    critical: c.critical,
    production: c.scope === 'production',
    since: c.modifiedAt,
    reasons: [`Last changed ${since((now - c.modifiedAt) / 1000)} ago`, ...(later ? [deferredLine(c)] : [])],
  }
}

const orderKey = (r: Rank) => [r.group === 'now' ? 0 : 1, r.critical ? 0 : r.production ? 1 : 2, -r.waiting.length, r.deadline?.day ?? '~', r.declared ? 1 : 0, r.since ?? Infinity]

/** By group, then by the rules of `ORDER`; equal entries keep their order. */
export function ranked<T extends { rank: Rank }>(xs: T[]): T[] {
  return [...xs].sort((a, b) => {
    const [x, y] = [orderKey(a.rank), orderKey(b.rank)]
    const i = x.findIndex((v, n) => v !== y[n])
    return i < 0 ? 0 : x[i] < y[i] ? -1 : 1
  })
}

/** Steps that come once code is being written; `BUILT`: those that show the work was done. */
const CODE = /^(skeleton|code|impl|review)/
const BUILT = /^(code|impl|review)/
const passed = (state: string) => state === 'validated' || state === 'done'

/** What shows that the waiting steps were passed; empty when nothing does (sheet, "A step already passed"). */
function passedBy(s: Story): string {
  if (s.source !== 'repo' || stateOf(s) !== 'waiting' || s.steps.some((x) => x.state === 'in_progress' || x.state === 'unknown')) return ''
  const listed = s.steps.filter((x) => x.state === 'to_validate').map((x) => x.name)
  const asked = listed.length > 0 ? listed : [waitingStep(s)]
  if (asked.some((name) => CODE.test(name))) return ''
  const after = Math.max(...asked.map((name) => s.steps.findIndex((x) => x.name === name)))
  const later = s.steps.slice(after + 1).find((x) => BUILT.test(x.name) && passed(x.state))
  const n = s.tasks.length
  const over = n > 0 && s.tasks.every((t) => t.status === 'done' || t.status === 'abandoned')
  const tasks = s.tasks.some((t) => t.status === 'abandoned') ? 'every task done or abandoned' : n === 1 ? 'its task done' : `all ${n} tasks done`
  const why = later ? `${later.name} already ${later.state}` : over ? tasks : ''
  return why && `${and(asked)} to validate, ${why}`
}

const DIAGNOSES: { key: Diagnosis['key']; of: (s: Story) => string | null; question: string; clears: string }[] = [
  { key: 'passed', of: (s) => passedBy(s) || null, question: 'Records waiting for a step that their work has passed', clears: 'in the state.json of each story, mark the step done or skipped, or give your verdict on it.' },
  { key: 'unreadable', of: (s) => (stateOf(s) === 'unreadable' ? '' : null), question: 'Records that cannot be read', clears: 'give each story a state.json with a phases object, in the repository.' },
]

/** The rows that ask something, and the diagnoses of those that only need tidying; every row is in one of the two. */
export function diagnose(rows: WorkRow[], all: WorkRow[] = rows): { rest: WorkRow[]; diagnoses: Diagnosis[] } {
  const rest: WorkRow[] = []
  const found = new Map<Diagnosis['key'], Diagnosis['items']>()
  for (const row of rows) {
    const { story } = row
    // An agent or the engine holds it: it asks, whatever its record says.
    const held = !!row.view?.blocking || waiters(row, all).length > 0 || row.sessions.some((v) => v.wait.band !== 'done' || owesSettling(v.s))
    const hit = story && !held ? DIAGNOSES.map((d) => ({ key: d.key, detail: d.of(story) })).find((d) => d.detail !== null) : undefined
    if (!story || !hit) rest.push(row)
    else found.set(hit.key, [...(found.get(hit.key) ?? []), { id: story.story, title: titleOf(story), detail: hit.detail!, row }])
  }
  const diagnoses = DIAGNOSES.flatMap(({ key, question, clears }) => {
    const items = found.get(key)
    return items ? [{ key, question, clears, items }] : []
  })
  return { rest, diagnoses }
}

/** The project of an entry, or why it has none. */
export function projectWords(project: string, row?: WorkRow): string {
  if (project !== NO_PROJECT || !row?.story) return project
  return row.story.repo ? `${NO_PROJECT}: no declared project holds ${row.story.repo}` : `${NO_PROJECT}: its record names no repository`
}
