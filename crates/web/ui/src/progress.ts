// Story progress (ST-52): rows of `agents.progress.list` and the pure rules the screens use.
import { list, num, str, strings, type Obj, type Result } from './api.ts'
import { ageWords } from './orchestrator.ts'

export const ACTION = 'agents.progress.list'

export type Step = { name: string; state: string; reason: string }
export type Task = { id: string; status: string; note: string; at: string; pr: number }
export type Story = {
  story: string
  project?: string
  title: string
  kind: string
  repo: string
  source: string
  current: string
  waiting: string
  end: string
  steps: Step[]
  tasks: Task[]
  plan: { effort: string; delivery: string; watch: string }
  decision: string
  /** The work item's alert kind (`cap_reached`, `cycle_lightened`, ...), empty when none; from `agents.chantier.list`. */
  alert: string
  /** `rev` and `digest` the pilot read, from `agents.chantier.list`: sent back with every decision (ST-208 RG-208-50). */
  rev?: number
  digest?: string
  unreadable: boolean
}

export function toStories(d: Obj): Story[] {
  return list(d, 'stories').flatMap((o) => {
    const story = str(o, 'story')
    if (!story) return []
    const plan = (o.plan && typeof o.plan === 'object' ? o.plan : {}) as Obj
    return [{
      story,
      title: str(o, 'title') ?? '',
      kind: str(o, 'kind') ?? '',
      repo: str(o, 'repo') ?? '',
      source: str(o, 'source') ?? '',
      current: str(o, 'current') ?? '',
      waiting: str(o, 'waiting') ?? '',
      end: str(o, 'end') ?? '',
      steps: list(o, 'steps').map((s) => ({ name: str(s, 'name') ?? '', state: str(s, 'state') ?? '', reason: str(s, 'reason') ?? '' })),
      tasks: list(o, 'tasks').flatMap((t) => (str(t, 'id') ? [{ id: str(t, 'id')!, status: str(t, 'status') ?? 'todo', note: str(t, 'note') ?? '', at: str(t, 'at') ?? '', pr: num(t, 'pr') ?? 0 }] : [])),
      plan: { effort: str(plan, 'effort') ?? '', delivery: str(plan, 'delivery') ?? '', watch: str(plan, 'watch') ?? '' },
      decision: str(o, 'decision') ?? '',
      alert: '',
      unreadable: o.unreadable === true,
    }]
  })
}

/** The server takes absolute paths only and refuses the whole call otherwise, at most 20 a call: every repository, in groups (ST-233). */
export function repoGroups(repos: string[]): string[][] {
  const all = [...new Set(repos.filter((r) => r.startsWith('/')))]
  return Array.from({ length: Math.max(1, Math.ceil(all.length / 20)) }, (_, i) => all.slice(i * 20, (i + 1) * 20))
}
/** The first 20 absolute repositories, for the actions asked once. */
export const absolute = (repos: string[]): string[] => repoGroups(repos)[0]

/** The answers to the groups as one list, a failed group left out (`storiesNotRead` names it); `null` when none answered. Each carries the whole store, kept once. */
export function joinStories(answers: Result[] | null): Story[] | null {
  const data = (answers ?? []).flatMap((a) => (a.ok ? [a.data] : []))
  if (!data.length) return null
  return data.flatMap((d, i) => toStories(d).filter((s) => i === 0 || s.source !== 'store')).sort((a, b) => (a.story.toLowerCase() < b.story.toLowerCase() ? -1 : a.story.toLowerCase() > b.story.toLowerCase() ? 1 : 0))
}

/** The repositories whose stories were refused, with the reason: a hole is never silent (ST-233). */
export const storiesNotRead = (repos: string[], answers: Result[] | null): string[] =>
  repoGroups(repos).flatMap((g, i) => { const a = answers?.[i]; return a && !a.ok ? [`${g.join(', ') || 'the store'}: ${a.message || a.id}`] : [] })

/** A project's stories: those whose repository is one of its own, whatever their source. */
export const ofProject = (all: Story[], repos: string[]): Story[] => all.filter((s) => repos.includes(s.repo))

// ---- the 8 columns (frame 09.2) ----

export const COLUMNS = ['Story', 'Specs', 'Architecture', 'Plan', 'Challenge', 'Test scaffold', 'Build', 'Review'] as const
const STEP_WORDS = new Map([['archi', 'architecture'], ['da', 'challenge'], ['skeleton', 'test scaffold'], ['impl', 'build']])
/** A step name in words; an unknown one verbatim. */
export const stepWord = (name: string): string => STEP_WORDS.get(name) ?? name

export type CellState = 'validated' | 'done' | 'admin' | 'deferred' | 'abandoned' | 'unknown' | 'progress' | 'waiting' | 'todo' | 'skipped' | 'na'
export type Cell = { label: string; state: CellState; reason?: string }

/** Columns (0-based) a step name fills; the store's `code` covers scaffold and build. */
function slots(name: string): number[] {
  if (name === 'code') return [5, 6]
  if (name.startsWith('impl')) return [6]
  if (name.startsWith('review')) return [7]
  if (name.startsWith('devil')) return [4]
  const i = ['story', 'specs', 'archi', 'plan', 'da', 'skeleton'].indexOf(name)
  return i < 0 ? [] : [i]
}

function cellOf(s: Step): CellState {
  if (s.state === 'validated' || s.state === 'done' || s.state === 'deferred' || s.state === 'abandoned' || s.state === 'unknown') return s.state
  if (s.state === 'admin_closed') return 'admin'
  if (s.state === 'in_progress') return 'progress'
  if (s.state === 'to_validate') return 'waiting'
  if (s.state === 'skipped') return /not required/i.test(s.reason) ? 'na' : 'skipped'
  return 'todo'
}

/** Eight cells; a step the story does not have is "not required" (light cycle, store cycle), none at all for an unreadable story. */
export function cells(s: Story): Cell[] {
  const out: Cell[] = COLUMNS.map((label) => ({ label, state: s.unreadable ? 'todo' : 'na' }))
  for (const step of s.steps) {
    const state = cellOf(step)
    const reason = WITH_REASON.includes(state) ? step.reason : ''
    for (const i of slots(step.name)) out[i] = { label: out[i].label, state, ...(reason && { reason }) }
  }
  return out
}
const WITH_REASON: CellState[] = ['skipped', 'admin', 'deferred', 'abandoned', 'unknown']

export const CELL_WORDS: Record<CellState, string> = { validated: 'validated by the pilot', done: 'finished, no validation recorded', admin: 'closed administratively, not validated', deferred: 'deferred', abandoned: 'abandoned', unknown: 'unknown status', progress: 'in progress', waiting: 'waiting for you', todo: 'not started', skipped: 'skipped', na: 'not required for this kind of code' }
/** A cell in words, with its recorded reason or raw status. */
export const cellWords = (c: Cell): string => (c.reason ? `${CELL_WORDS[c.state]}: ${c.reason}` : CELL_WORDS[c.state])

// ---- kind of code, state ----

/** The mark of each state, so none is told by colour alone (ST-233). */
export const CELL_MARK: Record<CellState, 'check' | 'loader' | 'bang' | 'question' | 'skip' | 'lock' | 'pause' | 'ban' | ''> = { validated: 'check', done: 'check', admin: 'lock', deferred: 'pause', abandoned: 'ban', unknown: 'question', progress: 'loader', waiting: 'bang', todo: '', skipped: 'skip', na: '' }

const KIND: Record<string, string> = { full: 'Critical', std: 'Normal', gen: 'Generic' }
export const kindWord = (kind: string): string => KIND[kind] ?? ''

/** The title without the leading "ST-52 — " the files carry. */
export function titleOf(s: Story): string {
  const t = s.title.trim()
  const rest = t.slice(s.story.length)
  return t.toLowerCase().startsWith(s.story.toLowerCase()) && /^[\s—–:-]/.test(rest) ? rest.replace(/^[\s—–:-]+/, '') : t
}

export type State = 'unreadable' | 'waiting' | 'ended' | 'deferred' | 'abandoned' | 'closed' | 'inapplicable' | 'done' | 'progress' | 'todo'
/** What a story with no step finished is called: empty when one was, or when a step is neither skipped, closed nor abandoned (ST-233). */
export const unfinished = (steps: Step[]): 'abandoned' | 'closed' | 'inapplicable' | '' => {
  if (steps.length === 0 || !steps.every((x) => ['skipped', 'admin_closed', 'abandoned'].includes(x.state))) return ''
  if (steps.some((x) => x.state === 'admin_closed')) return 'closed'
  return steps.some((x) => x.state === 'abandoned') ? 'abandoned' : 'inapplicable'
}
export function stateOf(s: Story): State {
  if (s.unreadable) return 'unreadable'
  if (s.end) return 'ended'
  if (s.waiting === 'plan' || s.steps.some((x) => x.state === 'to_validate')) return 'waiting'
  if (s.current === '' && s.steps.some((x) => x.state === 'deferred')) return 'deferred'
  if (s.steps.length > 0 && s.current === '') return unfinished(s.steps) || 'done'
  if (s.steps.some((x) => x.state === 'validated' || x.state === 'done' || x.state === 'in_progress')) return 'progress'
  return 'todo'
}

const END: Record<string, string> = { ended: 'Ended', abandoned: 'Abandoned', outside_cycle: 'Outside the cycle' }
export const STATE_WORDS: Record<Exclude<State, 'ended'>, string> = { unreadable: 'Unreadable', waiting: 'Waiting for you', deferred: 'Deferred', abandoned: 'Abandoned', closed: 'Closed', inapplicable: 'No applicable step', done: 'Done', progress: 'In progress', todo: 'Not started' }
export const stateWord = (s: Story): string => {
  const st = stateOf(s)
  return st === 'ended' ? (END[s.end] ?? 'Ended') : STATE_WORDS[st]
}

/** The step a declared story waits on; empty when it waits on none. */
export const waitingStep = (s: Story): string => s.steps.find((x) => x.state === 'to_validate')?.name ?? s.waiting

export const finished = (s: Story): boolean => ['done', 'abandoned', 'closed', 'inapplicable', 'ended'].includes(stateOf(s))

const OVER = ['done', 'validated', 'admin_closed', 'abandoned', 'skipped']
/** Tasks still open in a story whose steps are all over (ST-233). */
export const openTasks = (s: Story): number =>
  s.steps.length > 0 && s.steps.every((x) => OVER.includes(x.state)) ? s.tasks.filter((t) => ['todo', 'in_progress', 'blocked'].includes(t.status)).length : 0
export const openTasksLine = (n: number): string => (n ? `${n} ${n === 1 ? 'task' : 'tasks'} still open` : '')
/** What a view that sets finished stories aside still shows. */
export const notDone = (s: Story): boolean => !finished(s) || openTasks(s) > 0

export function summary(all: Story[]) {
  const n = (st: State) => all.filter((s) => stateOf(s) === st).length
  return { total: all.length, done: all.filter(finished).length, waiting: n('waiting'), running: n('progress') }
}

// ---- waiting for me (frame 09.1) and Needs you (frame 06.3) ----

/** Stories whose plan waits for the pilot. */
export const waitingForPlan = (all: Story[]): Story[] => all.filter((s) => s.waiting === 'plan')

export type PlanEntry = { id: string; story: string; title: string }
/** The "plan review" entries merged into a project's Needs you list; opens the panel of `story`. */
export const needsEntries = (all: Story[]): PlanEntry[] =>
  waitingForPlan(all).map((s) => ({ id: `plan:${s.story}`, story: s.story, title: `Review the plan: ${titleOf(s) || s.story}` }))

// ---- plan review (frame 06) ----

export type Group = { header: string; tasks: Task[] }
/** Tasks grouped by planned PR in order; a task with no `pr` is in PR 1. */
export function groups(tasks: Task[]): Group[] {
  const by = new Map<number, Task[]>()
  for (const t of tasks) by.set(t.pr || 1, [...(by.get(t.pr || 1) ?? []), t])
  const keys = [...by.keys()].sort((a, b) => a - b)
  return keys.map((k, i) => {
    const ts = by.get(k)!
    const range = ts.length > 1 ? `${ts[0].id} to ${ts[ts.length - 1].id}` : ts[0].id
    return { header: `Planned PR ${i + 1} of ${keys.length}: ${range}`, tasks: ts }
  })
}

/** A task's last update as a short age ("3 h ago"); text that is not a date is shown as it came. */
export function sinceWords(at: string, now: number): string {
  const t = Date.parse(at)
  return Number.isNaN(t) ? at : (ageWords((now - t) / 1000) ?? 'just now')
}

export const TASK_WORDS: Record<string, string> = { todo: 'Not started', in_progress: 'In progress', done: 'Done', blocked: 'Blocked', abandoned: 'Abandoned' }
export const taskCounts = (tasks: Task[]) => ({
  all: tasks.length,
  todo: tasks.filter((t) => t.status === 'todo').length,
  in_progress: tasks.filter((t) => t.status === 'in_progress').length,
  blocked: tasks.filter((t) => t.status === 'blocked').length,
  done: tasks.filter((t) => t.status === 'done').length,
})

/** Approve and Request changes exist only for a store story whose plan waits with an open decision. */
export const canReview = (s: Story): boolean => s.source === 'store' && s.waiting === 'plan' && s.decision !== '' && !s.end

export const WINDOW_CLOSED = 'Open the Touch ID window to answer: approving or asking for changes needs it.'
/** Why the buttons are disabled, or null when the window is open. */
export const windowMessage = (open: boolean | undefined): string | null => (open ? null : WINDOW_CLOSED)

/** The `agents.chantier.decide` option of each button. */
export const OPTION = { approve: 'validate', changes: 'resume' } as const

/** Longest note the server accepts (`wake::NOTE_MAX`). */
export const NOTE_MAX = 500

/** Input of `agents.chantier.decide`: a `note` (with the `project` it goes through) only with changes requested, and only when it is not blank. */
export const decideInput = (chantier: string, option: string, note = '', project = '', extend = false, rev?: number, digest?: string): Obj => {
  const n = option === OPTION.changes ? note.trim() : ''
  const base: Obj = !n ? { chantier, option, cites: [] } : project ? { chantier, option, cites: [], note: n, project } : { chantier, option, cites: [], note: n }
  const withExtend = extend && option === OPTION.changes ? { ...base, extend_cap: 'true' } : base
  const withRev = rev === undefined ? withExtend : { ...withExtend, rev }
  return option === OPTION.approve && digest ? { ...withRev, digest } : withRev
}

/** What the pilot reads after `rev_stale`: the revision the work item is at now and the phase it moved to. */
export const staleLine = (data: Obj): string => {
  const rev = num(data, 'rev')
  const state = (data.state && typeof data.state === 'object' ? data.state : {}) as Obj
  const phase = str(state, 'current')
  const at = [rev !== undefined && `revision ${rev}`, phase && `phase ${phase}`].filter(Boolean).join(', ')
  return `This story moved since you read it${at ? ` (now at ${at})` : ''}. Read it again before deciding.`
}

/** Where the note will go, said before the pilot sends it; `project` is empty for a repository in no project. */
export const noteTarget = (project: string, hasOrchestrator: boolean): string =>
  !project
    ? 'No project holds this repository: your note goes to the session that wrote the plan.'
    : hasOrchestrator
      ? `Your note goes to the orchestrator of ${project}.`
      : `${project} has no orchestrator: your note goes to the session that wrote the plan.`

/** The line after an answer that carried a note, from where the server sent it; `null` when none was given (the usual line stands). */
export const noteLine = (note: string, data: Obj): string | null => (note.trim() ? `Plan sent back. ${noteWent(data)}` : null)

/** Where the server says a note went. */
export const noteWent = (data: Obj, author = 'the session that wrote the plan'): string => {
  const to = str(data, 'sent_to')
  if (to === 'orchestrator') return "Your note went to the project's orchestrator."
  if (to === 'submitter') return `Your note went to ${author}, because the project has no orchestrator.`
  return 'The note is kept in the history; no session could receive it.'
}

export const CHANTIER_LIST = 'agents.chantier.list'
export const CHANTIER_SHOW = 'agents.chantier.show'

/** What the pilot reads for the alerts the machine raises (RG-76-7); other kinds say nothing here. */
export const ALERT_WORDS: Record<string, string> = {
  cap_reached: 'Launch cap reached: the machine started no session for this story. Allow one more round, or abandon the story.',
  cycle_lightened: 'You chose the light cycle against the proposal: Full-zone files only warn at submit.',
}
export const ALERT_SHORT: Record<string, string> = { cap_reached: 'Cap reached', cycle_lightened: 'Light cycle' }
export const alertWord = (a: string): string => ALERT_WORDS[a] ?? ''

/** Work item name to alert kind, from `agents.chantier.list`. */
export const alertsOf = (d: Obj): Record<string, string> =>
  Object.fromEntries(list(d, 'chantiers').flatMap((o) => (str(o, 'chantier') && str(o, 'alert') ? [[str(o, 'chantier')!, str(o, 'alert')!]] : [])))

/** A story's work item is named after it, lowercased. */
export const withAlerts = (all: Story[], d: Obj): Story[] => {
  const a = alertsOf(d)
  const rows = list(d, 'chantiers')
  return all.map((s) => {
    const o = rows.find((r) => str(r, 'chantier') === s.story.toLowerCase())
    return { ...s, alert: a[s.story.toLowerCase()] ?? '', rev: o && num(o, 'rev'), digest: o && str(o, 'digest') }
  })
}

const WARNING_WORDS: Record<string, string> = { full_zone_in_light: 'Critical-zone file in a light cycle' }

/** `rule file:line` of a submit warning, in words (`:0` means the whole file). */
export function warningWord(w: string): string {
  const i = w.indexOf(' ')
  const [rule, rest] = i < 0 ? [w, ''] : [w.slice(0, i), w.slice(i + 1)]
  return `${WARNING_WORDS[rule] ?? rule}: ${rest.replace(/:0$/, '')}`
}

/** The warnings of the last submit, from `agents.chantier.show`. */
export const warningsOf = (d: Obj): string[] => (Array.isArray(d.warnings) ? d.warnings.filter((w): w is string => typeof w === 'string') : [])

// ---- phase documents and verdicts of a repo story (ST-88) ----

export const DOCUMENTS = 'agents.story.documents'
export const VERDICT = 'agents.story.verdict'
export const VERDICTS = 'agents.story.verdicts'

export type PhaseDocs = {
  found: boolean
  source: string
  digest: string
  disagree: string[]
  progressSource: string
  docs: { name: string; text: string }[]
  phases: { name: string; state: string; moved: boolean }[]
}

export function toDocs(d: Obj): PhaseDocs {
  return {
    found: d.found === true,
    source: str(d, 'source') ?? '',
    digest: str(d, 'digest') ?? '',
    disagree: strings(d, 'disagree'),
    progressSource: str(d, 'progress_source') ?? '',
    docs: list(d, 'docs').map((o) => ({ name: str(o, 'name') ?? '', text: str(o, 'text') ?? '' })),
    phases: list(d, 'phases').map((o) => ({ name: str(o, 'name') ?? '', state: str(o, 'state') ?? '', moved: o.moved_without_verdict === true })),
  }
}

/** What to know before a verdict: the progress shown and the documents read come from two different copies. */
export const twoCopiesLine = (d: PhaseDocs): string =>
  d.progressSource && `The progress shown above comes from another copy of this story: ${d.progressSource}. The documents below, and any verdict you give here, are about ${d.source}.`

/** The phase waiting for the pilot, if any. */
export const waitingPhase = (d: PhaseDocs): string => d.phases.find((p) => p.state === 'to_validate')?.name ?? ''

/** Input of `agents.story.verdict`: bound to the digest and the source that were read. */
export const verdictInput = (story: string, repos: string[], d: PhaseDocs, verdict: 'approve' | 'changes', note = ''): Obj => ({
  story,
  repo: repos,
  phase: waitingPhase(d),
  verdict,
  note: note.trim(),
  digest: d.digest,
  source: d.source,
})

/** What the pilot reads once a verdict is recorded and until the orchestrator applies it. */
export const verdictLine = (phase: string, verdict: string, state: string): string =>
  state === 'stale'
    ? `Your ${verdict === 'approve' ? 'approval' : 'change request'} of ${phase} is out of date: the files changed since. Read them and decide again.`
    : `Sent: ${verdict === 'approve' ? 'approved' : 'changes requested'} on ${phase}. Waiting for the orchestrator to apply it.`

/** Verdicts still listed for a story: `[phase, verdict, state]`. */
export const toVerdicts = (d: Obj, story: string): [string, string, string][] =>
  list(d, 'verdicts').filter((o) => str(o, 'story') === story.toLowerCase()).map((o) => [str(o, 'phase') ?? '', str(o, 'verdict') ?? '', str(o, 'state') ?? ''])

// ---- abandon (agents.chantier.abandon) ----

/** What the cleanup of an ended work item does, and no more (`agents_end.rs`, `resource.rs`). */
export const CLEANUP_WARNING =
  'The cleanup releases only what is proven safe: a clean working copy whose work is merged (with its local branch, only if fully merged), the private files of stopped sessions, and its local Docker compose projects, even if a session still uses them (never volumes or images). A copy with unmerged work is kept now; what is kept opens a question for you, and answering release can later remove a clean copy not proven merged. It never deletes the remote branch and never closes or touches a pull request.'

/** What the pilot reads before confirming an abandon. */
export const ABANDON_WARNING = `It is marked abandoned, then one cleanup runs. ${CLEANUP_WARNING}`

/** The result of an abandon: the end, what was released, what was kept and why. */
export function abandonResult(d: Obj): { end: string; released: number; kept: string[]; unavailable: string[] } {
  return { end: str(d, 'end') ?? '', released: num(d, 'released') ?? 0, kept: strings(d, 'kept'), unavailable: strings(d, 'unavailable') }
}

/** Said only when no call left the page. */
export const NOTHING_SENT = 'Nothing was sent: the Touch ID window is closed or another action is running.'

/** A refusal in words; `bare` stands in for an empty message. */
export const refusalLine = (r: { id: string; message: string; data?: Obj }, bare = r.id): string =>
  r.id === 'rev_stale' || r.id === 'gesture_changed' ? staleLine(r.data ?? {}) : r.message || bare

/** The line shown after the call: the result, or the refusal with its existing wording. */
export function abandonLine(r: { ok: true; data: Obj } | { ok: false; id: string; message: string; data?: Obj } | null): string {
  if (r === null) return NOTHING_SENT
  if (!r.ok) return refusalLine(r)
  const a = abandonResult(r.data)
  const released = `${a.released} resource${a.released === 1 ? '' : 's'} released`
  return `Ended as ${a.end || 'abandoned'}: ${released}${a.kept.length ? `, kept: ${a.kept.join('; ')}` : ', nothing kept'}${a.unavailable.length ? `. Not readable: ${a.unavailable.join(', ')}` : ''}.`
}
