// Needs you: the group, the reasons and the order of each entry, and the diagnoses of the records (ST-232). Pure, from served facts only. Tested by urgency.test.ts.
import type { Card } from './card.ts'
import type { Left } from './left.ts'
import type { Session } from './model.ts'
import type { WorkRow } from './work.ts'

export type Group = 'now' | 'you' | 'tidy'
/** The groups in order: title, and what being in it means. */
export const GROUPS: { id: Group; title: string; why: string }[] = [
  { id: 'now', title: 'Blocks work now', why: 'An agent stands idle, or other work is stopped, until you act.' },
  { id: 'you', title: 'Waits for you', why: 'A decision or a check. No running agent is stopped on it.' },
  { id: 'tidy', title: 'Records to tidy', why: 'These records contradict themselves or cannot be read. Nothing waits for you behind them.' },
]
export const ORDER = 'In each group: critical and production first, then what most other work waits for, the nearest deadline, what an agent waits on, the oldest.'

export type Deadline = { day: string; what: string }
export type Rank = { group: Exclude<Group, 'tidy'>; critical: boolean; production: boolean; waiting: string[]; deadline?: Deadline; idle: boolean; since?: number; reasons: string[] }
/** One diagnosis shared by records: `row` gives the project and the link, `detail` what this record says. */
export type Diagnosis = { key: 'passed' | 'blocked' | 'unreadable'; question: string; clears: string; items: { id: string; title: string; detail: string; row: WorkRow }[] }

/** The nearest deadline of each story (lowercase id): the end of its epic or the target of its milestone. */
export function deadlines(_left: Left): Map<string, Deadline> { throw new Error('ST-232 T-2') }

/** The work items that wait for `row`, as the engine names them in `launch_refused`. */
export function waiters(_row: WorkRow, _all: WorkRow[]): string[] { throw new Error('ST-232 T-2') }

export function rankRow(_row: WorkRow, _now: number, _all: WorkRow[], _due: Map<string, Deadline>): Rank { throw new Error('ST-232 T-2') }

export function rankSession(_s: Session, _now: number): Rank { throw new Error('ST-232 T-2') }

export function rankCard(_c: Card, _now: number): Rank { throw new Error('ST-232 T-2') }

/** By group, then by the rules of `ORDER`; equal entries keep their order. */
export function ranked<T extends { rank: Rank }>(_xs: T[]): T[] { throw new Error('ST-232 T-2') }

/** The rows that ask something, and the diagnoses of those that only need tidying; every row is in one of the two. */
export function diagnose(_rows: WorkRow[]): { rest: WorkRow[]; diagnoses: Diagnosis[] } { throw new Error('ST-232 T-2') }

/** The project of an entry, or why it has none. */
export function projectWords(_project: string, _row?: WorkRow): string { throw new Error('ST-232 T-2') }
