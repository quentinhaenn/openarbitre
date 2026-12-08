// Settings > Agents: per-role model and effort (ST-81). No I/O here.
import { list, str, type Obj, type Result } from './api.ts'

/** The roles the cycle launches; a role declared on the server but not listed here is added after them. */
export const ROLES = ['orchestrator', 'story-writer', 'planner', 'specificateur', 'architecte', 'devil-advocate', 'skeleton', 'codeur', 'reviewer', 'setup', 'inbox-triager'] as const
export const MODELS = ['haiku', 'sonnet', 'opus'] as const
/** The tool's effort words (`claude --effort`), as `agents.role.set` accepts them; '' leaves the tool's own. */
export const EFFORTS = ['low', 'medium', 'high', 'xhigh', 'max'] as const

export type RoleRow = { role: string; model: string; effort: string }

/** One row per role: the stored declaration, else empty (the tool default applies). A failed read gives `null`. */
export function rolesOf(r: Result | null): RoleRow[] | null {
  if (!r || !r.ok) return null
  const stored = new Map<string, RoleRow>()
  for (const o of list(r.data, 'roles') as Obj[]) {
    const role = str(o, 'role')
    if (role) stored.set(role, { role, model: str(o, 'model') ?? '', effort: str(o, 'effort') ?? '' })
  }
  const known: readonly string[] = ROLES
  const names = [...ROLES, ...[...stored.keys()].filter((k) => !known.includes(k))]
  return names.map((role) => stored.get(role) ?? { role, model: '', effort: '' })
}

/** A declaration needs a model; effort is optional. */
export const canDeclare = (row: RoleRow) => row.model !== ''

/** The `agents.role.set` input. */
export const declareInput = (row: RoleRow): Obj => ({ role: row.role, model: row.model, effort: row.effort })
