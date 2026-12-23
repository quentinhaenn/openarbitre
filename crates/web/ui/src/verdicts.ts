// The pilot's review of decisions as `diff.reviews` serves it (ST-223). STUB: signatures only, the code is not written.
import type { Obj, Result } from './api.ts'

export type Verdict = 'accepted' | 'rejected' | 'clarification_requested' | 'acknowledged'
export type Allowed = { verdict: Verdict; reasonRequired: boolean; note: string }
/** The latest question on a decision; `answer` is the latest answer that applies, `null` without one. */
export type Asked = { question: string; open: boolean; answer: string | null; responder: string | null }
export type Judged = { id: string; revision: string; state: 'to_review' | 'accepted' | 'rejected' | 'stale' | 'asked' | 'answered'; reason: string | null; actions: Allowed[]; asked: Asked | null }
export type Owed = { kind: 'decision' | 'withdrawn' | 'objection'; id: string; revision: string | null; reason: string | null; summary: string | null; actions: Allowed[] }
/** `decisions` and `owed` are `null` when unknown, never an empty list. */
export type Reviews =
  | { kind: 'read'; head: string | null; report: string | null; version: number; unreadable: string | null; decisions: Judged[] | null; owed: Owed[] | null; owedUnknown: string | null }
  | { kind: 'refused'; text: string }

export const reviewsOf = (_r: Result): Reviews => ({ kind: 'refused', text: '' })
/** What the outstanding refusals say among the blockers. */
export const owedLines = (_r: Reviews): string[] => []
/** A `merge_refused` answer: the refusals in the engine's words, and the codes it allows to override; `null` for any other answer. */
export const mergeRefusal = (_r: Result): { lines: string[]; codes: string[] } | null => null

export const reviewsInput = (_pr: string): Obj => ({})
export const verdictInput = (_pr: string, _head: string, _d: { id: string; revision: string }, _verdict: Exclude<Verdict, 'clarification_requested'>, _reason?: string): Obj => ({})
export const askInput = (_pr: string, _head: string, _d: { id: string; revision: string }, _question: string): Obj => ({})
export const settleInput = (_pr: string, _objection: string, _reason: string): Obj => ({})
export const overrideInput = (_pr: string, _seen: { head: string; report: string; version: number }, _codes: string[], _reason: string): Obj => ({})
