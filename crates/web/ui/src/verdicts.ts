// The pilot's review of decisions as `diff.reviews` serves it (ST-223): what the Review page reads and sends.
import { list, str, type Obj, type Result } from './api.ts'
import type { LedgerRow } from './gateReads.ts'
import { refusalWords } from './live.ts'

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

const STATES = ['to_review', 'accepted', 'rejected', 'stale']
const actionsOf = (o: Obj): Allowed[] => list(o, 'actions').flatMap((a) => {
  const verdict = str(a, 'verdict') as Verdict | undefined
  return verdict ? [{ verdict, reasonRequired: a.reason_required === true, note: str(a, 'note') ?? '' }] : []
})
const latest = <T extends Obj>(xs: T[]): T | undefined => xs.reduce<T | undefined>((a, x) => (!a || Number(x.at) >= Number(a.at) ? x : a), undefined)

function judged(o: Obj, requests: Obj[]): Judged | null {
  const id = str(o, 'id')
  const revision = str(o, 'review_revision')
  if (!id || !revision) return null
  const q = latest(requests.filter((r) => (r.target as Obj | undefined)?.decision === id && (r.target as Obj).review_revision === revision))
  const a = q && latest(list(q, 'answers').filter((x) => x.applicable === true))
  const asked: Asked | null = q ? { question: str(q, 'question') ?? '', open: q.open === true, answer: a ? (str(a, 'text') ?? '') : null, responder: a ? (str(a, 'responder') ?? null) : null } : null
  const engine = str(o, 'state') ?? ''
  const state = engine === 'clarification_requested' ? 'asked' : engine === 'to_review' && a ? 'answered' : (STATES.find((s) => s === engine) ?? 'to_review')
  return { id, revision, state: state as Judged['state'], reason: str(o, 'reason') ?? null, actions: actionsOf(o), asked }
}

/** A `diff.reviews` answer. */
export function reviewsOf(r: Result): Reviews {
  if (!r.ok) return { kind: 'refused', text: refusalWords(r.id, r.message) }
  const d = r.data
  const rej = (d.rejections ?? {}) as Obj
  const requests = list(d, 'requests')
  const known = rej.state === 'known'
  return {
    kind: 'read', head: str(d, 'head') ?? null, report: str(d, 'report') ?? null, version: Number(d.review_version) || 0, unreadable: str(d, 'unreadable') ?? null,
    decisions: Array.isArray(d.decisions) ? list(d, 'decisions').flatMap((o) => judged(o, requests) ?? []) : null,
    owed: known ? list(rej, 'carriers').flatMap((o): Owed[] => {
      const kind = str(o, 'kind')
      const id = str(o, 'id')
      return id && (kind === 'decision' || kind === 'withdrawn' || kind === 'objection') ? [{ kind, id, revision: str(o, 'review_revision') ?? null, reason: str(o, 'reason') ?? null, summary: str(o, 'summary') ?? null, actions: actionsOf(o) }] : []
    }) : null,
    owedUnknown: known ? null : (str(rej, 'reason') ?? 'The recorded refusals cannot be read.'),
  }
}

/** What the outstanding refusals say among the blockers. */
export function owedLines(r: Reviews | null): string[] {
  if (!r) return []
  if (r.kind === 'refused') return [`Your verdicts cannot be read, so no refusal is known to be cleared: ${r.text}`]
  if (r.owedUnknown !== null) return [`The recorded refusals cannot be read, so none is cleared: ${r.owedUnknown}`]
  return (r.owed ?? []).map((o) => {
    const why = o.reason ?? 'no reason recorded'
    return o.kind === 'decision' ? `You refused decision ${o.id}: ${why}`
      : o.kind === 'withdrawn' ? `You refused decision ${o.id}, since withdrawn from the report: ${why}`
      : `Earlier refusal ${o.summary ?? o.id}: ${why}`
  })
}

/** A `merge_refused` answer: the refusals in the engine's words, and the codes it allows to override; `null` for any other answer. */
export function mergeRefusal(r: Result): { lines: string[]; codes: string[] } | null {
  if (r.ok || r.id !== 'merge_refused') return null
  const reasons = list(r.data ?? {}, 'rows').filter((row) => row.state === 'refused').flatMap((row) => list(row, 'reasons'))
  return { lines: reasons.flatMap((x) => str(x, 'text') ?? []), codes: reasons.filter((x) => x.override_allowed === true).flatMap((x) => str(x, 'code') ?? []) }
}

export const reviewsInput = (pr: string): Obj => ({ pr })
type At = { id: string; revision: string }
const on = (pr: string, head: string, d: At): Obj => ({ pr, head, decision: d.id, review_revision: d.revision })
/** A reason goes with a refusal, and with an acknowledgement when one is given; never with an acceptance. */
export const verdictInput = (pr: string, head: string, d: At, verdict: Exclude<Verdict, 'clarification_requested'>, reason?: string): Obj => ({ ...on(pr, head, d), verdict, ...(reason !== undefined && verdict !== 'accepted' ? { reason } : {}) })
export const askInput = (pr: string, head: string, d: At, question: string): Obj => ({ ...on(pr, head, d), question, fragments: [] })
export const settleInput = (pr: string, objection: string, reason: string): Obj => ({ pr, objection, outcome: 'settled', reason })
export const overrideInput = (pr: string, seen: { head: string; report: string; version: number }, codes: string[], reason: string): Obj => ({ pr, head: seen.head, report: seen.report, review_version: seen.version, codes, reason })

/** The "Verdicts" row of the ledger: what the engine serves of the pilot's own verdicts. */
export function verdictsRowOf(r: Reviews | null): LedgerRow {
  const unknown = (text: string): LedgerRow => ({ label: 'Verdicts', state: 'unknown', text })
  if (r === null) return unknown('Your verdicts are being read.')
  if (r.kind === 'refused') return unknown(r.text)
  if (r.unreadable !== null || r.decisions === null) return { label: 'Verdicts', state: 'need', word: 'unreadable', text: `Your recorded verdicts cannot be read: ${r.unreadable ?? 'the engine lists none'}.` }
  const n = (s: Judged['state']) => r.decisions!.filter((d) => d.state === s).length
  const text = `${r.decisions.length} decisions: ${n('accepted')} accepted, ${n('rejected')} refused, ${n('to_review') + n('stale') + n('asked') + n('answered')} without a verdict.`
  return n('rejected') ? { label: 'Verdicts', state: 'need', word: 'refused', text } : n('accepted') < r.decisions.length ? { label: 'Verdicts', state: 'need', word: 'to give', text } : { label: 'Verdicts', state: 'info', word: 'given', text }
}
