// Every count the page shows (ST-185; `.ctdd/stories/ST-185/`, R-CNT-1).
import type { Result } from './api.ts'
import type { Friction } from './inbox.ts'
import type { Session } from './model.ts'
import type { Projects } from './projects.ts'
import type { PrList } from './prs.ts'
import type { Scope } from './scope.ts'

const todo = (): never => {
  throw new Error('ST-185: not implemented')
}

export type ReviewCounts = { reviewWaiting: number; reviewOpen: number; reviewDrafts: number }

/** Open PRs of the Review list under `scope` (AC-1). */
export function reviewCounts(lists: PrList[], scope: Scope, repos: (project: string) => string[]): ReviewCounts {
  return todo()
}

/** The two numbers of the Review badge; `null` hides one (AC-2). */
export function reviewBadge(c: ReviewCounts): { waiting: number | null; open: number | null; label: string } {
  return todo()
}

/** Requests of a project waiting for the pilot, as the engine counts them (AC-3). */
export const projectWaiting = (p: { waiting: number } | undefined): number => todo()

/** The project page's title; `plans` is empty when no plan waits (AC-3). */
export function projectHead(p: { waiting: number } | undefined, plans: number): { title: string; plans: string } {
  return todo()
}

/** Inbox rows to triage in the scope (AC-4). */
export const inboxNew = (rows: Friction[], scope: Scope, envOf: (project: string) => string | undefined): number => todo()

/** Sessions shown working in the scope (AC-5). */
export const sessionsRunning = (sessions: Session[], scope: Scope, projects: Projects | null): number => todo()

/** The Agents header (AC-5). */
export const runningLine = (sessions: Session[]): string => todo()

/** The answer to count from: a failed one does not replace a good one (AC-6). */
export const lastOk = (last: Result | null, next: Result | null): Result | null => todo()
