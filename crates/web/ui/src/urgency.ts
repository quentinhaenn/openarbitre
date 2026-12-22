// Needs you: the group, the reasons and the order of each entry, and the diagnoses of the records (ST-232). Pure, from served facts only. Tested by urgency.test.ts.
import { deferredLine, isDeferred, type Card } from './card.ts'
import { todayIso } from './cockpit.ts'
import { dayWords, type Left } from './left.ts'
import type { Session } from './model.ts'
import { unblocked } from './needs.ts'
import { finished, stateOf, titleOf, waitingStep, type Story } from './progress.ts'
import { NO_PROJECT } from './projects.ts'
import { asking, owesSettling, sessionWait, since, type Wait, type WorkRow } from './work.ts'

export type Group = 'now' | 'you' | 'tidy'
/** The groups in order: title, and what being in it means. */
export const GROUPS: { id: Group; title: string; why: string }[] = [
  { id: 'now', title: 'Blocks work now', why: 'An agent stands idle, or other work is stopped, until you act.' },
  { id: 'you', title: 'Waits for you', why: 'A decision or a check. No running agent is stopped on it.' },
  { id: 'tidy', title: 'Records to tidy', why: 'These records contradict themselves or cannot be read. Nothing waits for you behind them.' },
]
export const ORDER = 'In each group: critical and production first, then what most other work waits for, the nearest deadline, what an agent waits on, the oldest.'

export type Deadline = { day: string; what: string }
export type Rank = { group: Exclude<Group, 'tidy'>; critical: boolean; production: boolean; waiting: string[]; deadline?: Deadline; idle: boolean; since?: number; reasons: string[] }
/** One diagnosis shared by records: `row` gives the project and the link, `detail` what this record says. */
export type Diagnosis = { key: 'passed' | 'blocked' | 'unreadable'; question: string; clears: string; items: { id: string; title: string; detail: string; row: WorkRow }[] }

/** The nearest deadline of each story (lowercase id): the end of its epic or the target of its milestone. */
export function deadlines(left: Left): Map<string, Deadline> {
  const out = new Map<string, Deadline>()
  for (const m of left.blocks.flatMap((b) => b.milestones)) {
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

const stoppedLine = (s: Session) => (s.silentSecs === undefined ? 'An agent is stopped on it' : `An agent has been stopped on it for ${since(s.silentSecs)}`)
const HELD = 'Its agent gets no other message until you settle one'

const and = (xs: string[]) => (xs.length < 2 ? xs.join('') : `${xs.slice(0, -1).join(', ')} and ${xs.at(-1)}`)

/** A deadline is past only once its day is over. */
const deadlineLine = (d: Deadline, now: number) => `${d.what} ${d.day < todayIso(new Date(now)) ? 'was due' : d.what.startsWith('Epic') ? 'ends' : 'is due'} ${dayWords(d.day)}`

const plain = { critical: false, production: false, waiting: [] as string[], idle: false }

export function rankRow(row: WorkRow, now: number, all: WorkRow[], due: Map<string, Deadline>): Rank {
  const asks = row.sessions.find((v) => stopped(v.s, v.wait))
  const held = row.sessions.some((v) => owesSettling(v.s))
  const waiting = waiters(row, all)
  const deadline = due.get(nameOf(row).toLowerCase())
  const idle = !row.view?.blocking && row.sessions.length === 0
  const last = row.progress?.at
  const reasons = [
    asks ? stoppedLine(asks.s) : held && HELD,
    waiting.length > 0 && `${and(waiting)} ${waiting.length === 1 ? 'waits' : 'wait'} for it`,
    deadline && deadlineLine(deadline, now),
    idle && 'No session waits on it',
    idle && last !== undefined && `Last progress ${since((now - last) / 1000)} ago`,
  ].filter((x): x is string => !!x)
  return { ...plain, group: asks || held || waiting.length > 0 ? 'now' : 'you', waiting, deadline, idle, since: row.view?.blocking?.since ?? last, reasons }
}

export function rankSession(s: Session, now: number): Rank {
  const asks = stopped(s)
  const held = owesSettling(s)
  const reasons = asks ? [stoppedLine(s)] : held ? [HELD] : []
  return { ...plain, group: asks || held ? 'now' : 'you', since: s.silentSecs === undefined ? undefined : now - s.silentSecs * 1000, reasons }
}

export function rankCard(c: Card, now: number): Rank {
  const later = isDeferred(c, now)
  const asked = `${since((now - c.modifiedAt) / 1000)} ago`
  return {
    ...plain,
    group: c.state === 'waiting' && c.kind !== 'by_hand' && !later ? 'now' : 'you',
    critical: c.critical,
    production: c.scope === 'production',
    since: c.modifiedAt,
    reasons: [c.session ? `An agent asked ${asked}` : `Asked ${asked}`, ...(later ? [deferredLine(c)] : [])],
  }
}

const orderKey = (r: Rank) => [r.group === 'now' ? 0 : 1, r.critical ? 0 : r.production ? 1 : 2, -r.waiting.length, r.deadline?.day ?? '~', r.idle ? 1 : 0, r.since ?? Infinity]

/** By group, then by the rules of `ORDER`; equal entries keep their order. */
export function ranked<T extends { rank: Rank }>(xs: T[]): T[] {
  return [...xs].sort((a, b) => {
    const [x, y] = [orderKey(a.rank), orderKey(b.rank)]
    const i = x.findIndex((v, n) => v !== y[n])
    return i < 0 ? 0 : x[i] < y[i] ? -1 : 1
  })
}

/** Steps that come once code is being written. */
const CODE = /^(skeleton|code|impl|review)/

/** What shows that the waiting step was passed; empty when nothing does (sheet, "A step already passed"). */
function passedBy(s: Story): string {
  const step = waitingStep(s)
  if (stateOf(s) !== 'waiting' || CODE.test(step)) return ''
  const later = s.steps.slice(s.steps.findIndex((x) => x.name === step) + 1).find((x) => CODE.test(x.name) && x.state === 'validated')
  const n = s.tasks.length
  const why = later ? `${later.name} already validated` : n > 0 && s.tasks.every((t) => t.status === 'done') ? (n === 1 ? 'its task done' : `all ${n} tasks done`) : ''
  return why && `${step} to validate, ${why}`
}

const blockedTasks = (s: Story) => (finished(s) ? s.tasks.filter((t) => t.status === 'blocked').map((t) => `${t.id}: ${unblocked(t.note) || 'no reason declared'}`).join(' · ') : '')

const DIAGNOSES: { key: Diagnosis['key']; of: (s: Story) => string | null; question: (n: number) => string; clears: string }[] = [
  { key: 'passed', of: (s) => passedBy(s) || null, question: (n) => (n === 1 ? '1 record waits for a step that its work has passed' : `${n} records wait for a step that their work has passed`), clears: 'in the state.json of each story, mark the step validated or skipped, or give your verdict on it.' },
  { key: 'blocked', of: (s) => blockedTasks(s) || null, question: (n) => (n === 1 ? '1 finished story still lists a blocked task' : `${n} finished stories still list a blocked task`), clears: 'in the state.json of each story, mark the task done, or move it to a story of its own.' },
  { key: 'unreadable', of: (s) => (stateOf(s) === 'unreadable' ? '' : null), question: (n) => (n === 1 ? '1 record cannot be read' : `${n} records cannot be read`), clears: 'give each state.json a phases object, in the repository.' },
]

/** The rows that ask something, and the diagnoses of those that only need tidying; every row is in one of the two. */
export function diagnose(rows: WorkRow[]): { rest: WorkRow[]; diagnoses: Diagnosis[] } {
  const rest: WorkRow[] = []
  const found = new Map<Diagnosis['key'], Diagnosis['items']>()
  for (const row of rows) {
    const { story } = row
    // An agent or the engine holds it: it asks, whatever its record says.
    const held = !!row.view?.blocking || row.sessions.some((v) => v.wait.band !== 'done' || owesSettling(v.s))
    const hit = story && !held ? DIAGNOSES.map((d) => ({ key: d.key, detail: d.of(story) })).find((d) => d.detail !== null) : undefined
    if (!story || !hit) rest.push(row)
    else found.set(hit.key, [...(found.get(hit.key) ?? []), { id: story.story, title: titleOf(story), detail: hit.detail!, row }])
  }
  const diagnoses = DIAGNOSES.flatMap(({ key, question, clears }) => {
    const items = found.get(key)
    return items ? [{ key, question: question(items.length), clears, items }] : []
  })
  return { rest, diagnoses }
}

/** The project of an entry, or why it has none. */
export function projectWords(project: string, row?: WorkRow): string {
  if (project !== NO_PROJECT || !row?.story) return project
  return row.story.repo ? `${NO_PROJECT}: no declared project holds ${row.story.repo}` : `${NO_PROJECT}: its record names no repository`
}
