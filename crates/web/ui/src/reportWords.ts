// Review wording (C.3, RC-R1, RC-R5, RC-R7): pure look-ups; no claim of coverage or safety.
import { registerOf, type RegisterMark } from './registers.ts'

export type Limit = { code: string; text: string; analyzer?: string }
export type Support = { kind: string; scope: string }

/** "1 untouched callers" read "1 untouched caller": counts are pluralized here, not in the analyzer text. */
export const singular = (t: string): string => t.replace(/\b1 (untouched )?(caller|test)s\b/g, '1 $1$2')

/** The report status in words (RC-R1). */
export function statusWords(status: string, limits: Limit[] = []): string {
  if (status === 'complete') return 'All analyzers ran'
  const why = limits.map((l) => l.text).join('; ')
  if (status === 'partial') return `Partial: ${why || 'no reason given'}`
  if (status === 'unavailable') return `Unavailable: ${why || 'no reason given'}`
  return `Unknown status: ${status}`
}

const ROLES: Record<string, string> = { contradicts: 'contradicts', supports: 'supports', context: 'context', drift: 'drift' }
export const roleWord = (role: unknown): string => (typeof role === 'string' && Object.hasOwn(ROLES, role) ? ROLES[role] : 'unclassified')

/** Every qualification with its scope: "resolved: excerpt". */
export const qualWords = (s: Support[]): string[] => s.map((q) => `${q.kind}: ${q.scope}`)

/** The register of an evidence item: a resolved excerpt is never a fact (RC-R5); no qualification reads as unknown. */
export function evidenceMark(s: Support[]): RegisterMark | null {
  if (s.length === 0) return registerOf('unknown')
  const best = s.find((q) => q.kind === 'observed' || q.kind === 'executed') ?? s.find((q) => q.kind === 'declared' || q.kind === 'confirmed') ?? s.find((q) => q.kind === 'inferred')
  return best ? registerOf(best.kind) : s.some((q) => q.kind === 'resolved') ? null : registerOf('unknown')
}

export type VerdictId = 'accept' | 'refuse' | 'ask'
/** What each verdict would do (RC-R7, RC-R9); shown even where the control is not served. */
export const VERDICT_WORDS: Record<VerdictId, { label: string; consequence: string }> = {
  accept: { label: 'Accept this decision', consequence: 'Records your acceptance of exactly this decision at the review revision and head shown. It covers the evidence you opened and nothing else: not the other decisions, not the unexplained lines, not the merge.' },
  refuse: { label: 'Refuse this decision', consequence: 'Records a refusal with your one-line reason. It stays owed across new heads until you accept the decision that replaces it or acknowledge its withdrawal.' },
  ask: { label: 'Ask for an explanation', consequence: 'Sends a question about this decision to the session that owns the pull request. It is not a verdict and unblocks nothing.' },
}

/** The collapsed "mechanical changes" line: counts as the report gives them, nothing inferred. */
export function mechanicalWords(a: { lines: { mechanical: number }; blocks: { mechanical: number } }): string {
  const [l, b] = [a.lines.mechanical, a.blocks.mechanical]
  return `${l} line${l === 1 ? '' : 's'} · ${b} block${b === 1 ? '' : 's'} classified mechanical`
}

/** One sentence a newcomer can read on hover: what each register means. */
export const REGISTER_HINT: Record<string, string> = {
  fact: 'A fact: seen in the code or in the report.',
  intent: 'An intention: said by a person or an agent, not checked.',
  reading: "Anvil's reading: an interpretation, check it yourself.",
  unknown: 'Nobody knows yet.',
}

/** One sentence a newcomer can read on hover: what a source does to the decision. */
export const ROLE_HINT: Record<string, string> = {
  contradicts: 'This source says the opposite of the decision: look at it first.',
  supports: 'This source backs the decision.',
  context: 'This source helps you understand the decision.',
  drift: 'This source changed after the decision was made.',
}

/** The report status in the list: what was read, never "complete" alone (RC-R1). */
export function readWords(status: string): string {
  const words: Record<string, string> = { complete: 'report read', partial: 'partial report', unavailable: 'no report' }
  return Object.hasOwn(words, status) ? words[status] : 'unknown status'
}

type Accounting = { lines: { total: number; cited: number; mechanical: number; uncited: number } }
/** The line under "Unexplained changes": `n` blocks listed as unexplained or partial. */
export function unexplainedWords(n: number, a: Accounting | null): string {
  if (n > 0) return `${n} block${n === 1 ? ' is' : 's are'} not fully explained by any decision`
  if (!a) return 'Unknown: the report carries no line accounting'
  const { total, cited, mechanical, uncited } = a.lines
  if (total === 0) return 'No changed line in this report'
  if (uncited > 0) return `${uncited} ${uncited === 1 ? 'line is' : 'lines are'} not cited; the report does not name their blocks`
  return mechanical > 0 ? `No unexplained line: ${cited} cited, ${mechanical} classified mechanical` : 'Every changed line is cited by a decision'
}

const SENT: Record<string, string> = {
  fragment: 'changed lines (those of cycle documents included, if there are any)', context_excerpt: 'lines around the changes',
  declared_rationale: 'commit messages and code comments', cycle_doc: 'other text of cycle documents', memory_note: 'memory notes',
}
/** What a model run would send, or did (contract ST-207 section 15, L-2 and L-3). */
export function runWords(i?: { run?: string; trigger?: string; sent?: string[]; cost?: { microusd: number } | 'unknown' }): string {
  if (!i) return 'No model was run for this report. A run starts only when you ask for it. It sends the changed lines not explained yet, those of cycle documents included, the lines around them, commit messages and code comments. Other text of cycle documents is extra context, sent only if you allowed it for this repository. Files are left out by name: their content is not searched for secrets. Deleting the request later keeps the quotes already stored in reports.'
  const sent = i.sent ? `Sent: ${i.sent.map((k) => (Object.hasOwn(SENT, k) ? SENT[k] : k)).join(', ')}.${i.sent.includes('cycle_doc') ? '' : ' No extra context from cycle documents.'}` : 'What was sent is not recorded.'
  const cost = typeof i.cost === 'object' ? `${i.cost.microusd / 1e6} USD` : 'unknown'
  return `A model was run at your request. ${sent} Cost: ${cost}. Deleting the request keeps the quotes already stored in reports.`
}
