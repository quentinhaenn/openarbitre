// What the merge gate reads today (ST-220 T-5a): checks, declared rules, recorded verdicts. Pure; anything not served is `unknown`.
import { list, str, strings, type Obj, type Result } from './api.ts'
import { refusalWords } from './live.ts'
import { anySucceeded, mergeOff, oddChecks, tally, type Pr } from './prs.ts'
import type { Report } from './renderDecision.ts'
import { decisionCounts, heldLine, heldOf, mergeBlockedLines, toReview, type RDecision, type Review } from './review.ts'

export type LedgerRow = { label: string; state: 'unknown' | 'need' | 'info'; word?: string; text: string }
export type Freshness = 'current' | 'stale' | 'unknown'
export type Rule = { name: string; state: 'ok' | 'weakened' | 'violated' }
export type GateRead =
  | { kind: 'loading' }
  | { kind: 'down' }
  | { kind: 'off' }
  | { kind: 'refused'; id: string; text: string }
  | { kind: 'read'; base: string; rules: Rule[] | null; /** Whether the base's rules file was refused; `null` when the summary does not say. */ baseRefused: boolean | null; /** Whether the summary still describes this head. */ freshness: Freshness; staleBecause: string[]; review: Review; /** Why the decisions are missing. */ error?: string; zonesLowered: string[] }
/** The row of the pull request list; `old` when the list is not the latest one. */
export type Listed = { pr: Pick<Pr, 'head' | 'state' | 'checks' | 'items' | 'draft' | 'blocker' | 'blockerText'>; old: boolean } | null

const STATES: Rule['state'][] = ['ok', 'weakened', 'violated']
/** The engine lists at most this many checks. */
const CHECKS_CAP = 50
const UNREAD = {
  loading: 'The decision summary is being read.',
  down: 'The service does not answer: the decision summary is not read.',
  off: 'This service does not serve decision summaries.',
}
const unreadText = (g: Exclude<GateRead, { kind: 'read' }>) => (g.kind === 'refused' ? g.text : UNREAD[g.kind])
const unknown = (label: string, text: string): LedgerRow => ({ label, state: 'unknown', text })
export const short = (h: string) => h.slice(0, 8)
const count = (n: number, word: string) => `${n} ${word}${n === 1 ? '' : 's'}`

/** The declared rules of a summary; `null` when one of them is unreadable. */
export function rulesOf(d: Obj): Rule[] | null {
  if (!Array.isArray(d.rules)) return null
  const rules = list(d, 'rules').flatMap((o): Rule[] => {
    const name = str(o, 'name')
    const state = STATES.find((s) => s === str(o, 'state'))
    return name && state ? [{ name, state }] : []
  })
  return rules.length === d.rules.length ? rules : null
}
/** A `diff.summary` answer. */
export function gateOf(r: Result): GateRead {
  if (!r.ok) return { kind: 'refused', id: r.id, text: refusalWords(r.id, r.message) }
  return { kind: 'read', base: str(r.data, 'base') ?? '', rules: rulesOf(r.data), baseRefused: typeof r.data.base_refused === 'boolean' ? r.data.base_refused : null, freshness: r.data.freshness === 'current' || r.data.freshness === 'stale' ? r.data.freshness : 'unknown', staleBecause: Array.isArray(r.data.stale_because) ? r.data.stale_because.map(String) : [], review: toReview(r.data), error: str(r.data, 'decisions_error'), zonesLowered: strings(r.data, 'zones_lowered') }
}
/** Why the list says nothing about this head, `null` when it does. */
function unlisted(l: Listed, head: string): string | null {
  if (!l) return 'The pull request is not in the current list or scope.'
  if (l.pr.head !== head) return `The list shows head ${short(l.pr.head)}, this report was read at ${short(head)}.`
  return l.old ? 'The last read of GitHub failed: refresh the list.' : null
}
export function checksRow(l: Listed, head: string): LedgerRow {
  const why = unlisted(l, head)
  if (why !== null) return unknown('Checks', why)
  const { checks, items } = l!.pr
  const total = items.length >= CHECKS_CAP ? `${CHECKS_CAP} or more` : `${items.length}`
  const noun = items.length === 1 ? 'check' : 'checks'
  const named = (state: string) => items.filter((i) => i.state === state).map((i) => i.name)
  if (checks === 'failure') {
    const bad = named('failure')
    return { label: 'Checks', state: 'need', word: 'failing', text: bad.length ? `${bad.length} of ${total} ${noun} failing: ${bad.join(', ')}.` : 'GitHub reports failing checks.' }
  }
  if (checks === 'pending') {
    const running = named('pending')
    return unknown('Checks', running.length ? `${running.length} of ${total} ${noun} still running: ${running.join(', ')}.` : 'GitHub reports checks still running.')
  }
  if (checks === 'none') return unknown('Checks', 'GitHub reports no check on this head.')
  if (items.length === 0) return unknown('Checks', 'GitHub reports a success but lists no check on this head.')
  const odd = oddChecks(items).map((i) => i.name)
  if (odd.length) return unknown('Checks', `GitHub sums the checks up as a success, but ${odd.length} of ${total} ${noun} ${odd.length === 1 ? 'does' : 'do'} not say so: ${odd.join(', ')}.`)
  if (!anySucceeded(items)) return unknown('Checks', `None of the checks listed on this head succeeded: ${tally(items)}.`)
  return { label: 'Checks', state: 'info', word: 'none failing', text: `${total} ${noun} on this head: ${tally(items)}.` }
}
/** What must be said of the age of a summary next to any reading of it; empty when it is current. */
export function freshWords(f: Freshness, because: string[]): string {
  if (f === 'current') return ''
  if (f === 'unknown') return 'Anvil cannot tell whether this summary is still current. Compute it again to know.'
  const why = [because.includes('base') && 'the commit this head is compared with changed since', because.includes('analysis') && 'Anvil reads code differently since'].filter(Boolean).join(', and ')
  return `This summary is out of date${why && `: ${why}`}. Compute it again.`
}
/** A row read from a summary: never clean when the summary is not current, and it says so. */
function aged(g: GateRead, row: LedgerRow): LedgerRow {
  const words = g.kind === 'read' ? freshWords(g.freshness, g.staleBecause) : ''
  if (!words) return row
  const text = `${row.text} ${words}`
  return row.state === 'info' ? unknown(row.label, text) : { ...row, text }
}
export const BASE_UNKNOWN = 'Base evaluation unknown: this summary was made before Anvil recorded whether the rules of the base were applied. Compute it again to know.'
const BASE_REFUSED = 'The rules file of the base is refused: only the rules of this head were applied.'
/** What must be said of the base's rules next to any reading of the summary; empty when they were applied. */
export const baseWords = (refused: boolean | null): string => (refused === null ? BASE_UNKNOWN : refused ? BASE_REFUSED : '')
export const rulesRow = (g: GateRead): LedgerRow => aged(g, readRules(g))
function readRules(g: GateRead): LedgerRow {
  if (g.kind !== 'read') return unknown('Rules', unreadText(g))
  const rules = g.rules
  if (!rules) return unknown('Rules', 'The declared rules could not be read.')
  const base = baseWords(g.baseRefused)
  if (rules.length === 0) return unknown('Rules', base || 'This repository declares no rule: nothing was evaluated.')
  const named = (state: Rule['state']) => rules.filter((r) => r.state === state).map((r) => r.name)
  const [violated, weakened] = [named('violated'), named('weakened')]
  const all = count(rules.length, 'declared rule')
  const also = base && ` ${base}`
  if (violated.length) return { label: 'Rules', state: 'need', word: 'violated', text: `${violated.length} of ${all} violated: ${violated.join(', ')}.${also}` }
  if (weakened.length) return { label: 'Rules', state: 'need', word: 'weakened', text: `This change weakens ${weakened.length} of ${all}: ${weakened.join(', ')}.${also}` }
  if (g.baseRefused) return { label: 'Rules', state: 'need', word: 'base refused', text: `${BASE_REFUSED} None of them is violated.` }
  if (base) return unknown('Rules', base)
  return { label: 'Rules', state: 'info', word: 'none violated', text: `${all}, none violated at this head. The summary does not say whether each one reached code.` }
}
const heldWords = (n: number) => `${count(n, 'earlier refusal')} still ${n === 1 ? 'blocks' : 'block'} the merge.`
export const verdictsRow = (g: GateRead, head: string): LedgerRow => aged(g, readVerdicts(g, head))
function readVerdicts(g: GateRead, head: string): LedgerRow {
  if (g.kind !== 'read') return unknown('Verdicts', unreadText(g))
  const row = listedVerdicts(g, head)
  const held = heldOf(g.review.stale).length
  return held ? { label: 'Verdicts', state: 'need', word: 'refused', text: `${row.text} ${heldWords(held)}` } : row
}
/** What the listed decisions say of the verdicts. */
function listedVerdicts(g: Extract<GateRead, { kind: 'read' }>, head: string): LedgerRow {
  if (g.review.kind === 'too_large') return unknown('Verdicts', 'The change is too large to list its decisions.')
  if (g.review.kind === 'absent') return unknown('Verdicts', g.error ? 'The decisions could not be extracted: review the full diff.' : 'The decision summary carries no decisions.')
  const c = decisionCounts(g.review.items)
  if (c.total === 0) return unknown('Verdicts', 'The decision summary lists no decision: there is nothing to judge.')
  const elsewhere = g.review.items.filter((i) => i.review !== 'to_review' && i.reviewedHead !== undefined && i.reviewedHead !== head).length
  const text = `${count(c.total, 'decision')} in the summary: ${c.accepted} accepted, ${c.rejected} refused, ${c.toReview} without a verdict.${elsewhere ? ` ${elsewhere} given at another head: the files may have changed since.` : ''}`
  if (c.rejected) return { label: 'Verdicts', state: 'need', word: 'refused', text }
  if (c.toReview) return { label: 'Verdicts', state: 'need', word: 'to give', text }
  return { label: 'Verdicts', state: 'info', word: 'given', text }
}
const violated = (g: GateRead) => (g.kind === 'read' ? (g.rules ?? []).filter((r) => r.state === 'violated').map((r) => r.name) : [])
/** Never `pass`: no merge verdict is served before the merge itself. */
export function mergeRow(l: Listed, head: string, g: GateRead, owed = 0): LedgerRow {
  if (l && l.pr.state !== 'open') return { label: 'Merge', state: 'info', word: l.pr.state, text: `GitHub reports this pull request as ${l.pr.state}.` }
  const why = unlisted(l, head)
  if (!l || l.pr.head !== head) return unknown('Merge', why!)
  const facts: string[] = []
  if (g.kind === 'read') {
    facts.push(...mergeBlockedLines(g.review.items).map((line) => `You refused ${line.replace(/\.$/, '')}.`))
    facts.push(...heldOf(g.review.stale).map((s) => `D${heldLine(s).slice(1).replace(/\.$/, '')}.`))
    const broken = violated(g)
    if (broken.length) facts.push(`${broken.length === 1 ? 'Rule' : 'Rules'} violated: ${broken.join(', ')}.`)
  }
  if (owed) facts.push(`${count(owed, 'refusal')} of yours ${owed === 1 ? 'stands' : 'stand'}: lift or settle each before merging.`)
  const blocked = why === null ? mergeOff(l.pr, false) : null
  if (blocked) facts.push(blocked)
  const unread = g.kind === 'read' ? '' : ' The decision summary is not read, so nothing is claimed about it.'
  if (facts.length) return { label: 'Merge', state: 'need', word: 'blocked', text: facts.join(' ') + unread }
  const tested = unread ? 'GitHub reports no blocker.' : 'GitHub reports no blocker. The decision check runs when you merge: no merge verdict exists before that.'
  return unknown('Merge', (why ?? tested) + unread)
}
/** The summary decision each report decision states: same base, same text, same file when it has a source, unique both ways; the others stay apart. */
export function linkDecisions(r: Pick<Report, 'base' | 'decisions'>, g: GateRead): { byId: Map<string, RDecision>; rest: RDecision[] } {
  const byId = new Map<string, RDecision>()
  if (g.kind !== 'read') return { byId, rest: [] }
  const mine = r.base.resolved === g.base ? (r.decisions ?? []) : []
  const same = (d: (typeof mine)[number], s: RDecision) => d.after.text === s.summary && (d.evidence.length === 0 || d.evidence.some((e) => s.files.includes(e.path)))
  for (const d of mine) {
    const found = g.review.items.filter((s) => same(d, s))
    if (found.length === 1 && mine.filter((o) => same(o, found[0])).length === 1) byId.set(d.id, found[0])
  }
  const linked = new Set(byId.values())
  return { byId, rest: g.review.items.filter((s) => !linked.has(s)) }
}
/** Why Accept and Refuse are off, `null` when they are on. */
export function verdictOff(a: { offered: boolean; listed: Pick<Pr, 'head' | 'state'> | null; head: string }): string | null {
  if (!a.offered) return 'This service does not record verdicts.'
  if (!a.listed) return 'This pull request is not in the current list or scope: no verdict can be recorded.'
  if (a.listed.state !== 'open') return `This pull request is ${a.listed.state}: no verdict can change it.`
  if (a.listed.head !== a.head) return 'The head moved since this report was read: read it again.'
  return null
}
/** Why Accept is off for a decision of the summary left apart: its sources are not on the page (ST-235 R-3). */
export const unlinkedLock = (g: GateRead, base: string): string =>
  `Accept is locked: this decision could not be matched to the report's sources.${g.kind === 'read' && g.base !== base ? ' Compute the decision summary again.' : ''}`
/** Why Accept alone is off, `null` when there are sources and every one was shown (ST-235 R-3). */
export function acceptWaits(open: number, total: number, unread: number): string | null {
  if (total === 0) return 'Accept is locked: the report gives no source for this decision. You can refuse it.'
  if (open >= total) return null
  if (open + unread >= total) return `Accept is locked: ${count(unread, 'source')} could not be read. Retry ${unread === 1 ? 'it' : 'them'}, or refuse.`
  return `Open every source to accept: ${open} of ${total} opened${unread ? `, ${unread} could not be read` : ''}.`
}
/** Why a report decision carries no verdict control. */
export function unjudgedWords(g: GateRead, base: string): string {
  if (g.kind === 'loading') return 'Reading the decision summary…'
  if (g.kind === 'read' && g.base !== base) return `No verdict can be recorded on this decision: the decision summary was computed against another base (${short(g.base)}).`
  return g.kind === 'read' && g.review.kind === 'list'
    ? 'No verdict can be recorded on this decision yet: no single decision of the summary the merge gate reads states the same change.'
    : 'No verdict can be recorded on this decision: the list of decisions the merge gate reads is not available.'
}
/** The verdict on record, and the head it was given at: its digest covers the sentence and the paths, not the content. */
export function recordedWords(i: RDecision, head: string): string | null {
  if (i.review === 'to_review') return null
  const at = i.reviewedHead === undefined ? 'at an unknown head' : i.reviewedHead === head ? 'at this head' : `at another head (${short(i.reviewedHead)})`
  const why = i.review === 'rejected' ? `: ${(i.reason ?? 'no reason recorded').replace(/\.$/, '')}` : ''
  const since = i.reviewedHead === head ? '' : i.review === 'rejected' ? '. The files may have changed since' : ': the files may have changed since'
  return `You ${i.review === 'accepted' ? 'accepted' : 'refused'} this decision ${at}${why}${since}${i.review === 'accepted' || since ? '.' : ''}`
}
/** Why Merge is off on the page, `null` when it is on: the head read must be the head listed, then what the old list asks. */
export function mergeHereOff(l: Listed, head: string): string | null {
  if (!l) return 'This pull request is not in the current list or scope: it cannot be merged from here.'
  if (l.pr.state !== 'open') return `This pull request is ${l.pr.state}.`
  if (l.pr.head !== head) return 'The head moved since this report was read: read it again before merging.'
  return mergeOff(l.pr, l.old)
}
/** What to know before the merge, said next to the button; `null` when there is nothing. */
export function unsettledLine(g: GateRead): string | null {
  if (g.kind === 'off') return 'No decision check is offered here: the merge runs without one.'
  const held = g.kind === 'read' ? heldOf(g.review.stale).length : 0
  const refused = held ? `${heldWords(held)} Take it back, or judge the decision that now has its name.` : ''
  if (g.kind !== 'read' || g.review.kind !== 'list') return [refused, 'The decisions are not read here. The server reads the summary itself when you merge.'].filter(Boolean).join(' ')
  const { total, toReview: n } = decisionCounts(g.review.items)
  const broken = violated(g)
  if (total === 0 && broken.length === 0 && !held) return 'No decision to judge is listed here. The merge does not wait for one.'
  const said = [
    refused,
    broken.length > 0 && `${broken.length === 1 ? 'Rule' : 'Rules'} violated: ${broken.join(', ')}. The merge is refused, then asks for a written reason.`,
    n > 0 && `${count(n, 'decision')} ${n === 1 ? 'has' : 'have'} no verdict. The merge does not wait for ${n === 1 ? 'it' : 'them'}.`,
  ].filter(Boolean)
  return said.length ? said.join(' ') : null
}
