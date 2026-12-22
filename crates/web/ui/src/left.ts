// What's left (ST-86 PR 1): the answer of `agents.roadmap.left`, regrouped by project. Pure.
import { list, num, str, strings, type Obj } from './api.ts'
import { NO_PROJECT } from './projects.ts'
import { projectOf } from './roadmap.ts'

export const LEFT = 'agents.roadmap.left'
export const SET = 'agents.roadmap.dates.set'
export const FORECAST = 'anvil.roadmap.forecast'

export type Counts = { stories: number; tasks: number; gestures: number }
export type LeftStory = { id: string; title: string; state: string; steps: { name: string; state: string }[]; tasks: { id: string; note: string }[]; gestures: string[] }
export type LeftEpic = { name: string; title: string; end?: string; afterTarget: boolean; overdue: boolean; stories: LeftStory[] }
export type LeftMilestone = Counts & { milestone: string; done: boolean; target?: string; epics: LeftEpic[] }
export type LeftBlock = Counts & { repo: string; milestones: LeftMilestone[] }
export type Left = { blocks: LeftBlock[]; totals: Counts; reason?: string }

const counts = (o: Obj): Counts => ({ stories: num(o, 'stories_left') ?? 0, tasks: num(o, 'tasks_left') ?? 0, gestures: num(o, 'gestures_waiting') ?? 0 })

export function toLeft(d: Obj): Left {
  const story = (s: Obj): LeftStory => ({
    id: str(s, 'id') ?? '',
    title: str(s, 'title') ?? '',
    state: str(s, 'state') ?? 'left',
    steps: list(s, 'steps').map((x) => ({ name: str(x, 'name') ?? '', state: str(x, 'state') ?? '' })),
    tasks: list(s, 'tasks').map((x) => ({ id: str(x, 'id') ?? '', note: str(x, 'note') ?? '' })),
    gestures: list(s, 'gestures').map((g) => str(g, 'label') ?? ''),
  })
  const blocks = list(d, 'blocks').map((b) => ({
    repo: str(b, 'repo') ?? '',
    ...counts(b),
    milestones: list(b, 'milestones').map((m) => ({
      milestone: str(m, 'milestone') ?? '',
      done: m.done === true,
      target: str(m, 'target'),
      ...counts(m),
      epics: list(m, 'epics').map((e) => ({ name: str(e, 'name') ?? '', title: str(e, 'title') ?? '', end: str(e, 'end'), afterTarget: e.after_target === true, overdue: e.overdue === true, stories: list(e, 'stories').map(story) })),
    })),
  }))
  const totals = d.totals && typeof d.totals === 'object' ? counts(d.totals as Obj) : { stories: 0, tasks: 0, gestures: 0 }
  return { blocks, totals, reason: str(d, 'reason') }
}

export const STEP_WORDS: Record<string, string> = { in_progress: 'in progress', not_started: 'not started', to_validate: 'to validate', deferred: 'deferred', unknown: 'unknown status' }

/** Plain words of a story's steps: `code (in progress), review (not started)`. */
export const stepsText = (s: LeftStory) => (s.state === 'no_progress' ? 'not started, no progress yet' : s.state === 'unreadable' ? 'progress cannot be read' : s.steps.map((x) => `${x.name} (${STEP_WORDS[x.state] ?? x.state})`).join(', ') || 'none')

/** Counts line, always shown: `1 story left · 2 tasks left · 1 waiting for you`. */
export const countsLine = (c: Counts) => `${c.stories} ${c.stories === 1 ? 'story' : 'stories'} left · ${c.tasks} ${c.tasks === 1 ? 'task' : 'tasks'} left · ${c.gestures} waiting for you`

/** Blocks by project (repositories of one project merged), in the order the server gave, "No project" last. */
export function leftByProject(blocks: LeftBlock[], projects: { name: string; repos: string[] }[]): { project: string; blocks: LeftBlock[]; counts: Counts }[] {
  const out: { project: string; blocks: LeftBlock[]; counts: Counts }[] = []
  for (const b of blocks) {
    const p = projectOf(b.repo, projects)
    let g = out.find((x) => x.project === p)
    if (!g) out.push((g = { project: p, blocks: [], counts: { stories: 0, tasks: 0, gestures: 0 } }))
    g.blocks.push(b)
    g.counts = { stories: g.counts.stories + b.stories, tasks: g.counts.tasks + b.tasks, gestures: g.counts.gestures + b.gestures }
  }
  return out.sort((a, b) => Number(a.project === NO_PROJECT) - Number(b.project === NO_PROJECT))
}

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']

/** `2026-12-20` as `20 Dec 2026`, from its parts (no Date: no local-offset shift), English months. */
export function dayWords(iso: string): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso)
  return m && +m[2] >= 1 && +m[2] <= 12 ? `${+m[3]} ${MONTHS[+m[2] - 1]} ${m[1]}` : iso
}

/** A value worth posting: a full ISO day, or empty (clears). Anything else is still being typed. */
export const postable = (v: string) => v === '' || /^\d{4}-\d{2}-\d{2}$/.test(v)

export type FMilestone = { milestone: string; repo?: string; target?: string; finish?: string; verdict: string; slackDays?: number; blockingStory?: string; estimate: string; flags: string[] }
export type FEpic = { name: string; alert?: string; end?: string }
export type FStory = { id: string; epic: string; start?: string; finish?: string; critical: boolean; after: string[] }
export type FFinished = { id: string; epic: string; start?: string; finish?: string }
export type Forecast = { milestones: FMilestone[]; epics: FEpic[]; stories: FStory[]; finished: FFinished[]; assumptions: string[] }

/** The answer of `anvil.roadmap.forecast` as the screen needs it (ST-86 PR 3). */
export const toForecast = (d: Obj): Forecast => ({
  milestones: list(d, 'milestones').map((m) => ({ milestone: str(m, 'milestone') ?? '', repo: str(m, 'repo') ?? '', target: str(m, 'target'), finish: str(m, 'finish'), verdict: str(m, 'verdict') ?? 'none', slackDays: num(m, 'slack_days'), blockingStory: str(m, 'blocking_story'), estimate: str(m, 'estimate') ?? 'plan', flags: strings(m, 'flags') })),
  epics: list(d, 'epics').map((e) => ({ name: str(e, 'name') ?? '', alert: str(e, 'alert'), end: str(e, 'end') })),
  stories: list(d, 'stories').map((x) => ({ id: str(x, 'id') ?? '', epic: str(x, 'epic') ?? '', start: str(x, 'start'), finish: str(x, 'finish'), critical: x.critical === true, after: strings(x, 'after') })),
  finished: list(d, 'finished').map((x) => ({ id: str(x, 'id') ?? '', epic: str(x, 'epic') ?? '', start: str(x, 'start'), finish: str(x, 'finish') })),
  assumptions: strings(d, 'assumptions'),
})

const days = (n: number) => `${n} day${n === 1 ? '' : 's'}`

/** `At this pace: around 22 Dec 2026 · likely late by 2 days · ST-52 blocks it · estimate: plan`; plain words, no colour, empty when nothing is known. */
export function forecastLine(m: FMilestone): string {
  const slack = m.slackDays
  const verdict = m.verdict === 'late' ? (slack === undefined ? 'likely late' : `likely late by ${days(-slack)}`) : m.verdict === 'ahead' ? (slack === undefined ? '' : `ahead by ${days(slack)}`) : m.verdict === 'on_time' ? 'on time' : ''
  const parts = [m.finish && `At this pace: around ${dayWords(m.finish)}`, verdict, m.blockingStory && `${m.blockingStory} blocks it`, m.finish && `estimate: ${m.estimate}`, ...m.flags]
  return parts.filter(Boolean).join(' · ')
}
