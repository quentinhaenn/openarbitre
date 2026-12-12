// Every count the page shows (ST-185; `.ctdd/stories/ST-185/`, R-CNT-1).
import type { Result } from './api.ts'
import { inScopeRows, type Friction } from './inbox.ts'
import { shownOf, type Session } from './model.ts'
import { sessionsInScope, type Projects } from './projects.ts'
import type { PrList } from './prs.ts'
import { reviewRows } from './review.ts'
import type { Scope } from './scope.ts'

export type ReviewCounts = { reviewWaiting: number; reviewOpen: number; reviewDrafts: number }

/** Open PRs of the Review list under `scope` (AC-1). */
export function reviewCounts(lists: PrList[], scope: Scope, repos: (project: string) => string[]): ReviewCounts {
  const open = reviewRows(lists, scope, repos).filter((p) => p.state === 'open')
  const ready = open.filter((p) => !p.draft)
  return { reviewWaiting: ready.filter((p) => p.reviewRequested).length, reviewOpen: ready.length, reviewDrafts: open.length - ready.length }
}

/** The two numbers of the Review badge; `null` hides one (AC-2). */
export function reviewBadge(c: ReviewCounts): { waiting: number | null; open: number | null; label: string } {
  const waiting = c.reviewWaiting || null
  const open = c.reviewOpen || null
  const label = [waiting && `${waiting} waiting for your review`, open && `${open} open non-draft, mine included`].filter(Boolean).join(' · ')
  return { waiting, open, label }
}

/** Requests of a project waiting for the pilot, as the engine counts them (AC-3). */
export const projectWaiting = (p: { waiting: number } | undefined): number => p?.waiting ?? 0

/** The project page's title; `plans` is empty when no plan waits (AC-3). */
export function projectHead(p: { waiting: number } | undefined, plans: number): { title: string; plans: string } {
  return { title: `${projectWaiting(p)} waiting for you`, plans: plans ? `${plans} ${plans === 1 ? 'plan' : 'plans'} to review` : '' }
}

/** Inbox rows to triage in the scope (AC-4). */
export const inboxNew = (rows: Friction[], scope: Scope, envOf: (project: string) => string | undefined): number =>
  inScopeRows(rows, scope, envOf).filter((f) => f.status === 'new').length

const working = (sessions: Session[]): number => sessions.filter((s) => shownOf(s) === 'working').length

/** Sessions shown working in the scope (AC-5). */
export const sessionsRunning = (sessions: Session[], scope: Scope, projects: Projects | null): number => working(sessionsInScope(sessions, scope, projects))

/** The Agents header (AC-5). */
export const runningLine = (sessions: Session[]): string => `${working(sessions)} working of ${sessions.length}.`

/** The answer to count from: a failed one does not replace a good one (AC-6). */
export const lastOk = (last: Result | null, next: Result | null): Result | null => (next?.ok ? next : last?.ok ? last : (next ?? last))
