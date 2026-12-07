// What's left (ST-86 PR 1): the answer of `agents.roadmap.left`, regrouped by project. Pure.
import { list, num, str, type Obj } from './api.ts'
import { NO_PROJECT } from './projects.ts'
import { projectOf } from './roadmap.ts'

export const LEFT = 'agents.roadmap.left'

export type Counts = { stories: number; tasks: number; gestures: number }
export type LeftStory = { id: string; title: string; state: string; steps: { name: string; state: string }[]; tasks: { id: string; note: string }[]; gestures: string[] }
export type LeftEpic = { name: string; title: string; stories: LeftStory[] }
export type LeftMilestone = Counts & { milestone: string; done: boolean; epics: LeftEpic[] }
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
      ...counts(m),
      epics: list(m, 'epics').map((e) => ({ name: str(e, 'name') ?? '', title: str(e, 'title') ?? '', stories: list(e, 'stories').map(story) })),
    })),
  }))
  const totals = d.totals && typeof d.totals === 'object' ? counts(d.totals as Obj) : { stories: 0, tasks: 0, gestures: 0 }
  return { blocks, totals, reason: str(d, 'reason') }
}

export const STEP_WORDS: Record<string, string> = { in_progress: 'in progress', not_started: 'not started', to_validate: 'to validate' }

/** Plain words of a story's steps: `code (in progress), review (not started)`. */
export const stepsText = (s: LeftStory) => (s.state === 'no_progress' ? 'not started, no progress yet' : s.state === 'unreadable' ? 'progress cannot be read' : s.steps.map((x) => `${x.name} (${STEP_WORDS[x.state] ?? x.state})`).join(', '))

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
