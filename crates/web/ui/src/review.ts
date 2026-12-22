// Review screen (ST-171): pure functions over `prs.list`, `diff.summary` and `anvil.kg.context-for`.
import { list, str, strings, type Obj } from './api.ts'
import { anySucceeded, locatorParts, oddChecks, prsOfProject, type Pr, type PrList } from './prs.ts'
import type { Scope } from './scope.ts'

export type ReviewRow = Pr & { environment: string }

/** The rows of the lists that the global scope keeps. */
export function reviewRows(lists: PrList[], scope: Scope, repos: (project: string) => string[]): ReviewRow[] {
  return lists
    .filter((l) => scope.env === 'all' || l.environment === scope.env)
    .flatMap((l) => (scope.project === null ? l.prs : prsOfProject(l.prs, repos(scope.project))).map((p) => ({ ...p, environment: l.environment })))
}

export type SortMode = 'triage' | 'updated' | 'age' | 'repo' | 'size' | 'impact'
/** The sort menu, in order. */
export const SORT_MODES: { mode: SortMode; label: string }[] = [
  { mode: 'triage', label: 'Triage' },
  { mode: 'updated', label: 'Updated' },
  { mode: 'age', label: 'Age' },
  { mode: 'repo', label: 'Repository' },
  { mode: 'size', label: 'Size' },
  { mode: 'impact', label: 'Impact' },
]

// Ranks and string order mirror the engine (crates/prs/src/triage.rs).
const IMPACT_RANK = { high: 3, medium: 2, unknown: 1, low: 0 }
const DIFFICULTY_RANK = { S: 0, M: 1, L: 2, XL: 3 }
type Compare = (a: ReviewRow, b: ReviewRow) => number
const text = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0)
const groupOf = (p: ReviewRow) => p.group ?? 4
const red = (p: ReviewRow) => Number(groupOf(p) === 2 && p.checks === 'failure')
const newest: Compare = (a, b) => text(b.updatedAt, a.updatedAt)
const byLocator: Compare = (a, b) => text(a.locator, b.locator)
const byScore: Compare = (a, b) =>
  IMPACT_RANK[b.impact ?? 'unknown'] - IMPACT_RANK[a.impact ?? 'unknown'] ||
  (b.decisions ?? -1) - (a.decisions ?? -1) ||
  (b.difficulty ? DIFFICULTY_RANK[b.difficulty] : -1) - (a.difficulty ? DIFFICULTY_RANK[a.difficulty] : -1) ||
  newest(a, b) ||
  byLocator(a, b)
const triage: Compare = (a, b) => groupOf(a) - groupOf(b) || red(b) - red(a) || byScore(a, b)
const repoName = (p: ReviewRow) => {
  const at = locatorParts(p.locator)
  return (at ? `${at.owner}/${at.repo}` : p.locator).toLowerCase()
}

const COMPARE: Record<SortMode, Compare> = {
  triage,
  updated: (a, b) => newest(a, b) || byLocator(a, b),
  age: (a, b) => newest(b, a) || byLocator(a, b),
  repo: (a, b) => text(repoName(a), repoName(b)) || triage(a, b),
  size: (a, b) => b.additions + b.deletions - (a.additions + a.deletions) || newest(a, b) || byLocator(a, b),
  impact: byScore,
}

/** A sorted copy (`.ctdd/stories/ST-183/`, AC-1 and AC-3). */
export const sortRows = (rows: ReviewRow[], mode: SortMode): ReviewRow[] => [...rows].sort(COMPARE[mode])

const HEADINGS = ['Waiting for your review', 'Yours, open', 'Yours, draft', 'Everything else']

/** The sorted rows under their headings (AC-2); `heading` is `null` outside the triage mode. */
export function groupRows(rows: ReviewRow[], mode: SortMode): { heading: string | null; rows: ReviewRow[] }[] {
  const sorted = sortRows(rows, mode)
  const sections = mode === 'triage' ? HEADINGS.map((heading, i) => ({ heading, rows: sorted.filter((p) => groupOf(p) === i + 1) })) : [{ heading: null, rows: sorted }]
  return sections.filter((s) => s.rows.length > 0)
}

/** "impact high · L"; empty without both fields (AC-4). */
export const scoreWords = (p: Pick<ReviewRow, 'impact' | 'difficulty'>): string => (p.impact && p.difficulty ? `impact ${p.impact} · ${p.difficulty}` : '')

export const prState = (p: { state: string; draft: boolean }): 'open' | 'draft' | 'merged' | 'closed' =>
  p.state === 'merged' ? 'merged' : p.state === 'closed' ? 'closed' : p.draft ? 'draft' : 'open'

export const checkKind = ({ checks, items }: Pick<Pr, 'checks' | 'items'>): 'pass' | 'fail' | 'running' | 'none' =>
  checks === 'success' ? (anySucceeded(items) && oddChecks(items).length === 0 ? 'pass' : 'none') : ({ failure: 'fail', pending: 'running', none: 'none' } as const)[checks]

/** The list to show after a read: the new one, else the last known marked old. */
export const nextList = (last: PrList | null, read: PrList | null): { list: PrList | null; old: boolean } =>
  read ? { list: read, old: false } : { list: last, old: last !== null }

export type ReviewState = 'accepted' | 'rejected' | 'to_review'
export type RDecision = { id: string; category: string; summary: string; files: string[]; risk: string; coverage: string; digest: string; digest8: string; review: ReviewState; reason?: string; reviewedHead?: string }
export type Stale = { decision: string; state: string; digest: string; head: string; /** It still blocks the merge. */ blocks: boolean; summary?: string; reason?: string }
export type Review =
  | { kind: 'absent' | 'too_large'; items: RDecision[]; impact: null; stale: Stale[] }
  | { kind: 'list'; items: RDecision[]; impact: { untouchedCallers: number; tests: number } | null; stale: Stale[] }

const RISKS = ['high', 'medium', 'low', 'unrated']
const COVERAGES = ['respects', 'violates', 'uncovered']
const REVIEWS: ReviewState[] = ['accepted', 'rejected', 'to_review']

/** A `diff.summary` answer as the screen shows it. */
export function toReview(d: Obj): Review {
  const stale = list(d, 'stale_reviews').flatMap((o): Stale[] => {
    const decision = str(o, 'decision')
    const summary = str(o, 'summary')
    const reason = str(o, 'reason')
    return decision ? [{ decision, state: str(o, 'state') ?? '', digest: str(o, 'digest') ?? '', head: str(o, 'head') ?? '', blocks: o.blocks === true, ...(summary ? { summary } : {}), ...(reason ? { reason } : {}) }] : []
  })
  if (str(d, 'decisions_error') === 'change_too_large') return { kind: 'too_large', items: [], impact: null, stale }
  if (!Array.isArray(d.decisions)) return { kind: 'absent', items: [], impact: null, stale }
  const items = list(d, 'decisions').flatMap((o): RDecision[] => {
    const id = str(o, 'id')
    const summary = str(o, 'summary')
    if (!id || !summary) return []
    const risk = str(o, 'risk') ?? ''
    const coverage = str(o, 'coverage') ?? ''
    const digest = str(o, 'digest') ?? ''
    const review = REVIEWS.find((r) => r === str(o, 'review')) ?? 'to_review'
    const reason = str(o, 'reason')
    const reviewedHead = str(o, 'reviewed_head')
    return [{
      id, category: str(o, 'category') ?? '', summary, files: strings(o, 'files'),
      risk: RISKS.includes(risk) ? risk : 'unknown', coverage: COVERAGES.includes(coverage) ? coverage : 'unknown',
      digest, digest8: /^[0-9a-f]{16}$/.test(digest) ? digest.slice(0, 8) : '', review, ...(reason ? { reason } : {}), ...(reviewedHead ? { reviewedHead } : {}),
    }]
  })
  const im = d.impact && typeof d.impact === 'object' ? (d.impact as Obj) : null
  return { kind: 'list', items, impact: im ? { untouchedCallers: list(im, 'untouched_callers').length, tests: Array.isArray(im.tests) ? im.tests.length : 0 } : null, stale }
}

export const decisionCounts = (items: Pick<RDecision, 'review'>[]) => ({
  total: items.length,
  rejected: items.filter((i) => i.review === 'rejected').length,
  accepted: items.filter((i) => i.review === 'accepted').length,
  toReview: items.filter((i) => i.review === 'to_review').length,
})

export const ruleCoverage = (items: Pick<RDecision, 'coverage'>[]) => ({
  respects: items.filter((i) => i.coverage === 'respects').length,
  violates: items.filter((i) => i.coverage === 'violates').length,
  uncovered: items.filter((i) => i.coverage === 'uncovered').length,
  unknown: items.filter((i) => i.coverage === 'unknown').length,
})

/** `null` when the reason is acceptable: 1 to 200 characters, one line. */
export const reasonError = (r: string): string | null =>
  [...r].length === 0 ? 'A reason is needed.' : [...r].length > 200 ? 'At most 200 characters.' : /\p{Cc}/u.test(r) ? 'One line, no control character.' : null

/** The lines the server's merge gate names for rejected decisions (gate.rs read_summary). */
export const mergeBlockedLines = (items: Pick<RDecision, 'id' | 'review' | 'reason'>[]): string[] =>
  items.filter((i) => i.review === 'rejected').map((i) => {
    const id = i.id.replace(/[\n\r]/g, ' ')
    return i.reason ? `decision ${id}: ${i.reason.replace(/\p{Cc}/gu, ' ')}` : `decision ${id}`
  })

/** The refusals that a new analysis no longer matches, and the reviews nobody can read: they block until the pilot takes them back. */
export const heldOf = (stale: Stale[]): Stale[] => stale.filter((s) => s.blocks)
/** The merge gate's line for one of them (gate.rs read_summary). */
export const heldLine = (s: Stale): string => {
  const id = s.decision.replace(/[\n\r]/g, ' ')
  if (s.state === 'unreadable') return `decision ${id}: its recorded review cannot be read`
  return `decision ${id}, refused before this analysis${s.reason ? `: ${s.reason.replace(/\p{Cc}/gu, ' ')}` : ''}`
}
export const staleBanner = (all: Stale[]): string | null => {
  const stale = all.filter((s) => !s.blocks && s.state !== 'to_review')
  return stale.length === 0 ? null
    : stale.length === 1 ? `A review no longer applies: ${stale[0].decision} changed since head ${stale[0].head.slice(0, 7)} (digest ${/^[0-9a-f]{16}$/.test(stale[0].digest) ? stale[0].digest.slice(0, 8) : '?'}).`
    : `${stale.length} reviews no longer apply: ${stale.map((s) => s.decision).join(', ')} changed since the head they were given on.`
}

/** The input of `diff.review`; a reason only goes with accepted or rejected. */
export const diffReviewInput = (pr: string, head: string, d: Pick<RDecision, 'id' | 'digest'>, state: ReviewState, reason?: string): Obj => ({
  pr, head, decision: d.id, digest: d.digest, state, ...(reason !== undefined && state !== 'to_review' ? { reason } : {}),
})

/** Seeds for `anvil.kg.context-for`: the files of the decisions, in the locator's repo. */
export function kgSeeds(locator: string, items: { files: string[] }[]): string[] {
  const repo = locatorParts(locator)?.repo
  return repo ? [...new Set(items.flatMap((i) => i.files).map((f) => `file:${repo}:${f}`))].sort() : []
}

export const memoryNotes = (d: Obj): { id: string; statement: string; stale: boolean }[] =>
  list(d, 'picks').flatMap((o) => {
    const id = str(o, 'id')
    const statement = str(o, 'statement')
    return id && statement ? [{ id, statement, stale: str(o, 'freshness') !== 'fresh' }] : []
  })

export const rowKey = (p: { environment: string; locator: string }): string => `${p.environment}:${p.locator}`

/** The accordion: the open row after a click on `key` (a second click closes it). */
export const toggleOpen = (open: string | null, key: string): string | null => (open === key ? null : key)

/** "5m", "3h", "2d" since `iso`; empty when the date is unreadable. */
export function ageWords(iso: string, now: number): string {
  const t = Date.parse(iso)
  if (Number.isNaN(t)) return ''
  const m = Math.max(0, Math.floor((now - t) / 60_000))
  return m < 60 ? `${m}m` : m < 1440 ? `${Math.floor(m / 60)}h` : `${Math.floor(m / 1440)}d`
}
