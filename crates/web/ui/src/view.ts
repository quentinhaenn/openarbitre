// The served view of a work item (`agents.chantier.list` row): docs/contract/ST-217.md. Pure, no clock. Tested by view.test.ts.
import type { Obj } from './api.ts'
import type { Band } from './work.ts'

export type Blocking = { condition: string; owner: string; since?: number; until?: number; detail: string[] }
export type Transition = { rev: number; kind: string; phase: string; by: string; at: number }
export type View = { chantier: string; project: string; attempt?: number; blocking?: Blocking; last?: Transition }
export type BlockingLine = { what: string; owner: string; since?: string; until?: string; also?: string }

/** Null without a work item name; a malformed part reads as absent. */
export const toView = (_row: Obj): View | null => null

/** An unknown id is shown verbatim, `known` false. */
export const conditionWords = (_id: string): { words: string; known: boolean } => ({ words: '', known: false })

export const ownerLabel = (_owner: string | undefined): string => ''

/** First match wins. */
export const bandOf = (_b: Blocking): Band => 'waits'

export const blockingLine = (_b: Blocking, _now: number): BlockingLine => ({ what: '', owner: '' })

export const lastLine = (_last: Transition, _now: number): string => ''
