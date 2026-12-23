// Pure mappers from API data to what the screens show; no DOM, tested by model.test.ts.
import type { Verb } from './pilotWrites.ts'
import { list, num, str, strings, type Obj } from './api.ts'

export type Item = { id: string; title: string; type: string; position: number; priority: string; urgent: boolean; overdue: boolean; slipped: boolean; later: boolean; planned?: string; due?: string; minutes: number; proposed: boolean; creator: string }

export const toItem = (o: Obj): Item | null => {
  const id = str(o, 'id')
  const title = str(o, 'title')
  const position = num(o, 'position')
  if (!id || !title || position === undefined) return null
  return { id, title, type: str(o, 'type') ?? '', position, priority: str(o, 'priority') ?? 'normal', urgent: o.urgent === true, overdue: o.overdue === true, slipped: o.slipped === true, later: o.later === true, planned: str(o, 'planned') === 'not planned' ? undefined : str(o, 'planned'), due: str(o, 'due'), minutes: num(o, 'duration') ?? 0, proposed: str(o, 'duration_origin') === 'proposed', creator: str(o, 'creator') ?? '' }
}

/** Minutes as "1 h 05". */
export const hm = (m: number) => `${Math.floor(m / 60)} h${m % 60 ? ` ${String(m % 60).padStart(2, '0')}` : ''}`

/** `plan.day`: the load of today against the capacity (ST-59). */
export type Day = { date: string; capacity: number; load: number; over: number; fits: number; slipped: number; later: number }

export const toDay = (o: Obj): Day | null => {
  const date = str(o, 'date')
  const n = ['capacity', 'load', 'over', 'fits', 'slipped', 'later'].map((k) => num(o, k))
  if (!date || n.some((x) => x === undefined)) return null
  const [capacity, load, over, fits, slipped, later] = n as number[]
  return { date, capacity, load, over, fits, slipped, later }
}

/** `plan.overflow`: what the push would move (frame 04b). */
export type Proposal = { to: string; minutes: number; moves: { id: string; title: string; duration: number }[] }

export const toProposal = (o: Obj): Proposal | null => {
  const to = str(o, 'to')
  const minutes = num(o, 'minutes')
  if (!to || minutes === undefined) return null
  const moves = list(o, 'moves').flatMap((m) => (str(m, 'id') && str(m, 'title') ? [{ id: str(m, 'id')!, title: str(m, 'title')!, duration: num(m, 'duration') ?? 0 }] : []))
  return { to, minutes, moves }
}

/** Where a move to row `to` sends the task: the stack position of the visible row there, so hidden (later or filtered-out) tasks never swallow a move. Null: no move. */
export const positionAt = (visible: Item[], from: number, to: number): number | null => (to === from ? null : visible[to]?.position ?? null)

export type Filter = 'all' | 'mine' | 'agents' | 'high'
export const FILTERS: { id: Filter; label: string }[] = [
  { id: 'all', label: 'All' },
  { id: 'mine', label: 'Mine' },
  { id: 'agents', label: 'From agents' },
  { id: 'high', label: 'Urgent or high' },
]

/** Quick filters of Today (frame 04): the server has no "critical" priority, so urgent stands in for it. */
export const filterItems = (items: Item[], f: Filter): Item[] =>
  items.filter((i) => (f === 'mine' ? i.creator !== 'agents' : f === 'agents' ? i.creator === 'agents' : f === 'high' ? i.urgent || i.priority === 'high' : true))

/** Capacity after a click on minus or plus: half-hour steps within 30 min to 24 h. */
export const stepCapacity = (minutes: number, dir: -1 | 1): number => Math.min(1440, Math.max(30, minutes + dir * 30))

export const slippedLine = (n: number) => `${n} task${n === 1 ? '' : 's'} slipped from yesterday. ${n === 1 ? 'It is' : 'They are'} marked below.`

export type Session = { id: string; role: string; state: string; tool: string; chantier: string; branch: string; copy: string; alert: string; watched: string[]; parent: string; orchestrates: string; shown?: string; silentSecs?: number; lifecycle?: string; observation?: string; observationSince?: number; attempt?: number; lostSince?: number; lostWhy?: string; endedAs?: string; observedAt?: number; verbs?: Verb[]; project?: string; pendingReplies?: number; unconfirmedReplies?: number; fenced?: true; modelAssigned?: string; modelEffective?: string; modelGap?: true }

/** The server says `unknown` for a model it never observed. */
const known = (m?: string) => (m && m !== 'unknown' ? m : undefined)

export const toSession = (o: Obj): Session | null => {
  const id = str(o, 'id')
  return id ? { id, role: str(o, 'role') ?? '', state: str(o, 'state') ?? 'unknown', tool: str(o, 'tool') ?? '', chantier: str(o, 'chantier') ?? '', branch: str(o, 'branch') ?? '', copy: str(o, 'copy') ?? '', alert: str(o, 'alert') ?? '', watched: strings(o, 'watched'), parent: str(o, 'parent') ?? '', orchestrates: str(o, 'orchestrates') ?? '', shown: str(o, 'shown'), silentSecs: num(o, 'silent_secs'), lifecycle: str(o, 'lifecycle') || undefined, observation: str(o, 'observation') || undefined, observationSince: num(o, 'observation_since'), attempt: num(o, 'attempt'), lostSince: num(o, 'lost_since'), lostWhy: str(o, 'lost_why') || undefined, endedAs: str(o, 'ended_as') || undefined, observedAt: num(o, 'observed_at'), pendingReplies: num(o, 'pending_replies'), unconfirmedReplies: num(o, 'unconfirmed_replies'), fenced: o.fenced === true || undefined, modelAssigned: str(o, 'model_assigned') || undefined, modelEffective: known(str(o, 'model_effective')), modelGap: o.model_gap === 'yes' || undefined } : null
}

// The states the server reports (agents session.rs); "waiting for your answer" and "silent" are not server states yet.
/** Server states (`state`): the orchestrator line keeps these words (ST-70 A-5). */
export const STATE: Record<string, { label: string; dot: string }> = {
  active: { label: 'Working', dot: 'bg-success' },
  waiting_permission: { label: 'Waiting for your permission', dot: 'bg-attention' },
  inactive: { label: 'Idle', dot: 'bg-soft' },
  stopped: { label: 'Stopped', dot: 'bg-soft' },
  not_found: { label: 'Not found', dot: 'bg-error' },
  unknown: { label: 'Unknown: no recent report', dot: 'bg-error' },
}

/** ST-70 RG-ST70-4.1: the words of the Sessions panel (frame 03a), from `shown`. */
export const SHOWN: Record<string, { label: string; dot: string }> = {
  working: { label: 'Working', dot: 'bg-success' },
  waiting_permission: { label: 'Waiting for your permission', dot: 'bg-attention' },
  waiting_answer: { label: 'Waiting for your answer', dot: 'bg-attention' },
  silent: { label: 'Silent', dot: 'bg-error' },
  idle: { label: 'Idle', dot: 'bg-soft' },
  finished: { label: 'Finished', dot: 'bg-soft' },
  not_found: { label: 'Not found', dot: 'bg-error' },
  unknown: { label: 'Unknown: no recent report', dot: 'bg-error' },
}

const FROM_STATE: Record<string, string> = { active: 'working', inactive: 'idle', stopped: 'finished' }

/** The panel word of a session: `shown`, else its server `state` (server without `shown`); a word outside the list reads `unknown`. */
export const shownOf = (s: Pick<Session, 'shown' | 'state'>): string => {
  const w = s.shown ?? FROM_STATE[s.state] ?? s.state
  return w in SHOWN ? w : 'unknown'
}

/** "No sign of activity for 40 min" (floored minutes); nothing without `silent_secs`. */
export const silentLine = (s: Pick<Session, 'shown' | 'state' | 'silentSecs'>): string | undefined =>
  shownOf(s) === 'silent' && s.silentSecs !== undefined ? `No sign of activity for ${Math.floor(s.silentSecs / 60)} min` : undefined

/** The sessions "Clean up" ends: shown idle (the server's `shown` word: no pending ask, not silent). */
export const cleanable = (sessions: Session[]): Session[] => sessions.filter((s) => shownOf(s) === 'idle')
