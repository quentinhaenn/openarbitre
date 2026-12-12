// Gantt (ST-86 PR 4): layout of the forecast read as columns and rows. Pure, no DOM. Rules: .ctdd/stories/ST-86/02_specs_pr4.md.
import { NO_PROJECT } from './projects.ts'
import { projectOf } from './roadmap.ts'
import { dayWords } from './left.ts'
import type { FEpic, FStory, FFinished, FMilestone } from './left.ts'

export type GEpic = { name: string; title: string; milestone: string; repo: string }
export type Bar = { id: string; kind: 'solid' | 'hatched'; col: number; span: number; critical: boolean; after: string[]; label: string }
export type Row = { epic: string; title: string; shade: number; bars: Bar[]; endCol?: number }
export type Band = { project: string; hue: number; rows: Row[] }
export type Diamond = { milestone: string; repo: string; kind: 'target' | 'forecast'; col: number; label: string }
export type Gantt = { from: string; days: number; todayCol: number; bands: Band[]; diamonds: Diamond[]; noTarget: string[]; table: string[][] }

const HUES = 8
const SHADES = [100, 70, 50, 35, 25] as const

/** `--hue-N` of a project: its position in the project list (not the view), grey beyond the list. */
export const hueOf = (project: string, projects: { name: string }[]): number => projects.findIndex((p) => p.name === project) % HUES

/** Percent of the hue in the bar fill: lightness step of an epic by its declaration order in the project. */
export const shadeOf = (i: number): number => SHADES[i % SHADES.length]

const ms = (iso: string) => Date.UTC(+iso.slice(0, 4), +iso.slice(5, 7) - 1, +iso.slice(8, 10))
/** Whole days from `a` to `b` (ISO days). */
export const daysBetween = (a: string, b: string): number => Math.round((ms(b) - ms(a)) / 86_400_000)

/** `2026-12-09` to `2026-12-10`: the ISO day `n` days after `iso`. */
export const addDays = (iso: string, n: number): string => new Date(ms(iso) + n * 86_400_000).toISOString().slice(0, 10)

const yes = (b: boolean) => (b ? 'yes' : 'no')
const word = (d?: string) => (d ? dayWords(d) : 'no dates')

/** The chart of one scope (`scope`: a project name, else every project) from the forecast read and the declared epics. */
export function buildGantt(f: { epics: FEpic[]; stories: FStory[]; finished: FFinished[]; milestones: FMilestone[] }, declared: GEpic[], projects: { name: string; repos: string[] }[], today: string, scope?: string): Gantt {
  const dated = (s: { start?: string; finish?: string }) => (s.start && s.finish ? { start: s.start, finish: s.finish } : null)
  const left = f.stories.flatMap((s) => (dated(s) ? [{ ...s, ...dated(s)!, kind: 'hatched' as const }] : []))
  const done = f.finished.flatMap((s) => (dated(s) ? [{ ...s, ...dated(s)!, critical: false, after: [] as string[], kind: 'solid' as const }] : []))
  const bars = [...done, ...left]
  const byEpic = (e: string) => bars.filter((b) => b.epic === e)
  const ends = f.epics.flatMap((e) => (e.end ? [e.end] : []))
  const days = [today, ...bars.flatMap((b) => [b.start, b.finish]), ...ends, ...f.milestones.flatMap((m) => [m.target, m.finish].filter((d): d is string => !!d))]
  const from = days.reduce((a, b) => (b < a ? b : a))
  const to = days.reduce((a, b) => (b > a ? b : a))
  const col = (d: string) => daysBetween(from, d)
  const bandNames: string[] = []
  const rowsOf = new Map<string, GEpic[]>()
  for (const e of declared) {
    const p = projectOf(e.repo, projects)
    if (scope && p !== scope) continue
    if (!rowsOf.has(p)) {
      rowsOf.set(p, [])
      bandNames.push(p)
    }
    rowsOf.get(p)!.push(e)
  }
  bandNames.sort((a, b) => Number(a === NO_PROJECT) - Number(b === NO_PROJECT))
  const bands: Band[] = bandNames.map((project) => ({
    project,
    hue: hueOf(project, projects),
    rows: rowsOf.get(project)!.map((e, i) => {
      const end = f.epics.find((x) => x.name === e.name)?.end
      const b = byEpic(e.name).map((s): Bar => ({ id: s.id, kind: s.kind, col: col(s.start), span: col(s.finish) - col(s.start) + 1, critical: s.critical, after: s.after, label: `${s.id}, ${e.title} epic, ${s.kind === 'solid' ? 'done' : 'forecast'} ${dayWords(s.start)} to ${dayWords(s.finish)}${s.critical ? ', on the critical path' : ''}` }))
      return { epic: e.name, title: e.title, shade: shadeOf(i), bars: b, endCol: end ? col(end) : undefined }
    }),
  }))
  const base = (r: string) => r.replace(/\/+$/, '').split('/').pop() ?? r
  const name = (m: FMilestone) => (f.milestones.filter((x) => x.milestone === m.milestone).length > 1 ? `${m.milestone} (${base(m.repo ?? "")})` : m.milestone)
  const diamonds = f.milestones.flatMap((m): Diamond[] => [
    ...(m.target ? [{ milestone: m.milestone, repo: m.repo ?? '', kind: 'target' as const, col: col(m.target), label: `${name(m)} target ${dayWords(m.target)}` }] : []),
    ...(m.finish ? [{ milestone: m.milestone, repo: m.repo ?? '', kind: 'forecast' as const, col: col(m.finish), label: `${name(m)} forecast ${dayWords(m.finish)}` }] : []),
  ])
  const table: string[][] = []
  for (const band of bands) {
    for (const row of band.rows) {
      const mine = [...f.finished.filter((s) => s.epic === row.epic).map((s) => ({ ...s, critical: false, after: [] as string[], state: 'done' })), ...f.stories.filter((s) => s.epic === row.epic).map((s) => ({ ...s, state: 'forecast' }))]
      for (const s of mine) table.push([band.project, row.title, s.id, s.state, word(s.start), word(s.finish), yes(s.critical), s.after.join(', ')])
    }
  }
  for (const m of f.milestones) table.push(['(milestone)', m.milestone, '', 'milestone', m.target ? dayWords(m.target) : 'no target', m.finish ? dayWords(m.finish) : 'not forecast', '', ''])
  return { from, days: col(to) + 1, todayCol: col(today), bands, diamonds, noTarget: f.milestones.filter((m) => !m.target).map((m) => m.milestone), table }
}
