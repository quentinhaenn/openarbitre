// The Cockpit's pure rules: the Needs you queue, PR counts, today's capacity, next slots.
import type { Obj } from './api.ts'
import type { Card } from './card.ts'
import type { PlanEntry } from './progress.ts'
import type { PrList } from './prs.ts'
import type { Question } from './questions.ts'
import type { Scope } from './scope.ts'
import type { Timeline } from './timeline.ts'

export type NeedKind = 'gesture' | 'kg_question' | 'plan_review'
export type NeedItem = { key: string; kind: NeedKind; ref: string; title: string; critical: boolean; project?: string; env?: string }
export type QueueInput = { cards: Card[]; questions: Question[]; plans: (PlanEntry & { project?: string })[]; projectOf: (id: string) => string | undefined; envOf: (project: string) => string | undefined }
const todo = (): never => {
  throw new Error('todo')
}
export const needsQueue = (_i: QueueInput, _s: Scope): NeedItem[] => todo()
export const prKpis = (_l: PrList[], _s: Scope, _p: { name: string; repos: string[] }[]): { open: number; drafts: number; review: number } => todo()
export const toCapacity = (_d: Obj): { minutes: number; base: number; overridden: boolean } | null => todo()
export const capacitySetInput = (_date: string, _minutes: number, _dir: -1 | 1): { date: string; minutes: number } => todo()
export const todayIso = (_d: Date): string => todo()
export const nextSlots = (_t: Timeline, _n: number): { title: string; from: number; to: number }[] => todo()
