// Settings > Agents: role cards and Accept per project (ST-192 RG-192-11). No I/O here.
import { list, str, strings, type Obj, type Result } from './api.ts'
import { type Mod } from './greyed.ts'

/** The project row for my-agent and setup, which run before any project exists. */
export const UNASSIGNED = 'unassigned'
/** D-5: shown beside Accept. */
export const CEILING = 'Cards confine what the agent can do through Anvil, not what it can do on the machine: Bash, files and network stay with the permission classifier and the sandbox.'

/** A card action; `offModule` names its module when that module is off (the action is not callable now). */
export type ActionMark = { name: string; offModule?: string }
export type CardRow = { role: string; mode: string; tools: string; actions: ActionMark[]; output: string; question: string; digest: string; accepted: boolean }

/** The cards of `agents.card.list` in the server's order; actions of a disabled module are marked. A failed read gives `null`. */
export const cardsOf = (r: Result | null, modules: Mod[] | null): CardRow[] | null => {
  if (!r || !r.ok) return null
  const actionOf = (name: string): ActionMark => {
    const id = name.split('.')[0]
    return modules?.some((m) => m.id === id && !m.enabled) ? { name, offModule: id } : { name }
  }
  return list(r.data, 'cards').flatMap((o) => {
    const role = str(o, 'role')
    if (!role) return []
    const actions = strings(o, 'actions').map(actionOf)
    return [{ role, mode: str(o, 'mode') ?? '', tools: str(o, 'tools') ?? '', actions, output: str(o, 'output') ?? '', question: str(o, 'question') ?? '', digest: str(o, 'digest') ?? '', accepted: o.accepted === true }]
  })
}

/** True when there is at least one card and every card is accepted for the project. */
export const allAccepted = (rows: CardRow[]): boolean => rows.length > 0 && rows.every((r) => r.accepted)

/** One Accept row per project, then the unassigned row last (label "Without a project (my agent, setup)"); duplicates and blanks dropped. */
export const acceptTargets = (projects: string[]): { project: string; label: string }[] => [
  ...[...new Set(projects.map((p) => p.trim()).filter((p) => p !== ''))].map((p) => ({ project: p, label: p })),
  { project: UNASSIGNED, label: 'Without a project (my agent, setup)' },
]

/** The `agents.card.accept` input; null for a blank project. */
export const acceptInput = (project: string): Obj | null => (project.trim() === '' ? null : { project: project.trim() })

/** Declared roles (`agents.role.list`) that have no card, in declaration order. */
export const cardless = (declared: string[], rows: CardRow[]): string[] => declared.filter((r) => !rows.some((x) => x.role === r))
