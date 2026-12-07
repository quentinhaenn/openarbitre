// Roadmap (ST-63): epics of `agents.epic.list`, their grouping by project and the overview ranking. Pure.
import { list, num, str, type Obj } from './api.ts'
import { NO_PROJECT } from './projects.ts'
import { toStories, type Story } from './progress.ts'

export const LIST = 'agents.epic.list'
export const DROP = 'agents.epic.drop'

export type EpicStory = { id: string; story: Story }
export type Epic = { name: string; title: string; milestone: string; repo: string; done: number; total: number; stories: EpicStory[] }
export type Epics = { epics: Epic[]; unreadable: { record: string; reason: string }[]; reason?: string }

/** A declared story as a progress row: its embedded `progress` row if any, else a bare "not started" one. */
const rowOf = (o: Obj, id: string, title: string): Story => toStories({ stories: [{ story: id, title, ...(o.progress && typeof o.progress === 'object' ? (o.progress as Obj) : {}) }] })[0]

export function toEpics(d: Obj): Epics {
  const epics = list(d, 'epics').flatMap((e) => {
    const name = str(e, 'name')
    if (!name) return []
    const stories = list(e, 'stories').flatMap((s) => {
      const id = str(s, 'id')
      return id ? [{ id, story: rowOf(s, id, str(s, 'title') ?? '') }] : []
    })
    return [{ name, title: str(e, 'title') ?? name, milestone: str(e, 'milestone') ?? '', repo: str(e, 'repo') ?? '', done: num(e, 'stories_finished') ?? 0, total: num(e, 'stories_total') ?? stories.length, stories }]
  })
  const unreadable = list(d, 'unreadable').map((u) => ({ record: str(u, 'record') ?? '', reason: str(u, 'reason') ?? '' }))
  return { epics, unreadable, reason: str(d, 'reason') }
}

const trim = (p: string) => (p.length > 1 ? p.replace(/\/+$/, '') : p)

/** The project whose repos hold `repo`: exactly one match, else "No project". */
export function projectOf(repo: string, projects: { name: string; repos: string[] }[]): string {
  const hit = projects.filter((p) => p.repos.some((r) => trim(r) === trim(repo)))
  return hit.length === 1 ? hit[0].name : NO_PROJECT
}

/** Epics by project in the server's order: projects by first epic, "No project" last. */
export function byProject(epics: Epic[], projects: { name: string; repos: string[] }[]): { project: string; epics: Epic[] }[] {
  const out: { project: string; epics: Epic[] }[] = []
  for (const e of epics) {
    const p = projectOf(e.repo, projects)
    const g = out.find((x) => x.project === p)
    if (g) g.epics.push(e)
    else out.push({ project: p, epics: [e] })
  }
  return out.sort((a, b) => Number(a.project === NO_PROJECT) - Number(b.project === NO_PROJECT))
}

/** The stories no epic declares (matched by id, case-insensitive): the flat list. */
export function outsideEpics(stories: Story[], epics: Epic[]): Story[] {
  const ids = new Set(epics.flatMap((e) => e.stories.map((s) => s.id.toLowerCase())))
  return stories.filter((s) => !ids.has(s.story.toLowerCase()))
}

/** Critical (as the server counts) plus high: a non-critical request on the live product (the server states no "high"). */
export function urgency(p: { critical: number; requests: { id: string }[] }, cards: { id: string; critical: boolean; scope?: string }[]): { critical: number; high: number } {
  const ids = new Set(p.requests.map((r) => r.id))
  return { critical: p.critical, high: cards.filter((c) => ids.has(c.id) && !c.critical && c.scope === 'production').length }
}

/** Projects that need the pilot first (critical + high, most first, stable), the others after; the fold counts all of them. */
export function fold<T>(rows: T[], n: (r: T) => number): { first: T[]; rest: T[]; label: string } {
  const first = rows.filter((r) => n(r) > 0).sort((a, b) => n(b) - n(a))
  return { first, rest: rows.filter((r) => n(r) === 0), label: `Show all ${rows.length} projects` }
}
