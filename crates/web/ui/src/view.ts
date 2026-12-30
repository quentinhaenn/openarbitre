// The served view of a work item (`agents.chantier.list` row) in words: docs/contract/ST-217.md; .ctdd/stories/ST-211/02_specs.md WK-20..22. Pure, no clock. Tested by view.test.ts.
import type { Verb } from './pilotWrites.ts'
import { num, obj, str, strings, type Obj } from './api.ts'
import { since, stamp, type Band } from './work.ts'

export type Blocking = { condition: string; owner: string; since?: number; until?: number; detail: string[] }
export type Transition = { rev: number; kind: string; phase: string; by: string; at: number }
/** Why the engine started no agent (docs/contract/ST-217.md, `launch_refused`). */
export type Refusal = { id: string; message: string; cause: string; after: string }
export type View = { chantier: string; project: string; attempt?: number; blocking?: Blocking; last?: Transition; verbs?: Verb[]; phase?: string; pr?: number; refusal?: Refusal; hold?: string }
export type BlockingLine = { what: string; owner: string; since?: string; until?: string; also?: string }

/** Null without a work item name; a malformed part reads as absent. */
export const toView = (row: Obj): View | null => {
  const chantier = str(row, 'chantier')
  if (!chantier) return null
  const b = obj(row.blocking)
  const t = obj(row.last_transition)
  const [attempt, from, until] = [num(row, 'attempt'), num(b, 'since'), num(b, 'until')]
  const condition = str(b, 'condition')
  const [phase, pr, no] = [str(row, 'current'), num(row, 'pr'), obj(row.launch_refused)]
  const refused = str(no, 'id')
  const hold = str(row, 'hold')
  const [rev, at, kind, by] = [num(t, 'rev'), num(t, 'at'), str(t, 'kind'), str(t, 'by')]
  return {
    chantier,
    project: str(row, 'project') ?? '',
    ...(attempt === undefined ? {} : { attempt }),
    ...(condition ? { blocking: { condition, owner: str(b, 'owner') ?? '', ...(from === undefined ? {} : { since: from }), ...(until === undefined ? {} : { until }), detail: strings(b, 'detail') } } : {}),
    ...(phase ? { phase } : {}),
    ...(hold ? { hold } : {}),
    ...(pr === undefined ? {} : { pr }),
    ...(refused ? { refusal: { id: refused, message: str(no, 'message') ?? '', cause: str(no, 'cause') ?? '', after: str(no, 'after') ?? '' } } : {}),
    ...(rev === undefined || at === undefined || !kind || !by ? {} : { last: { rev, kind, phase: str(t, 'phase') ?? '', by, at } }),
  }
}

const WORDS = new Map(Object.entries({
  ended: 'Ended',
  merged_outside: 'Merged outside Anvil',
  rejection_outstanding: 'Rejected decision outstanding',
  rejection_unknown: 'Cannot read the rejections: merge blocked',
  pr_patch_changed: 'The pull request changed since you validated it',
  waiting_pilot: 'Waiting for your decision',
  session_lost: 'Session lost: it may still be running',
  launch_refused: 'Launch refused',
  launch_pending: 'Starting the next agent',
  no_live_session: 'No agent is working on this phase',
  observation_unavailable: 'Cannot see the agents',
  limit_until: 'Paused by the provider',
  request_open: 'A question has no agent to answer',
  delivery_failed: 'Could not reach the agent with a question',
  prerequisite_open: 'Waits for a reopened story',
  prerequisite_abandoned: 'Waits for an abandoned story',
  prerequisite_not_started: 'Waits for a story that has not started',
  law_changed_since_plan: 'A law changed after you validated the plan',
  working: 'An agent is working',
  waiting_external: 'Waiting for an external event',
}))

/** An unknown id is shown verbatim, `known` false. */
export const conditionWords = (id: string): { words: string; known: boolean } => ({ words: WORDS.get(id) ?? id, known: WORDS.has(id) })

const OWNERS = new Map([['pilot', 'You'], ['system', 'Anvil'], ['provider', 'The provider'], ['event', 'An external event']])
const NAMED = /^(session|story) ([a-z0-9-]+)$/

export const ownerLabel = (owner: string | undefined): string =>
  !owner ? 'owner not stated' : (OWNERS.get(owner) ?? owner.replace(NAMED, (_, kind: string, id: string) => `${kind === 'session' ? 'Session' : 'Story'} ${id}`))

const REJECTIONS = ['rejection_outstanding', 'rejection_unknown', 'pr_patch_changed']

/** First match wins. */
export const bandOf = (b: Blocking): Band => {
  if (b.condition === 'ended') return 'done'
  if (b.condition === 'observation_unavailable') return 'trouble'
  // An owner outside the closed set is the pilot's.
  if (b.condition === 'rejection_unknown' || b.condition === 'delivery_failed' || b.owner === 'pilot' || !(OWNERS.has(b.owner) || NAMED.test(b.owner))) return 'you'
  return b.condition === 'working' && b.owner.startsWith('session ') && !b.detail.some((d) => REJECTIONS.includes(d)) ? 'working' : 'waits'
}

export const blockingLine = (b: Blocking, now: number): BlockingLine => {
  const also = [...new Set(b.detail)].filter((d) => d !== b.condition).map((d) => conditionWords(d).words)
  return {
    what: conditionWords(b.condition).words,
    owner: ownerLabel(b.owner),
    ...(b.since === undefined ? {} : { since: `since ${stamp(b.since, now)} (${since((now - b.since) / 1000)})` }),
    ...(b.until === undefined ? {} : { until: `until ${stamp(b.until, now)}` }),
    ...(also.length ? { also: also.join(', ') } : {}),
  }
}

export const lastLine = (last: Transition, now: number): string => `${[last.kind, last.phase].filter(Boolean).join(' ')} by ${last.by} at ${stamp(last.at, now)}`
