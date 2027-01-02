// Settings > Agents: per-role model and effort (ST-81). No I/O here.
import { list, num, obj, str, type Obj, type Result } from './api.ts'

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

// ---- ST-176 skeleton ----
export type TierRow = { tier: number; model: string; effort: string }
/** The tiers of `agents.settings.get`, 1 to 3 in order; a failed read gives `null`. */
export const tiersOf = (r: Result | null): TierRow[] | null => {
  if (!r || !r.ok) return null
  return list(r.data, 'tiers')
    .flatMap((o) => {
      const tier = num(o, 'tier')
      return tier !== undefined && tier >= 1 && tier <= 3 ? [{ tier, model: str(o, 'model') ?? '', effort: str(o, 'effort') ?? '' }] : []
    })
    .sort((a, b) => a.tier - b.tier)
}
/** The `agents.settings.tier` input; null when it would be refused (tier outside 1..3, model not a name, effort not a known word). */
export const tierInput = (t: TierRow): Obj | null => {
  const model = t.model.trim()
  if (![1, 2, 3].includes(t.tier) || !/^[A-Za-z0-9][A-Za-z0-9._\-\[\]]*$/.test(model) || !(EFFORTS as readonly string[]).includes(t.effort)) return null
  return { tier: t.tier, model, effort: t.effort }
}
export type Pin = { role: string; model: string; effort: string; unreadable: boolean }
/** The role declarations of `agents.role.list` as pins, in the server's order; a failed read gives `null`. */
export const pinsOf = (r: Result | null): Pin[] | null => {
  if (!r || !r.ok) return null
  return list(r.data, 'roles').flatMap((o) => {
    const role = str(o, 'role')
    if (!role) return []
    return [o.problem !== undefined ? { role, model: '', effort: '', unreadable: true } : { role, model: str(o, 'model') ?? '', effort: str(o, 'effort') ?? '', unreadable: false }]
  })
}
/** The `agents.role.unset` input. */
export const unsetInput = (role: string): Obj => ({ role })

/** The limits of the machine as the fields show them (`agents.machine.show`, ST-254 RG-254-20). */
export type Limits = { memoryShare: string; sessionGb: string; diskGb: string; load: string; pressure: string }
export const PRESSURES = ['normal', 'high', 'critical'] as const
/** A trimmed string of digits worth at least `min`, as a number; else null. */
const whole = (text: string, min: number): number | null => {
  const t = text.trim()
  const n = Number(t)
  return /^\d+$/.test(t) && Number.isSafeInteger(n) && n >= min ? n : null
}
/** The stored limits; a failed read gives `null`. */
export const limitsOf = (r: Result | null): Limits | null => {
  if (!r || !r.ok) return null
  const l = obj(r.data.limits)
  const [memory, session, disk] = [num(l, 'memory_share_pct'), num(l, 'session_memory_gb'), num(l, 'disk_free_floor_gb')]
  const [load, pressure] = [str(l, 'load_per_core_max'), str(l, 'pressure_max')]
  if (memory === undefined || session === undefined || disk === undefined || load === undefined || pressure === undefined) return null
  return { memoryShare: String(memory), sessionGb: String(session), diskGb: String(disk), load, pressure }
}
/** The `agents.settings.machine-limits` input; null when a field would read as its default. */
export const limitsInput = (l: Limits): Obj | null => {
  const [memory, session, disk, load] = [whole(l.memoryShare, 1), whole(l.sessionGb, 1), whole(l.diskGb, 0), Number(l.load.trim())]
  if (memory === null || memory > 100 || session === null || disk === null || !Number.isFinite(load) || load <= 0 || !(PRESSURES as readonly string[]).includes(l.pressure)) return null
  return { memory_share_pct: memory, session_memory_gb: session, disk_free_floor_gb: disk, load_per_core_max: String(load), pressure_max: l.pressure }
}
/** The `agents.chantier.budget` input, from the identity its served verbs carry; null without a whole number of at least 1 or without that identity. */
export const budgetInput = (verbs: { input: Obj }[], project: string, tokens: string): Obj | null => {
  const n = whole(tokens, 1)
  const item = verbs.find((v) => str(v.input, 'chantier') && Number.isInteger(v.input.rev))?.input
  return n === null || !item ? null : { chantier: item.chantier, rev: item.rev, tokens: n, ...(project ? { project } : {}) }
}
/** The `agents.settings.run-limits` input; null unless both are whole numbers of at least 1. */
export const runLimitsInput = (tokens: string, minutes: string): Obj | null => {
  const [t, m] = [whole(tokens, 1), whole(minutes, 1)]
  return t === null || m === null ? null : { max_tokens: t, time_limit_secs: m * 60 }
}
