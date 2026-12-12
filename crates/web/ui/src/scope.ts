// The global environment and project filter: one state every view reads.
export type EnvFilter = 'all' | 'employer' | 'personal'
export type Scope = { env: EnvFilter; project: string | null }
export type ScopeAction = { type: 'env'; env: EnvFilter } | { type: 'project'; project: string | null }
export const INITIAL: Scope = { env: 'all', project: null }
export const reduceScope = (_s: Scope, _a: ScopeAction): Scope => {
  throw new Error('todo')
}
export const inScope = (_s: Scope, _item: { env?: string; project?: string }): boolean => {
  throw new Error('todo')
}
