// Work rows: one per work item, from `agents.session.list` (observed) and `agents.progress.list` (declared). Pure; the page passes `now`. Tested by work.test.ts.
import { shownOf, silentLine, type Session } from './model.ts'
import { stateOf, titleOf, type Story } from './progress.ts'
import type { View } from './view.ts'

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
export const since = (secs: number) => (secs < 90 ? `${Math.max(0, Math.round(secs))} s` : secs < 5400 ? `${Math.round(secs / 60)} min` : secs < 172800 ? `${Math.round(secs / 3600)} h` : `${Math.round(secs / 86400)} d`)

/** What one session is doing, from the server's word only; a session that ended is judged against its story. */
export function sessionWait(s: Session, story?: Story, othersWork = false): Wait {
  const w = shownOf(s)
  if (w === 'waiting_permission') return { band: 'you', cause: 'Asking a permission.', by: 'You can lift it.', resume: 'Resumes when you answer.' }
  if (w === 'waiting_answer') return { band: 'you', cause: 'Waiting for your answer.', by: 'You can lift it.', resume: 'Resumes when you answer.' }
  if (w === 'silent') return { band: 'trouble', cause: `${silentLine(s) ?? 'No sign of activity'}: the observation is stale, the process may still be alive.`, by: 'You, from its terminal.', resume: NOT_GUARANTEED }
  if (w === 'unknown' || w === 'not_found') return { band: 'trouble', cause: 'This session cannot be observed: no recent report.', by: 'You, from its terminal.', resume: NOT_GUARANTEED }
  if (w === 'finished') {
    const closed = !story || story.end !== '' || othersWork
    return closed ? { band: 'done', cause: 'Ended.', by: '', resume: '' } : { band: 'you', cause: 'Ended without a verified result.', by: 'You: read its terminal, then relaunch or close it.', resume: NOT_GUARANTEED }
  }
  if (w === 'idle') return { band: 'waits', cause: 'Idle: it asks nothing.', by: 'Whoever hands it work.', resume: NOT_GUARANTEED }
  return { band: 'working', cause: '', by: '', resume: '' }
}

/** The served facts of a session, in words; empty for a server without them. */
export const sessionFacts = (_s: Session): string[] => []

/** Agents under their orchestrator: it first, then the sessions it started, then the rest (server order kept). */
export const underOrchestrator = (ss: Session[]): Session[] => {
  const orch = new Set(ss.filter((s) => s.orchestrates).map((s) => s.id))
  const rank = (s: Session) => (s.orchestrates ? 0 : orch.has(s.parent) ? 1 : 2)
  return [...ss].sort((a, b) => rank(a) - rank(b))
}

const prOf = (s: Story) => s.tasks.reduce((n, t) => t.pr || n, 0)

/** The wait of the work item itself, from its declared state. Null: nothing declared holds it. */
function storyWait(s: Story, live: boolean): Wait | null {
  const st = stateOf(s)
  if (st === 'unreadable') return { band: 'trouble', cause: 'Its record cannot be read.', by: 'You, in the repository.', resume: NOT_GUARANTEED }
  if (st === 'ended') return { band: 'done', cause: s.end === 'ended' ? 'Closed.' : `Closed: ${s.end.replace('_', ' ')}.`, by: '', resume: '' }
  if (st === 'waiting') return { band: 'you', cause: 'The plan waits for your review.', by: 'You can lift it.', resume: 'Resumes once you validate the plan.' }
  const blocked = s.tasks.find((t) => t.status === 'blocked')
  if (blocked) return { band: 'trouble', cause: `Task ${blocked.id} is blocked${blocked.note ? `: ${blocked.note}` : ' (no reason declared)'}.`, by: 'Not declared.', resume: NOT_GUARANTEED }
  const pr = prOf(s)
  if (!live && pr > 0 && s.tasks.length > 0 && s.tasks.every((t) => t.status === 'done')) return { band: 'waits', cause: `Declared complete with pull request #${pr}; its merge is not observed.`, by: 'The reviewer, or you in Review.', resume: NO_WATCH }
  return null
}

const stamp = (t: { at: string }) => Date.parse(t.at)

function progressOf(s: Story, lastVisit: number): WorkRow['progress'] {
  const t = s.tasks.filter((x) => Number.isFinite(stamp(x))).sort((a, b) => stamp(b) - stamp(a))[0]
  return t ? { text: `${t.id} ${t.status.replace('_', ' ')}${t.note ? `: ${t.note}` : ''}`, at: stamp(t), fresh: stamp(t) > lastVisit } : undefined
}

/** "8 of 10 tasks" counts tasks, not time; with no tasks the last milestone is all there is. */
export function remainingOf(s?: Story): string {
  if (!s) return 'Unknown: no declared work item.'
  if (s.tasks.length > 0) return `${s.tasks.filter((t) => t.status === 'done').length} of ${s.tasks.length} tasks done`
  const last = [...s.steps].reverse().find((x) => x.state === 'validated')
  return last ? `No task list. Last milestone: ${last.name}.` : 'No task list and no milestone yet.'
}

const stepOf = (s?: Story) => (s ? (s.current ? `Step: ${s.current}` : s.steps.length > 0 ? 'All steps validated' : 'No step declared') : 'No step declared')

/** Worst band wins; the cause shown is the first of that band. */
const worst = (ws: Wait[]): Wait => ws.slice().sort((a, b) => rank(a.band) - rank(b.band))[0] ?? { band: 'waits', cause: 'Nothing running.', by: '', resume: NOT_GUARANTEED }

export function buildRows(sessions: Session[], stories: Story[], observedAt: number, lastVisit: number, _views: View[] = []): WorkRow[] {
  const byStory = new Map(stories.map((s) => [s.story.toLowerCase(), s]))
  const groups = new Map<string, Session[]>()
  for (const s of sessions) {
    const k = s.chantier ? s.chantier.toLowerCase() : ''
    groups.set(k, [...(groups.get(k) ?? []), s])
  }
  const keys = new Set([...groups.keys()].filter((k) => k !== ''))
  for (const s of stories) if (!s.end && (s.tasks.some((t) => t.status === 'in_progress' || t.status === 'blocked') || stateOf(s) === 'waiting' || stateOf(s) === 'unreadable' || prOf(s) > 0)) keys.add(s.story.toLowerCase())
  const rows = [...keys].map((k): WorkRow => {
    const story = byStory.get(k)
    const ss = underOrchestrator(groups.get(k) ?? [])
    const views = ss.map((s): SessionView => ({ s, wait: sessionWait(s, story, ss.some((o) => o !== s && shownOf(o) === 'working')), signal: `Observed ${hhmm(observedAt)} · ${s.silentSecs === undefined ? 'last activity unknown' : `last activity ${since(s.silentSecs)} ago`}` }))
    const live = views.some((v) => v.wait.band === 'working')
    const sw = story ? storyWait(story, live) : null
    const wait = worst([...views.filter((v) => v.wait.band !== 'done').map((v) => v.wait), ...(sw ? [sw] : []), ...(views.length === 0 && !sw ? [{ band: 'waits' as const, cause: 'No session is running on it.', by: 'You, or an orchestrator.', resume: NOT_GUARANTEED }] : [])])
    const pr = story ? prOf(story) : 0
    const links: Link[] = [...(story ? [{ label: 'Open the work item', href: `#/roadmap?g=${encodeURIComponent(story.story)}` }] : []), ...(pr ? [{ label: `Pull request #${pr} in Review`, href: '#/review' }] : [])]
    return { key: k, title: story ? `${story.story} · ${titleOf(story) || 'untitled'}` : k, story, band: wait.band, step: stepOf(story), remaining: remainingOf(story), progress: story ? progressOf(story, lastVisit) : undefined, wait, links, sessions: views }
  })
  return rows.filter((r) => r.story || r.sessions.some((v) => v.wait.band !== 'done')).sort((a, b) => rank(a.band) - rank(b.band) || a.key.localeCompare(b.key))
}

/** Sessions no work item holds: orchestrators and loose agents. */
export const looseSessions = (sessions: Session[]): Session[] => underOrchestrator(sessions.filter((s) => !s.chantier))

/** Needs you takes only what falls to the pilot or has failed; a normal wait stays in Work. */
export const needsRows = (rows: WorkRow[]): WorkRow[] => rows.filter((r) => r.band === 'you' || r.band === 'trouble')

/** "2 need you · 1 working · 1 waits normally": what to scan first. */
export const countsLine = (rows: WorkRow[]): string => {
  const n = (b: Band) => rows.filter((r) => r.band === b).length
  return `${n('you')} need you · ${n('trouble')} failed or unobservable · ${n('working')} working · ${n('waits')} waiting normally`
}
