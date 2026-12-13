// Settings > Agents: role cards and Accept per project (ST-192 RG-192-11). No I/O here.
import { type Obj, type Result } from './api.ts'
import { type Mod } from './greyed.ts'

/** The project row for my-agent and setup, which run before any project exists. */
export const UNASSIGNED = 'unassigned'
/** D-5: shown beside Accept. */
export const CEILING = 'Cards confine what the agent can do through Anvil, not what it can do on the machine: Bash, files and network stay with the permission classifier and the sandbox.'

/** A card action; `offModule` names its module when that module is off (the action is not callable now). */
export type ActionMark = { name: string; offModule?: string }
export type CardRow = { role: string; mode: string; tools: string; actions: ActionMark[]; output: string; question: string; digest: string; accepted: boolean }

/** The cards of `agents.card.list` in the server's order; actions of a disabled module are marked. A failed read gives `null`. */
export const cardsOf = (_r: Result | null, _modules: Mod[] | null): CardRow[] | null => null

/** True when there is at least one card and every card is accepted for the project. */
export const allAccepted = (_rows: CardRow[]): boolean => false

/** One Accept row per project, then the unassigned row last (label "Without a project (my agent, setup)"); duplicates and blanks dropped. */
export const acceptTargets = (_projects: string[]): { project: string; label: string }[] => []

/** The `agents.card.accept` input; null for a blank project. */
export const acceptInput = (_project: string): Obj | null => ({})

/** Declared roles (`agents.role.list`) that have no card, in declaration order. */
export const cardless = (_declared: string[], _rows: CardRow[]): string[] => []
