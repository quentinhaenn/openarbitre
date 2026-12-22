// Read model and words of the orchestrator line, its chat and the message boxes (ST-50, RG-ST50-4); no DOM, tested by orchestrator.test.ts.
import { list, num, str, type Obj, type Result } from './api.ts'
import { STATE } from './model.ts'
import { NOTHING_SENT, refusalLine } from './progress.ts'
import { stamp } from './work.ts'

export const LIST = 'agents.orchestrator.list'
export const THREAD = 'agents.orchestrator.thread'
export const START = 'agents.orchestrator.start'
export const RETIRE = 'agents.orchestrator.retire'
export const SEND = 'agents.session.send'
export const PUSHES = 'agents.push.list'
export const RESOLVE = 'agents.push.resolve'
export const PASS = 'agents.orchestrator.pass'
/** The label of the pilot's cross-project agent (ST-71). */
export const MY_AGENT = 'my:agent'

export type Orchestrator = { project: string; session: string; state: string; doing: string; doingAge?: number; pending: number; alert: string; gap: boolean }

export const toOrchestrator = (o: Obj): Orchestrator | null => {
  const project = str(o, 'project')
  const session = str(o, 'session')
  if (!project || !session) return null
  return { project, session, state: str(o, 'state') ?? 'unknown', doing: str(o, 'doing') ?? '', doingAge: num(o, 'doing_age_secs'), pending: num(o, 'pending_messages') ?? 0, alert: str(o, 'alert') ?? '', gap: str(o, 'role_gap') === 'yes' }
}

/** The orchestrators by project; a row without project or session is dropped. */
export const toOrchestrators = (d: Obj): Map<string, Orchestrator> => new Map(list(d, 'orchestrators').flatMap((o) => toOrchestrator(o) ?? []).map((o) => [o.project, o]))

/** "2 min ago" form from 2 minutes up; nothing under (the line shows an age only when it is old enough to matter). */
export const ageWords = (secs: number): string | undefined =>
  secs < 120 ? undefined : secs < 3600 ? `${Math.floor(secs / 60)} min ago` : secs < 86400 ? `${Math.floor(secs / 3600)} h ago` : `${Math.floor(secs / 86400)} d ago`

export type Line = { label: string; doing: string; age?: string; pending?: string; alert?: string; warn?: string }

/** RG-ST50-4.1: the words of the line, from the server's fields only. */
export const lineOf = (o: Orchestrator): Line => ({
  label: (STATE[o.state] ?? STATE.unknown).label,
  doing: o.doing,
  age: o.doing && o.doingAge !== undefined ? ageWords(o.doingAge) : undefined,
  pending: o.pending > 0 ? `${o.pending} message${o.pending === 1 ? '' : 's'} not received yet` : undefined,
  alert: o.alert || undefined,
  warn: o.gap ? 'It runs on a model other than its role’s.' : undefined,
})

export type Relay = { project: string; text: string; push: string; state: string; waitingOn: string }
export type ThreadRow = { id: string; at: number; from: 'pilot' | 'orchestrator'; text: string; state: string; attempts: number; error: string; waitingOn: string; cites?: string[]; relay?: Relay }

/** RG-ST71-5.2: a cite `<id>@<scope>` split at its first `@`; null when either part is empty. */
export const splitCite = (e: string): { id: string; scope: string } | null => {
  const i = e.indexOf('@')
  return i > 0 && i < e.length - 1 ? { id: e.slice(0, i), scope: e.slice(i + 1) } : null
}

/** RG-ST71-5.3: where a passed relay stands, in words, from the server's fields only. */
export const relayWords = (r: Relay): string => {
  switch (r.state) {
    case 'pending':
      return r.waitingOn === 'active' ? 'Waiting: the orchestrator is working'
        : r.waitingOn === 'waiting_permission' ? 'Waiting: it needs your permission (see its request)'
        : r.waitingOn === 'unknown' || r.waitingOn === 'not_found' ? 'Waiting: the session is not reachable'
        : 'Sending'
    case 'delivered':
      return 'Delivered'
    case 'failed':
      return 'Not delivered'
    case 'skipped':
      return 'Not delivered: the session was returned'
    default:
      return ''
  }
}

/** The suggestion chips: two fixed, and one that addresses the first project with an orchestrator. */
export const suggestions = (projects: string[]): string[] => ['What should I do first?', 'Can I deploy today?', ...(projects[0] ? [`Tell the ${projects[0]} orchestrator: `] : [])]

/** Rows as the server sorted them (oldest first); a row without id, side or time is dropped, not guessed. */
export const toThread = (d: Obj): ThreadRow[] =>
  list(d, 'messages').flatMap((o) => {
    const id = str(o, 'id')
    const from = str(o, 'from')
    const at = Number(str(o, 'at'))
    if (!id || (from !== 'pilot' && from !== 'orchestrator') || !Number.isFinite(at) || str(o, 'at') === '') return []
    const project = str(o, 'relay_project') ?? ''
    const relay = project ? { project, text: str(o, 'relay_text') ?? '', push: str(o, 'relay_push') ?? '', state: str(o, 'relay_state') ?? '', waitingOn: str(o, 'relay_waiting_on') ?? '' } : undefined
    const cites = Array.isArray(o.cites) ? (o.cites as unknown[]).filter((c): c is string => typeof c === 'string') : []
    return [{ id, at, from, text: str(o, 'text') ?? '', state: str(o, 'state') ?? '', attempts: num(o, 'attempts') ?? 0, error: str(o, 'error') ?? '', waitingOn: str(o, 'waiting_on') ?? '', cites, relay }]
  })

const HEAD = 'Anvil: message from the pilot: '

/** The pilot's own words out of the line a push stores; the line whole when it does not match (as the server does). */
export const pilotText = (stored: string, id: string): string => {
  const tail = ` [${id}]`
  return stored.startsWith(HEAD) && stored.endsWith(tail) && stored.length >= HEAD.length + tail.length ? stored.slice(HEAD.length, stored.length - tail.length) : stored
}

/** The pilot's messages to one session (`agents.push.list {session}`); `state` is the session's state now, which explains a wait. */
export const toPushes = (d: Obj, state: string): ThreadRow[] =>
  list(d, 'pushes').flatMap((o) => {
    const id = str(o, 'id')
    const at = Number(str(o, 'created_at'))
    if (str(o, 'origin') !== 'pilot' || !id || !Number.isFinite(at)) return []
    const s = str(o, 'state') ?? ''
    return [{ id, at, from: 'pilot' as const, text: pilotText(str(o, 'text') ?? '', id), state: s, attempts: num(o, 'attempts') ?? 0, error: str(o, 'error') ?? '', waitingOn: s === 'pending' ? state : '' }]
  })

/** RG-ST50-4.2: where a pilot message stands, in words; empty for the orchestrator's own rows. `who` names the receiver. */
export const deliveryWords = (r: ThreadRow, who = 'the orchestrator'): string => {
  if (r.from !== 'pilot') return ''
  switch (r.state) {
    case 'pending':
      return r.waitingOn === 'active' ? `Waiting: ${who} is working`
        : r.waitingOn === 'waiting_permission' ? 'Waiting: it needs your permission (see its request)'
        : r.waitingOn === 'unknown' || r.waitingOn === 'not_found' ? 'Waiting: the session is not reachable'
        : 'Sending'
    case 'delivered':
      return 'Delivered'
    case 'failed':
      return `Not delivered after ${r.attempts} ${r.attempts === 1 ? 'try' : 'tries'}${r.error ? `: ${r.error}` : ''}`
    case 'skipped':
      return 'Not delivered: the session was returned'
    case 'unconfirmed':
      return 'Not confirmed: it may have arrived'
    default:
      return ''
  }
}

/** RG-ST50-4.3: the orchestrator first, then the sessions it started (`parent`), then the rest; each group keeps the server's order. */
export const groupSessions = <T extends { id: string; parent: string }>(sessions: T[], orchestrator: string | undefined): T[] => {
  const rank = (s: T) => (orchestrator && s.id === orchestrator ? 0 : orchestrator && s.parent === orchestrator ? 1 : 2)
  return [...sessions].sort((a, b) => rank(a) - rank(b)) // Array.sort is stable: server order within a group
}

/** A-7: a message or a start needs the open Touch ID window; no prompt, the buttons say why they wait. Null when open. */
export const needsWindow = (open: boolean | undefined): string | null => (open ? null : 'Open the Touch ID window first: this needs it.')

/** First declared repository with an absolute path (the start takes a path), else undefined. */
export const firstRepo = (repos: string[]): string | undefined => repos.find((r) => r.startsWith('/'))

/** The box sends only a non-blank text; the text sent is the text as typed, trimmed at the ends. */
export const sendable = (text: string): string | null => text.trim() || null

/** A push whose delivery is uncertain, whoever sent it (docs/contract/ST-221.md); `at` is when it became so. */
export type Unsettled = { id: string; at: number; from: string; text: string }
export const toUnsettled = (d: Obj): Unsettled[] =>
  list(d, 'pushes')
    .flatMap((o) => {
      const id = str(o, 'id')
      if (!id || str(o, 'state') !== 'unconfirmed') return []
      const origin = str(o, 'origin') ?? ''
      const text = str(o, 'text') ?? ''
      return [{ id, at: Number(str(o, 'unconfirmed_at')) || 0, from: originWords(origin), text: origin === 'pilot' ? pilotText(text, id) : text }]
    })
    .sort((a, b) => a.at - b.at)

const originWords = (origin: string): string =>
  origin === 'pilot' ? 'You'
    : origin.startsWith('gesture:') ? `Anvil, for request ${origin.slice('gesture:'.length)}`
    : origin.startsWith('session:') ? `Session ${origin.slice('session:'.length)}`
    : origin

/** " · 14:05" after the sender; nothing when no time is served. */
export const settleTime = (at: number, now: number): string => (at ? ` · ${stamp(at, now)}` : '')

export type Outcome = 'delivered' | 'resend'
export const resolveInput = (id: string, outcome: Outcome): Obj => ({ id, outcome })

export const RESEND_WARNING = 'Send it again only if the agent did not get it, otherwise it reads it twice.'

/** What the pilot reads after settling a push. */
export const resolvedLine = (r: Result | null): { ok: boolean; text: string } => {
  if (r === null) return { ok: false, text: NOTHING_SENT }
  if (!r.ok) return { ok: false, text: refusalLine(r, `Refused: ${r.id}`) }
  return { ok: true, text: str(r.data, 'state') === 'pending' ? 'Recorded: Anvil will send it again.' : 'Recorded: it arrived. Later messages can go.' }
}
