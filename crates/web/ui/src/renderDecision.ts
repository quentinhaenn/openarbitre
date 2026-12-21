// What to draw from what B's report gives (C.3, RC-R13, RC-R15): pure; draws nothing without data, invents nothing.
import { evidenceMark, qualWords, roleWord, singular, statusWords, VERDICT_WORDS, type Limit, type Support, type VerdictId } from './reportWords.ts'
import type { Register } from './registers.ts'
import { registerOf } from './registers.ts'

type Stmt = { text: string; basis: string; support?: Support[]; source?: { type: string; id: string; revision: string } }
type Evid = { kind: string; ref: { revision: string }; path: string; side: string; range: { start: number; end: number }; symbol?: string; role: string; claim: string; support: Support[] }
type Guar = { kind: string; id: string; source_revision: string; result: string; scope: string }
type Dec = {
  id: string; category: string; importance: string; before: Stmt; after: Stmt; rationale: Stmt | 'unknown'; risks: Stmt[]; questions: string[]
  fragments: string[]; observations: string[]; evidence: Evid[]; guarantees: Guar[]; review: { state: string }
}
export type Report = {
  repo: string; pr: number; head: string; base: { resolved: string; requested_ref?: string }; profile: string; status: string; reason?: string
  decisions?: Dec[]; attributions?: { fragments: Record<string, string[]> }; block_states?: Record<string, string>
  residuals?: { fragments: { total: number; cited: number; mechanical: number; uncited: number }; blocks: { explained: number; partial: number; unexplained: number; mechanical: number } }
  unaddressed: string[]; withdrawn: { id: string; last_state: string; reason: string; successors: string[]; outstanding_rejection?: { actor: string; at: string; reason: string } }[]
  analyzers?: { name: string }[]; limits: Limit[]; interpretation?: { run: string; trigger: string; cost: { input_tokens: number; output_tokens: number } }
}
type Frag = { id: string; line: number; side: string }
export type Comparison = {
  head?: string; base?: { resolved?: string }
  blocks: { occurrence: string; path: string; old_path?: string; fragments: Frag[]; old?: { start: number; end: number }; new?: { start: number; end: number } }[]
  observations: { id: string; analyzer: string; kind: string; text: string; evidence: Evid[] }[]
}

export type StmtView = { register: Register; word: string; rune: string; text: string; by?: string; quals: string[] }
export type EvView = { key: string; role: string; roleWord: string; claim: string; path: string; side: string; range: { start: number; end: number }; revision: string; quals: string[]; mark: ReturnType<typeof evidenceMark> }
export type GuarView = { kind: 'L' | 'T' | 'I' | 'P' | undefined; result: string; words: string }
export type DecView = {
  id: string; index: number; of: number; category: string; headline: string; importance: string
  before: StmtView | null; after: StmtView | null; rationale: StmtView; risks: StmtView[]; questions: StmtView[]
  evidence: EvView[]; guarantees: GuarView[]; counts: { excerpts: number; contradicts: number; checks: number }
  review: string; reviewWords: string
}
export type UnxView = { key: string; path: string | null; state: string; lines: { side: string; line: number }[] }
export type Model = {
  repo: string; pr: number; head: string; base: string; profile: string; status: string; statusWords: string
  decisions: DecView[] | null; noDecisions: boolean
  accounting: { lines: { total: number; cited: number; mechanical: number; uncited: number }; blocks: { explained: number; partial: number; unexplained: number; mechanical: number } } | null
  unexplained: UnxView[]; unaddressed: { id: string; text: string; evidence: EvView[] }[]
  withdrawn: { id: string; lastState: string; reason: string; owed: { actor: string; at: string; reason: string } | null }[]
  owed: { id: string; at: string; reason: string }[]
  limits: Limit[]; reviewFieldsUnavailable: boolean; noAnalyzers: boolean
  alert: { decision: DecView; evidence: EvView; text: string; where: string } | null
  ledger: { label: string; state: 'unknown' | 'need' | 'pass'; text: string }[]
  verdicts: { id: VerdictId; label: string; consequence: string; enabled: false; reason: string }[]
}

const NO_ACTIONS = (live: boolean) => (live ? 'The report carries no allowed_actions yet (B.3): a verdict cannot be recorded here.' : 'Sample data: a verdict cannot be recorded here.')
const GKIND: Record<string, 'L' | 'T' | 'I' | 'P'> = { law: 'L', test: 'T', invariant: 'I', proof: 'P' }
const IMPORTANCE = ['high', 'normal', 'low']

const stmt = (s: Stmt, by?: string): StmtView => ({ ...registerOf(s.basis), text: singular(s.text), by, quals: qualWords(s.support ?? []) })
const ev = (e: Evid, i: number): EvView => ({ key: `${e.path}:${e.side}:${e.range.start}-${e.range.end}:${i}`, role: e.role, roleWord: roleWord(e.role), claim: singular(e.claim), path: e.path, side: e.side, range: e.range, revision: e.ref.revision, quals: qualWords(e.support), mark: evidenceMark(e.support) })
const ROLE_ORDER: Record<string, number> = { contradicts: 0, supports: 1 }
const sortEv = (xs: Evid[]): EvView[] => xs.map(ev).map((e, i) => ({ e, i })).sort((a, b) => (ROLE_ORDER[a.e.role] ?? 2) - (ROLE_ORDER[b.e.role] ?? 2) || a.i - b.i).map((x) => x.e)

function guar(g: Guar): GuarView {
  const result = g.result.replaceAll('_', ' ')
  return { kind: GKIND[g.kind], result: g.result, words: `${g.kind} ${g.id}: ${result}. Scope: ${g.scope}.` }
}

function decision(d: Dec, index: number, of: number): DecView {
  const evidence = sortEv(d.evidence)
  const stale = d.review.state === 'stale'
  return {
    id: d.id, index, of, category: d.category, headline: singular(d.after.text) || d.id, importance: d.importance,
    before: d.before.text ? stmt(d.before) : null, after: d.after.text ? stmt(d.after) : null,
    rationale: d.rationale === 'unknown' ? { ...registerOf('unknown'), text: 'No rationale is known for this decision.', quals: [] } : stmt(d.rationale, d.rationale.source ? `${d.rationale.source.id}` : undefined),
    risks: d.risks.map((r) => stmt(r)), questions: d.questions.map((q) => ({ ...registerOf('unknown'), text: q, quals: [] })),
    evidence, guarantees: d.guarantees.map(guar),
    counts: { excerpts: evidence.length, contradicts: evidence.filter((e) => e.role === 'contradicts').length, checks: d.guarantees.length },
    review: d.review.state,
    reviewWords: stale ? 'Your review is stale. The revision changed and a comparison is unavailable.' : d.review.state === 'to_review' ? 'Your verdict is unavailable for this revision.' : d.review.state,
  }
}

export function buildModel(r: Report, c?: Comparison, opt: { live?: boolean } = {}): Model {
  const live = opt.live === true
  const available = r.status !== 'unavailable'
  const limits = r.limits.filter((l) => l.code !== 'review_fields_unavailable')
  const sorted = available ? [...(r.decisions ?? [])].sort((a, b) => IMPORTANCE.indexOf(a.importance) - IMPORTANCE.indexOf(b.importance)) : null
  const decisions = sorted && sorted.map((d, i) => decision(d, i + 1, sorted.length))
  const cited = new Set(Object.keys(r.attributions?.fragments ?? {}))
  const blocks = new Map((c?.blocks ?? []).map((b) => [b.occurrence, b]))
  const unexplained: UnxView[] = !available ? [] : Object.entries(r.block_states ?? {}).filter(([, s]) => s === 'unexplained' || s === 'partial').map(([key, state]) => {
    const b = blocks.get(key)
    return { key, path: b?.path ?? null, state, lines: (b?.fragments ?? []).filter((f) => !cited.has(f.id)).map((f) => ({ side: f.side, line: f.line })) }
  })
  const obs = new Map((c?.observations ?? []).map((o) => [o.id, o]))
  const unaddressed = (r.unaddressed ?? []).map((id) => ({ id, text: singular(obs.get(id)?.text ?? id), evidence: sortEv(obs.get(id)?.evidence ?? []) }))
  const withdrawn = (r.withdrawn ?? []).map((w) => ({ id: w.id, lastState: w.last_state, reason: w.reason, owed: w.outstanding_rejection ?? null }))
  const n = decisions?.length ?? 0
  const contra = decisions?.flatMap((d) => d.evidence.filter((e) => e.role === 'contradicts').map((e) => ({ d, e }))) ?? []
  const alert = contra.length
    ? { text: `Evidence contradicts decision ${contra[0].d.index}: ${contra[0].e.claim}.`, decision: contra[0].d, evidence: contra[0].e, where: `${contra[0].e.path} l.${contra[0].e.range.start}–${contra[0].e.range.end}` }
    : null
  const unknown = { state: 'unknown' as const }
  return {
    repo: r.repo, pr: r.pr, head: r.head, base: r.base.resolved, profile: r.profile, status: r.status, statusWords: available && (r.analyzers ?? []).length === 0 ? 'No analyzer has run for this change yet' : statusWords(r.status, limits),
    decisions, noDecisions: available && n === 0,
    accounting: available && r.residuals ? { lines: r.residuals.fragments, blocks: r.residuals.blocks } : null,
    unexplained, unaddressed, withdrawn,
    owed: withdrawn.flatMap((w) => (w.owed ? [{ id: w.id, at: w.owed.at, reason: w.owed.reason }] : [])),
    limits, reviewFieldsUnavailable: r.limits.some((l) => l.code === 'review_fields_unavailable'), noAnalyzers: available && (r.analyzers ?? []).length === 0, alert,
    ledger: [
      { label: 'Checks', ...unknown, text: 'This report does not include CI results.' },
      { label: 'Merge', ...unknown, text: 'This report contains no merge authorisation.' },
      { label: 'Review', ...unknown, text: available ? `${n} decision${n === 1 ? '' : 's'} to review: review state is not read yet` : 'No decision to review: the report is unavailable' },
    ],
    verdicts: n ? (['accept', 'refuse', 'ask'] as const).map((id) => ({ id, ...VERDICT_WORDS[id], enabled: false as const, reason: NO_ACTIONS(live) })) : [],
  }
}
