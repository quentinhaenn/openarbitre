// The global environment and project filter: one state every view reads.
import { useSyncExternalStore } from 'react'

export type EnvFilter = 'all' | 'employer' | 'personal'
export type Scope = { env: EnvFilter; project: string | null }
export type ScopeAction = { type: 'env'; env: EnvFilter } | { type: 'project'; project: string | null }
export const INITIAL: Scope = { env: 'all', project: null }

export const reduceScope = (s: Scope, a: ScopeAction): Scope => (a.type === 'env' ? { env: a.env, project: null } : { ...s, project: a.project })

export const inScope = (s: Scope, item: { env?: string; project?: string }): boolean =>
  (s.env === 'all' || !item.env || item.env === s.env) && (s.project === null || item.project === s.project)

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
