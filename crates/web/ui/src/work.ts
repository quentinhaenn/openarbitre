// Work rows: one per work item, from `agents.session.list` (observed) and `agents.progress.list` (declared). Pure; the page passes `now`. Tested by work.test.ts.
import { hashOf } from './route.ts'
import { shownOf, silentLine, type Session } from './model.ts'
import { stateOf, STATE_WORDS, stepWord, titleOf, unfinished, waitingStep, type Story } from './progress.ts'
import { bandOf, conditionWords, ownerLabel, type Blocking, type View } from './view.ts'

/** you: the pilot must act; trouble: failed or unobservable; working; waits: a normal wait; done. Order is the sort order. */
export const BANDS = ['you', 'trouble', 'working', 'waits', 'done'] as const
export type Band = (typeof BANDS)[number]
export const BAND_WORDS: Record<Band, string> = { you: 'Needs you', trouble: 'Failed or unobservable', working: 'Working', waits: 'Waiting normally', done: 'Closed' }

export type Wait = { band: Band; cause: string; by: string; resume: string }
export type SessionView = { s: Session; wait: Wait; signal: string }
export type Link = { label: string; href: string }
export type WorkRow = {
  key: string
  title: string
  story?: Story
  band: Band
  step: string
  remaining: string
  progress?: { text: string; at: number; fresh: boolean }
  wait: Wait
  links: Link[]
  sessions: SessionView[]
  view?: View
}

const NOT_GUARANTEED = 'Automatic resume: not guaranteed.'
const NO_WATCH = 'Automatic resume: none yet, nothing watches this pull request.'
const rank = (b: Band) => BANDS.indexOf(b)

export const hhmm = (ms: number) => new Date(ms).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })
/** The time, with its date when it is not today's; no `now`, no date. */
export const stamp = (at: number, now?: number) =>
  now === undefined || new Date(at).toDateString() === new Date(now).toDateString() ? hhmm(at) : `${new Date(at).toLocaleDateString('en-GB', { day: 'numeric', month: 'short' })} ${hhmm(at)}`
/** " · 14:05" after the sender; nothing when no time is served. */
export const settleTime = (at: number, now: number): string => (at ? ` · ${stamp(at, now)}` : '')
export const since = (secs: number) => (secs < 90 ? `${Math.max(0, Math.round(secs))} s` : secs < 5400 ? `${Math.round(secs / 60)} min` : secs < 172800 ? `${Math.round(secs / 3600)} h` : `${Math.round(secs / 86400)} d`)

/** A session of an older attempt than the current one, both being known. */
export const replaced = (s: Session, attempt?: number) => s.attempt !== undefined && attempt !== undefined && s.attempt < attempt

/** What one session is doing, from the server's word only; a session that ended is judged against its story. */
export function sessionWait(s: Session, { story, othersWork = false, attempt, now, served = false, final = false }: { story?: Story; othersWork?: boolean; attempt?: number; now?: number; served?: boolean; final?: boolean } = {}): Wait {
  const w = shownOf(s)
  // Served facts first (docs/contract/ST-216.md, PR 2).
  const over = s.lifecycle === 'ended' || s.lifecycle === 'released'
  if (replaced(s, attempt)) return { band: 'done', cause: over ? 'Ended.' : 'Replaced by a newer attempt.', by: '', resume: '' }
  // The engine describes the item: an ended session adds no cause, unless a message to it is uncertain.
  const owes = owesSettling(s) && !final
  if (served && !owes && (over || (w === 'finished' && s.lifecycle !== 'lost'))) return { band: 'done', cause: 'Ended.', by: '', resume: '' }
  if (s.lifecycle === 'lost') {
    const why = LOST_WHY.get(s.lostWhy ?? '')
    return { band: 'trouble', cause: `Session lost${s.lostSince === undefined ? '' : ` since ${stamp(s.lostSince, now)}`}${why ? `, ${why}` : ''}: it may still be running.`, by: 'You, from its terminal.', resume: NOT_GUARANTEED }
  }
  if (s.observation === 'unavailable') return { band: 'trouble', cause: `This session cannot be observed${s.observationSince === undefined ? '' : ` since ${stamp(s.observationSince, now)}`}.`, by: 'You, from its terminal.', resume: NOT_GUARANTEED }
  if (w === 'waiting_permission') return { band: 'you', cause: 'Asking a permission.', by: 'You can lift it.', resume: 'Resumes when you answer.' }
  if (w === 'waiting_answer') return { band: 'you', cause: 'Waiting for your answer.', by: 'You can lift it.', resume: 'Resumes when you answer.' }
  if (owes) {
    const n = s.unconfirmedReplies!
    return { band: 'you', cause: `${n === 1 ? 'A message' : `${n} messages`} to this session may not have arrived: it gets no other until you say.`, by: 'You: say whether it arrived.', resume: 'Resumes when you answer.' }
  }
  if (w === 'silent' && !s.lifecycle) return { band: 'trouble', cause: `${silentLine(s) ?? 'No sign of activity'}: the observation is stale, the process may still be alive.`, by: 'You, from its terminal.', resume: NOT_GUARANTEED }
  if (w === 'unknown' || w === 'not_found') return { band: 'trouble', cause: 'This session cannot be observed: no recent report.', by: 'You, from its terminal.', resume: NOT_GUARANTEED }
  if (w === 'finished') {
    const closed = !story || story.end !== '' || othersWork
    return closed ? { band: 'done', cause: 'Ended.', by: '', resume: '' } : { band: 'you', cause: 'Ended without a verified result.', by: 'You: read its terminal, then relaunch or close it.', resume: NOT_GUARANTEED }
  }
  if (w === 'idle') return { band: 'waits', cause: 'Idle: it asks nothing.', by: 'Whoever hands it work.', resume: NOT_GUARANTEED }
  return { band: 'working', cause: '', by: '', resume: '' }
}

const LOST_WHY = new Map([['launcher_died', 'the launcher died during the start'], ['no_reference', 'the tool gave no reference'], ['timed_out', 'the start timed out'], ['declared', 'as you declared']])
const LIFECYCLE = new Map([['reserved', 'Reserved'], ['running', 'Running'], ['ended', 'Ended'], ['lost', 'Lost'], ['released', 'Released']])
const ENDED_AS = new Map([['stopped', 'stopped'], ['not_found', 'not found']])
const OBSERVED = new Map([['active', 'working'], ['waiting_permission', 'waiting for your permission'], ['inactive', 'idle'], ['stopped', 'stopped'], ['not_found', 'not found']])

const count = (n: number | undefined, what: string) => (n ? `${n} message${n === 1 ? '' : 's'} ${what}` : '')

/** The observed model, else the assigned one said as such. */
const modelWords = ({ modelAssigned: a, modelEffective: e, modelGap }: Session): string =>
  e ? `Model: ${e}${modelGap && a ? `, not the assigned ${a}` : ''}` : a ? `Model: ${a} (assigned, not observed)` : ''

/** The served facts of a session, in words; empty for a server without them (ST-211 WK-10, 11, 13). */
export function sessionFacts(s: Session, { attempt, now }: { attempt?: number; now?: number } = {}): string[] {
  if (!s.lifecycle) return []
  const how = s.lifecycle === 'ended' ? ENDED_AS.get(s.endedAs ?? '') : undefined
  const seen = s.observation === 'unavailable' && s.observationSince !== undefined ? `Cannot observe since ${stamp(s.observationSince, now)}` : s.observation ? `Observed: ${OBSERVED.get(s.observation) ?? 'unknown: no recent report'}` : ''
  return [
    `${LIFECYCLE.get(s.lifecycle) ?? 'Unknown lifecycle'}${how ? ` (${how})` : ''}`,
    Number.isInteger(s.attempt) && s.attempt! > 0 ? `a${s.attempt}` : '',
    replaced(s, attempt) ? `superseded by a${attempt}` : '',
    modelWords(s),
    seen,
    count(s.pendingReplies, 'waiting'),
    count(s.unconfirmedReplies, 'not confirmed'),
  ].filter(Boolean)
}

/** Agents under their orchestrator: it first, then the sessions it started, then the rest (server order kept). */
export const underOrchestrator = (ss: Session[]): Session[] => {
  const orch = new Set(ss.filter((s) => s.orchestrates).map((s) => s.id))
  const rank = (s: Session) => (s.orchestrates ? 0 : orch.has(s.parent) ? 1 : 2)
  return [...ss].sort((a, b) => rank(a) - rank(b))
}

const byText = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0)

/** Orchestrating first, current attempt, then newest, then id; unnumbered last (ST-211 WK-15). */
const orderSessions = (ss: Session[], attempt: number): Session[] => {
  const n = (s: Session) => (s.attempt === attempt ? Infinity : (s.attempt ?? -Infinity))
  return [...ss].sort((a, b) => Number(!!b.orchestrates) - Number(!!a.orchestrates) || (n(a) === n(b) ? byText(a.id, b.id) : n(b) - n(a)))
}

const liveTasks = (s: Story) => s.tasks.filter((t) => t.status !== 'abandoned')
// A task's `pr` is a planned PR index or a GitHub number, unmarked: it says one is planned, never which.
const plansPr = (s: Story) => s.tasks.some((t) => t.pr > 0)

/** The wait of the work item itself, from its declared state. Null: nothing declared holds it. */
function storyWait(s: Story, live: boolean, pr?: number): Wait | null {
  const st = stateOf(s)
  if (st === 'unreadable') return { band: 'trouble', cause: 'Its record cannot be read.', by: 'You, in the repository.', resume: NOT_GUARANTEED }
  if (st === 'ended') return { band: 'done', cause: s.end === 'ended' ? 'Closed.' : `Closed: ${s.end.replace('_', ' ')}.`, by: '', resume: '' }
  if (st === 'waiting') return { band: 'you', cause: `Waiting for your review: ${stepWord(waitingStep(s))}.`, by: 'You can lift it.', resume: 'Resumes once you validate it.' }
  const blocked = s.tasks.find((t) => t.status === 'blocked')
  if (blocked) return { band: 'trouble', cause: `Task ${blocked.id} is blocked${blocked.note ? `: ${blocked.note}` : ' (no reason declared)'}.`, by: 'Not declared.', resume: NOT_GUARANTEED }
  const tasks = liveTasks(s)
  if (!live && plansPr(s) && tasks.length > 0 && tasks.every((t) => t.status === 'done')) return { band: 'waits', cause: `Declared complete${pr ? ` with pull request #${pr}` : ''}; its merge is not observed.`, by: 'The reviewer, or you in Review.', resume: NO_WATCH }
  return null
}

/** The wait of a work item as served (docs/contract/ST-217.md). */
function servedWait(b: Blocking): Wait {
  const band = bandOf(b)
  return { band, cause: conditionWords(b.condition).words, by: `Owner: ${ownerLabel(b.owner)}.`, resume: band === 'working' || band === 'done' ? '' : NOT_GUARANTEED }
}

/** The work item is over, as served or as declared. */
const isFinal = (view?: View, story?: Story) => !!story?.end || view?.blocking?.condition === 'ended'

const raised = (v?: View) => !!v?.blocking && v.blocking.condition !== 'ended'

const taskAt = (t: { at: string }) => Date.parse(t.at)

function progressOf(s: Story, lastVisit: number): WorkRow['progress'] {
  const t = s.tasks.filter((x) => Number.isFinite(taskAt(x))).sort((a, b) => taskAt(b) - taskAt(a))[0]
  return t ? { text: `${t.id} ${t.status.replace('_', ' ')}${t.note ? `: ${t.note}` : ''}`, at: taskAt(t), fresh: taskAt(t) > lastVisit } : undefined
}

/** "8 of 10 tasks" counts tasks, not time; with no tasks the last milestone is all there is. */
export function remainingOf(s?: Story): string {
  if (!s) return 'Unknown: no declared work item.'
  const tasks = liveTasks(s)
  if (tasks.length > 0) return `${tasks.filter((t) => t.status === 'done').length} of ${tasks.length} tasks done`
  const last = [...s.steps].reverse().find((x) => x.state === 'validated' || x.state === 'done')
  return last ? `No task list. Last milestone: ${last.name}.` : 'No task list and no milestone yet.'
}

const stepOf = (s?: Story) => {
  if (s?.current) return `Step: ${s.current}`
  if (!s || s.steps.length === 0) return 'No step declared'
  const none = unfinished(s.steps)
  if (none) return STATE_WORDS[none]
  return s.steps.some((x) => x.state === 'deferred') ? 'Remaining steps deferred' : 'All steps finished'
}

/** Worst band wins; the cause shown is the first of that band. */
const worst = (ws: Wait[]): Wait => ws.slice().sort((a, b) => rank(a.band) - rank(b.band))[0] ?? { band: 'waits', cause: 'Nothing running.', by: '', resume: NOT_GUARANTEED }

export function buildRows(sessions: Session[], stories: Story[], observedAt: number, lastVisit: number, views: View[] = []): WorkRow[] {
  const named = new Map<string, View[]>()
  for (const v of views) named.set(v.chantier.toLowerCase(), [...(named.get(v.chantier.toLowerCase()) ?? []), v])
  // The row of lowercased name `k` in project `p` ('' or absent: unknown).
  const keyOf = (k: string, p = '') => {
    const vs = named.get(k)
    return !p || !vs || (vs.length === 1 && (!vs[0].project || vs[0].project === p)) ? k : `${k}@${p}`
  }
  const storyKey = (s: Story) => keyOf(s.story.toLowerCase(), s.project)
  const byStory = new Map(stories.map((s) => [storyKey(s), s]))
  const groups = new Map<string, Session[]>()
  for (const s of sessions) {
    const k = s.chantier ? keyOf(s.chantier.toLowerCase(), s.project) : ''
    groups.set(k, [...(groups.get(k) ?? []), s])
  }
  const keys = new Set([...groups.keys()].filter((k) => k !== ''))
  for (const s of stories) if (!s.end && (s.tasks.some((t) => t.status === 'in_progress' || t.status === 'blocked') || stateOf(s) === 'waiting' || stateOf(s) === 'unreadable' || plansPr(s))) keys.add(storyKey(s))
  const byView = new Map<string, View>()
  for (const [k, vs] of named) for (const v of vs) {
    const key = vs.length === 1 ? k : `${k}@${v.project}`
    byView.set(key, v)
    if (raised(v)) keys.add(key)
  }
  const rows = [...keys].map((k): WorkRow => {
    const view = byView.get(k)
    const story = byStory.get(k)
    const members = groups.get(k) ?? []
    const ss = view?.attempt === undefined ? underOrchestrator(members) : orderSessions(members, view.attempt)
    const shown = ss.map((s): SessionView => ({ s, wait: sessionWait(s, { story, served: !!view, final: isFinal(view, story), othersWork: ss.some((o) => o !== s && shownOf(o) === 'working'), attempt: view?.attempt, now: observedAt }), signal: `Observed ${hhmm(s.observedAt ?? observedAt)} · ${s.silentSecs === undefined ? 'last activity unknown' : `last activity ${since(s.silentSecs)} ago`}` }))
    const live = shown.some((v) => v.wait.band === 'working')
    // An unreadable record outranks what is served; else a served blocking replaces the story's wait.
    const sw = view?.blocking && !(story && stateOf(story) === 'unreadable') ? servedWait(view.blocking) : story ? storyWait(story, live, view?.pr) : null
    const wait = worst([...shown.filter((v) => v.wait.band !== 'done').map((v) => v.wait), ...(sw ? [sw] : []), ...(shown.length === 0 && !sw ? [{ band: 'waits' as const, cause: 'No session is running on it.', by: 'You, or an orchestrator.', resume: NOT_GUARANTEED }] : [])])
    const pr = view?.pr
    const links: Link[] = [...(story ? [{ label: 'Open the work item', href: hashOf({ page: 'roadmap', project: view?.project || undefined, g: story.story }) }] : []), ...(pr || (story && plansPr(story)) ? [{ label: pr ? `Pull request #${pr} in Review` : 'Open Review', href: '#/review' }] : [])]
    const at = k.indexOf('@')
    const name = story ? [story.story, titleOf(story)].filter(Boolean).join(' · ') : at < 0 ? k : (view?.chantier ?? k.slice(0, at))
    const title = at < 0 ? name : `${name} · ${k.slice(at + 1) || 'no project'}`
    return { key: k, title, story, view, band: wait.band, step: stepOf(story), remaining: remainingOf(story), progress: story ? progressOf(story, lastVisit) : undefined, wait, links, sessions: shown }
  })
  return rows.filter((r) => r.story || raised(r.view) || r.sessions.some((v) => v.wait.band !== 'done')).sort((a, b) => rank(a.band) - rank(b.band) || lastAt(b) - lastAt(a) || byText(a.key, b.key))
}

// 0: no step served, sorts after those with one (ST-211 WK-32).
const lastAt = (r: WorkRow) => r.view?.last?.at ?? 0

/** The row itself asks for the decision, first or behind another condition. */
export const asksDecision = ({ view, story }: WorkRow): boolean => {
  const b = view?.blocking
  return b ? b.condition === 'waiting_pilot' || b.detail.includes('waiting_pilot') : !!story && stateOf(story) === 'waiting'
}

/** Where a Needs you row leads: a decision to take opens the work item, the rest opens Work. */
export const askHref = (row: WorkRow): string => (asksDecision(row) ? hashOf({ page: 'roadmap', project: row.view?.project || undefined, g: row.story?.story ?? row.view!.chantier }) : '#/agents')

/** Sessions no work item holds: orchestrators and loose agents. */
export const looseSessions = (sessions: Session[]): Session[] => underOrchestrator(sessions.filter((s) => !s.chantier))

/** The session waits for a permission or an answer. */
export const asking = (s: Session) => ['waiting_permission', 'waiting_answer'].includes(shownOf(s))
const first = <T>(xs: T[], is: (x: T) => boolean): T[] => [...xs.filter(is), ...xs.filter((x) => !is(x))]

/** The loose sessions that need the pilot, those asking first. */
export const looseAsks = (sessions: Session[]): Session[] => first(looseSessions(sessions).filter((s) => owesSettling(s) || sessionWait(s).band === 'you'), asking)

/** The rows in the order they had on screen, new ones last (docs/product-direction.md §2). */
export const steady = <T extends { key: string }>(rows: T[], was: string[]): T[] => {
  const at = (r: T) => (was.includes(r.key) ? was.indexOf(r.key) : was.length)
  return [...rows].sort((a, b) => at(a) - at(b))
}

/** Needs you takes only what falls to the pilot or has failed, permission requests first; a normal wait stays in Work. */
export const needsRows = (rows: WorkRow[]): WorkRow[] => first(rows.filter((r) => r.band === 'you' || r.band === 'trouble'), (r) => r.sessions.some((v) => v.wait.band === 'you' && asking(v.s)))

/** "2 need you · 1 working · 1 waits normally": what to scan first. */
export const countsLine = (rows: WorkRow[]): string => {
  const n = (b: Band) => rows.filter((r) => r.band === b).length
  return `${n('you')} need you · ${n('trouble')} failed or unobservable · ${n('working')} working · ${n('waits')} waiting normally`
}

/** The session has a message whose delivery only the pilot can settle; until then it gets no other. */
export const owesSettling = (s: Session): boolean => (s.unconfirmedReplies ?? 0) > 0 && s.lifecycle !== 'released'

/** Who holds the current attempt, from served facts only; it never picks between two (ST-211 WK-14). */
export const authorityLine = (attempt: number | undefined, sessions: Session[], final: boolean): string => {
  if (final) return 'No session holds authority: the work item is final.'
  if (attempt === undefined) return 'Authority is not reported yet.'
  const byId = (ss: Session[]) => [...ss].sort((a, b) => byText(a.id, b.id))
  const holders = byId(sessions.filter((s) => s.attempt === attempt && !s.fenced && (s.lifecycle === 'running' || s.lifecycle === 'reserved')))
  if (holders.length > 1) return `${holders.length === 2 ? 'Two' : holders.length} sessions claim attempt a${attempt}: ${holders.map((s) => s.id).join(', ')}. Anvil does not pick one.`
  if (holders.length === 1) return `Session ${holders[0].id} holds authority: attempt a${attempt} is current and the session is ${holders[0].lifecycle === 'running' ? 'running' : 'starting'}.`
  const maybe = byId(sessions.filter((s) => s.attempt !== undefined && ((s.lifecycle === 'lost' && s.attempt <= attempt) || (s.lifecycle === 'running' && (s.fenced || s.attempt < attempt)))))
  if (maybe.length === 0) return `No session holds authority: no session of attempt a${attempt} is live.`
  return `No session holds authority. Session${maybe.length === 1 ? '' : 's'} ${maybe.map((s) => `${s.id} (attempt a${s.attempt})`).join(', ')} may still be running.`
}

/** The authority line of a row; none when nothing is served, or when the served owner is a session this row does not list. */
export const authorityFor = ({ view, story, sessions }: WorkRow): string => {
  if (!view || (view.attempt === undefined && sessions.length === 0)) return ''
  const owner = view.blocking?.owner ?? ''
  if (owner.startsWith('session ') && !sessions.some((v) => `session ${v.s.id}` === owner)) return ''
  return authorityLine(view.attempt, sessions.map((v) => v.s), isFinal(view, story))
}

/** Said over rows that are no longer refreshed (ST-211 WK-45); empty when live or still loading. */
export const lastKnownLine = (conn: string, hasRead: boolean): string =>
  hasRead && (conn === 'down' || conn === 'loading') ? 'Last known state, not live: the local service is not answering.' : ''
