// The Cockpit's pure rules: the Needs you queue, PR counts, today's capacity, next slots.
import { num, type Obj } from './api.ts'
import type { Card } from './card.ts'
import type { PlanEntry } from './progress.ts'
import { prsOfProject, type PrList } from './prs.ts'
import type { Question } from './questions.ts'
import { inScope, type Scope } from './scope.ts'
import type { Timeline } from './timeline.ts'

export type NeedKind = 'gesture' | 'kg_question' | 'plan_review'
export type NeedItem = { key: string; kind: NeedKind; ref: string; title: string; critical: boolean; project?: string; env?: string }
export type QueueInput = { cards: Card[]; questions: Question[]; plans: (PlanEntry & { project?: string })[]; projectOf: (id: string) => string | undefined; envOf: (project: string) => string | undefined }

export function needsQueue(i: QueueInput, s: Scope): NeedItem[] {
  const gestures = i.cards.map((c): NeedItem => {
    const project = i.projectOf(c.id)
    return { key: `g:${c.id}`, kind: 'gesture', ref: c.id, title: c.title, critical: c.critical, project, env: project ? i.envOf(project) : undefined }
  })
  const plans = i.plans.map((p): NeedItem => ({ key: `p:${p.id}`, kind: 'plan_review', ref: p.story, title: p.title, critical: false, project: p.project, env: p.project ? i.envOf(p.project) : undefined }))
  const questions = i.questions.map((q): NeedItem => ({ key: `q:${q.id}`, kind: 'kg_question', ref: q.id, title: q.key, critical: false }))
  return [...gestures.filter((g) => g.critical), ...gestures.filter((g) => !g.critical), ...plans, ...questions].filter((n) => inScope(s, n))
}

export function prKpis(lists: PrList[], s: Scope, projects: { name: string; repos: string[] }[]): { open: number; drafts: number; review: number } {
  const repos = s.project === null ? null : (projects.find((p) => p.name === s.project)?.repos ?? [])
  const prs = lists.filter((l) => s.env === 'all' || l.environment === s.env).flatMap((l) => (repos ? prsOfProject(l.prs, repos) : l.prs))
  const open = prs.filter((p) => !p.draft)
  return { open: open.length, drafts: prs.length - open.length, review: open.filter((p) => p.reviewRequested).length }
}

export function toCapacity(d: Obj): { minutes: number; base: number; overridden: boolean } | null {
  const minutes = num(d, 'minutes')
  const base = num(d, 'base')
  return minutes === undefined || base === undefined ? null : { minutes, base, overridden: d.overridden === true }
}

export const capacitySetInput = (date: string, minutes: number, dir: -1 | 1): { date: string; minutes: number } => ({ date, minutes: Math.min(1440, Math.max(0, minutes + dir * 30)) })

export const todayIso = (d: Date): string => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`

export const nextSlots = (t: Timeline, n: number): { title: string; from: number; to: number }[] =>
  t.events
    .filter((e) => !e.allDay && e.to > t.now)
    .sort((a, b) => a.from - b.from)
    .slice(0, n)
    .map((e) => ({ title: e.title, from: e.from, to: e.to }))

/** What "Next 3 slots" says when it has none; `agenda` is `null` while there is no timeline. */
export function slotsEmpty(agenda: string | null): string {
  if (agenda === null) return 'No calendar read.'
  if (agenda === 'read') return 'Nothing more today.'
  if (agenda === 'empty') return 'Calendar not fetched yet.'
  return agenda === 'none' ? 'No calendar is connected.' : 'The calendar could not be read.'
}
