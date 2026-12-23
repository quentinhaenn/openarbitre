// The Cockpit's pure rules: the Needs you queue, today's capacity, next slots.
import { num, type Obj } from './api.ts'
import type { Card } from './card.ts'
import { selOf } from './live.ts'
import type { Need } from './needs.ts'
import type { PlanEntry } from './progress.ts'
import type { Question } from './questions.ts'
import { href } from './route.ts'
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

export type UnroutedEntry = { key: string; need: Need; link: { label: string; href: string } }

/** Questions of the pilot no work item takes, from `agents.chantier.list`; `null` when unread (ST-245 rule 6). */
export function unroutedEntries(d: Obj): UnroutedEntry[] | null {
  if (!Array.isArray(d.unrouted)) return null
  return (d.unrouted as Obj[]).map((u) => {
    const pr = String(u.pr)
    return {
      key: `u:${pr}/${u.request}`,
      need: { nature: 'pr_review', question: `No single work item holds ${pr}: no agent will answer.`, fact: '', act: '', wait: '' },
      link: { label: 'Open the question in Review', href: href({ page: 'review', sel: selOf(pr) }) },
    }
  })
}

/** The queue without the plan reviews that a work row (by its key) already asks for. */
export const oneAsk = (queue: NeedItem[], rowKeys: string[]): NeedItem[] => queue.filter((n) => n.kind !== 'plan_review' || ![n.ref.toLowerCase(), `${n.ref.toLowerCase()}@${n.project}`].some((k) => rowKeys.includes(k)))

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
