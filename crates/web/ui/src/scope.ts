// The global environment and project filter: one state every view reads.
import { useSyncExternalStore } from 'react'

export type EnvFilter = 'all' | 'employer' | 'personal'
export type Scope = { env: EnvFilter; project: string | null }
export type ScopeAction = { type: 'env'; env: EnvFilter } | { type: 'project'; project: string | null; env?: EnvFilter }
export const INITIAL: Scope = { env: 'all', project: null }

/** A project action may carry the project's environment, which becomes the filter; without it the environment is kept. */
export const reduceScope = (s: Scope, a: ScopeAction): Scope => (a.type === 'env' ? { env: a.env, project: null } : { env: a.env ?? s.env, project: a.project })

export const inScope = (s: Scope, item: { env?: string; project?: string }): boolean =>
  (s.env === 'all' || !item.env || item.env === s.env) && (s.project === null || item.project === s.project)

/** What opening or leaving a project page does to the filter: sets project and its environment, or clears the project; null when nothing changes. */
export const followRoute = (s: Scope, routeProject: string | undefined, env: string | undefined): ScopeAction | null => {
  if (!routeProject) return s.project === null ? null : { type: 'project', project: null }
  if (!env || s.project === routeProject) return null
  return { type: 'project', project: routeProject, ...(env === 'employer' || env === 'personal' ? { env } : {}) }
}

let state = INITIAL
const subs = new Set<() => void>()
const dispatch = (a: ScopeAction) => {
  state = reduceScope(state, a)
  subs.forEach((f) => f())
}
const subscribe = (f: () => void) => {
  subs.add(f)
  return () => void subs.delete(f)
}
/** The shared filter and its dispatcher. */
export const useScope = (): [Scope, (a: ScopeAction) => void] => [useSyncExternalStore(subscribe, () => state), dispatch]
