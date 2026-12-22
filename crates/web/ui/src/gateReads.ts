// What the merge gate reads today (ST-220 T-5a): checks, declared rules, recorded verdicts. Pure; anything not served is `unknown`.
import type { Obj, Result } from './api.ts'
import type { Pr } from './prs.ts'
import type { Report } from './renderDecision.ts'
import type { RDecision, Review } from './review.ts'

export type LedgerRow = { label: string; state: 'unknown' | 'need' | 'pass' | 'info'; word?: string; text: string }
export type Rule = { name: string; state: 'ok' | 'weakened' | 'violated' }
export type GateRead =
  | { kind: 'loading' }
  | { kind: 'down' }
  | { kind: 'off' }
  | { kind: 'refused'; id: string; text: string }
  | { kind: 'read'; base: string; rules: Rule[] | null; review: Review }
/** The row of the pull request list; `old` when the list is not the latest one. */
export type Listed = { pr: Pick<Pr, 'head' | 'checks' | 'items' | 'draft' | 'blocker' | 'blockerText'>; old: boolean } | null

/** The declared rules of a summary; `null` when one of them is unreadable. */
export function rulesOf(_d: Obj): Rule[] | null {
  throw new Error('T-9')
}
/** A `diff.summary` answer. */
export function gateOf(_r: Result): GateRead {
  throw new Error('T-9')
}
export function checksRow(_l: Listed, _head: string): LedgerRow {
  throw new Error('T-9')
}
export function rulesRow(_g: GateRead): LedgerRow {
  throw new Error('T-9')
}
export function verdictsRow(_g: GateRead): LedgerRow {
  throw new Error('T-9')
}
/** Never `pass`: no merge verdict is served before the merge itself. */
export function mergeRow(_l: Listed, _head: string, _g: GateRead): LedgerRow {
  throw new Error('T-9')
}
/** The summary decision each report decision states, when exactly one says the same text on the same file against the same base; the others stay apart. */
export function linkDecisions(_r: Pick<Report, 'base' | 'decisions'>, _g: GateRead): { byId: Map<string, RDecision>; rest: RDecision[] } {
  throw new Error('T-9')
}
/** Why Accept and Refuse are off, `null` when they are on. */
export function verdictOff(_a: { offered: boolean; listedHead: string | undefined; head: string; open: number; total: number }): string | null {
  throw new Error('T-9')
}
