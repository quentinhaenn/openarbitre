// Roadmap view logic (ST-173): phase bar, tier, scope filter, axis ticks, label lanes. Pure.
import { str, type Obj } from './api.ts'
import { addDays } from './gantt.ts'
import type { GEpic } from './gantt.ts'
import type { Forecast } from './left.ts'
import { dayWords } from './left.ts'
import { shownOf } from './model.ts'
import { cells, type Story } from './progress.ts'
import { projectOf } from './roadmap.ts'
import { inScope, type Scope } from './scope.ts'

type Proj = { name: string; environment: string; repos: string[] }

export type Bar = { segments: ('done' | 'current' | 'todo')[]; name: string }
/** 8 segments from the story's cells; `name` is the current phase, `Done` or `Not started`. */
export const phaseBar = (s: Story): Bar => {
  const cs = cells(s)
  const cur = cs.findIndex((c) => c.state === 'progress' || c.state === 'waiting')
  const segments = cs.map((c, i): 'done' | 'current' | 'todo' => (c.state === 'done' || c.state === 'skipped' ? 'done' : i === cur ? 'current' : 'todo'))
  const name = cur >= 0 ? cs[cur].label : !cs.some((c) => c.state === 'todo') && cs.some((c) => c.state === 'done') ? 'Done' : 'Not started'
  return { segments, name }
}

const DEAD = ['finished', 'not_found', 'unknown']
/** `Tier 2` from the live session of `story` in `agents.session.list` rows; `no live session` otherwise. */
export const tierLabel = (story: string, rows: Obj[]): string => {
  const live = rows.find((r) => str(r, 'chantier') === story.toLowerCase() && !DEAD.includes(shownOf({ shown: str(r, 'shown'), state: str(r, 'state') ?? 'unknown' })))
  const n = live ? (str(live, 'tier') ?? '').replace(/\D/g, '') : ''
  return n ? `Tier ${n}` : 'no live session'
}

/** The forecast and declared epics restricted to the global scope. */
export const scopeForecast = (f: Forecast, declared: GEpic[], projects: Proj[], scope: Scope): { forecast: Forecast; declared: GEpic[] } => {
  const keep = (repo: string) => {
    const name = projectOf(repo, projects)
    const p = projects.find((x) => x.name === name)
    return inScope(scope, p ? { env: p.environment, project: p.name } : {})
  }
  const decl = declared.filter((e) => keep(e.repo))
  const names = new Set(decl.map((e) => e.name))
  return {
    declared: decl,
    forecast: {
      ...f,
      milestones: f.milestones.filter((m) => keep(m.repo ?? '')),
      epics: f.epics.filter((e) => names.has(e.name)),
      stories: f.stories.filter((s) => names.has(s.epic)),
      finished: f.finished.filter((s) => names.has(s.epic)),
    },
  }
}

const STEPS = [1, 2, 7, 14, 30]
/** Axis ticks `{col,label}` from day `from`, step wide enough for `minPx`. */
export const ticks = (from: string, days: number, colPx: number, minPx: number): { col: number; label: string }[] => {
  const step = STEPS.find((s) => s * colPx >= minPx) ?? 30
  const out: { col: number; label: string }[] = []
  for (let col = 0; col < days; col += step) out.push({ col, label: dayWords(addDays(from, col)).split(' ').slice(0, 2).join(' ') })
  return out
}

/** Lane of each label so that no two labels of a lane overlap. */
export const labelLanes = (items: { col: number; text: string }[], colPx: number, charPx: number): number[] => {
  const lanes: [number, number][][] = []
  return items.map((it) => {
    const a = it.col * colPx
    const b = a + it.text.length * charPx
    let i = lanes.findIndex((l) => l.every(([x, y]) => b <= x || y <= a))
    if (i < 0) i = lanes.push([]) - 1
    lanes[i].push([a, b])
    return i
  })
}
