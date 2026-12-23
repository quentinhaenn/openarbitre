// What a Review counts, folds, ranks and warns about (ST-242, .ctdd/stories/ST-242/01_delivery2.md): pure.
import { baseWords, linkDecisions, verdictsRow, type GateRead, type LedgerRow } from './gateReads.ts'
import { visible, type Comparison, type Model, type Report } from './renderDecision.ts'
import { staleBanner } from './review.ts'

type Quoted = NonNullable<Report['declared']>[number]
type Group<K> = K & { items: Quoted[] }
export type QuoteFolds = { compared: boolean; changed: Quoted[]; unchanged: Group<{ story: string }>[]; commits: Quoted[]; comments: Group<{ path: string }>[]; other: Quoted[] }

const plural = (n: number, w: string) => `${n} ${w}${n === 1 ? '' : 's'}`

export function groupBy<T>(xs: T[], key: (x: T) => string): [string, T[]][] {
  const by = new Map<string, T[]>()
  for (const x of xs) {
    const k = key(x)
    by.set(k, [...(by.get(k) ?? []), x])
  }
  return [...by]
}

/** Every quote in exactly one place; a story passage is changed when a new line falls inside it. */
export function quoteFolds(declared: Report['declared'], c?: Comparison): QuoteFolds {
  const xs = declared ?? []
  const of = (source: string) => xs.filter((x) => x.source === source)
  const touched = (x: Quoted) => !!x.range && !!c?.blocks.some((b) => b.path === x.path && b.fragments.some((f) => f.side === 'new' && f.line >= x.range!.start && f.line <= x.range!.end))
  const stories = of('cycle_doc')
  const story = (x: Quoted) => x.path?.match(/(?:^|\/)stories\/([^/]+)\//)?.[1] ?? x.path ?? x.ref.id
  return {
    compared: !!c,
    changed: stories.filter(touched),
    unchanged: groupBy(stories.filter((x) => !touched(x)), story).map(([s, items]) => ({ story: s, items })),
    commits: of('commit'),
    comments: groupBy(of('comment'), (x) => x.path ?? x.ref.id).map(([path, items]) => ({ path, items })),
    other: xs.filter((x) => !['cycle_doc', 'commit', 'comment'].includes(x.source)),
  }
}

export function storyWords(q: QuoteFolds): string {
  const [changed, rest] = [q.changed.length, q.unchanged.reduce((n, g) => n + g.items.length, 0)]
  if (!q.compared) return `${plural(changed + rest, 'passage')}, not compared with this change`
  return [changed && `${plural(changed, 'passage')} changed here`, rest && `${plural(rest, 'passage')} not changed here`].filter(Boolean).join(' · ')
}

export function quoteWords(q: QuoteFolds): string {
  const comments = q.comments.reduce((n, g) => n + g.items.length, 0)
  return [q.commits.length && plural(q.commits.length, 'commit message'), comments && plural(comments, 'code comment'), q.other.length && `${q.other.length} other`].filter(Boolean).join(' · ')
}

const ROUTINE = ['callers', 'tests', 'lockfile', 'generated', 'rename']
const TEST_PATH = /(^|\/)tests?\/|(^|[\/_])tests?\.rs$|\.test\.[jt]sx?$/
const WIDE = 10
type Observation = Comparison['observations'][number]
const NAMED: [kind: string, words: (n: number) => string][] = [
  ['test-removed', (n) => `${plural(n, 'test')} removed`],
  ['assertions-lowered', (n) => `${plural(n, 'test')} checking less`],
  ['rule-removed', (n) => `${plural(n, 'rule')} removed`],
  ['law-changed', (n) => `${plural(n, 'law')} changed`],
]
const named = (o: Observation) => NAMED.some(([k]) => k === o.kind)
const contradicts = (o: { evidence: { role: string }[] }) => o.evidence.some((e) => e.role === 'contradicts')
/** The places outside the tests that use what an observation of callers names. */
export const usesOf = (o: Observation): number => (o.kind === 'callers' ? o.evidence.filter((e) => !TEST_PATH.test(e.path)).length : 0)
const contradictedWords = (n: number) => `${n} contradicted by a source`
const binaryWords = (n: number) => `${plural(n, 'binary file')}, content not shown`

/** The observations of `ids`, sorted into what is warned about. */
function sorted(ids: string[], c?: Comparison) {
  const known = new Map((c?.observations ?? []).map((o) => [o.id, o]))
  const obs = ids.flatMap((id) => known.get(id) ?? [])
  return {
    obs,
    contradicted: obs.filter((o) => !named(o) && contradicts(o)),
    wide: obs.filter((o) => usesOf(o) >= WIDE),
    others: obs.filter((o) => !ROUTINE.includes(o.kind) && !named(o)),
    lost: ids.length - obs.length,
  }
}

/** What a closed fold of observations names, the gravest first; only the routine kinds stay silent. */
export function observationWarnings(ids: string[], c?: Comparison): string[] {
  const s = sorted(ids, c)
  const count = (n: number, words: (n: number) => string) => (n ? [words(n)] : [])
  const binary = s.others.filter((o) => o.kind === 'binary')
  const others = s.others.filter((o) => o.kind !== 'binary')
  return [
    ...count(s.contradicted.length, contradictedWords),
    ...NAMED.flatMap(([kind, words]) => count(s.obs.filter((o) => o.kind === kind).length, words)),
    ...count(s.wide.length, (n) => `${plural(n, 'changed item')} used in ${WIDE} places or more`),
    ...count(binary.length, binaryWords),
    ...(others.length ? [`${plural(others.length, 'other')} to look at: ${[...new Set(others.map((o) => visible(o.kind)))].join(', ')}`] : []),
    ...count(s.lost, (n) => `${n} not in the comparison`),
  ]
}

function share({ total, uncited }: { total: number; uncited: number }): string {
  const s = Math.floor((uncited * 100) / total)
  return s < 1 ? 'Less than 1%' : `${s}%`
}
const UNCOUNTED = 'Lines not counted: the report carries no line accounting'

/** The share of changed lines in no decision, rounded down; nothing at zero. */
export function unexplainedWarning(a: Model['accounting']): string | null {
  if (!a) return UNCOUNTED
  return a.lines.uncited ? `${share(a.lines)} of the changed lines are in no decision` : null
}

/** One line of "Risks and blockers": `at` names the rows it is about (decisions or observations), else `fold` the section. */
export type Risk = { id: string; words: string; names: string[]; at: string[]; fold?: string }

/** Every risk of a change, in the order of the accepted mock-up. */
export function risks(report: Report, comparison: Comparison | undefined, gate: GateRead, checks: LedgerRow): Risk[] {
  const out: Risk[] = []
  const add = (id: string, words: string, more: Partial<Risk> = {}) => out.push({ id, words, names: [], at: [], ...more })
  const available = report.status !== 'unavailable'
  const decisions = available ? report.decisions ?? [] : []
  const all = comparison?.observations ?? []
  const s = sorted(report.unaddressed ?? [], comparison)
  const texts = (os: Observation[]) => os.map((o) => visible(o.text))
  const ofObs = (os: Observation[]) => ({ names: texts(os), at: os.map((o) => o.id), fold: 'observations' })
  const limits = report.limits.filter((l) => l.code !== 'pr_body_unavailable')

  if (report.status !== 'complete') add('report', available ? 'This report is partial' : 'Anvil cannot say what changed', { names: [visible(report.reason ?? (limits.map((l) => l.text).join('; ') || 'No cause is given.'))], fold: 'report' })
  if (available && !report.analyzers?.length) add('no-analyzer', 'No analyzer ran on this change', { fold: 'report' })
  const items = gate.kind === 'read' && gate.review.kind === 'list' ? gate.review.items : null
  if (!items) add('decisions', 'The decisions the merge gate reads are not available', { names: [verdictsRow(gate, report.head).text], fold: 'other' })

  const lines = report.residuals?.fragments
  if (lines?.uncited) add('unexplained', `${share(lines)} of this change is in no decision`, { names: [`${lines.uncited} of ${lines.total} changed lines are in no decision.`], fold: 'unexplained' })
  else if (available && !lines) add('unexplained', UNCOUNTED, { fold: 'report' })

  const cited = (d: (typeof decisions)[number]) => all.filter((o) => d.observations?.includes(o.id))
  const against = decisions.filter((d) => [d, ...cited(d)].some(contradicts))
  const contra = against.length + s.contradicted.length
  if (contra) add('contradicted', contradictedWords(contra), { names: [...against.map((d) => visible(d.after.text)), ...texts(s.contradicted)], at: [...against, ...s.contradicted].map((x) => x.id), fold: 'observations' })

  const of = (kind: string) => all.filter((o) => o.kind === kind)
  const named = (id: string, kind: string) => { const os = of(kind); if (os.length) add(id, NAMED.find(([k]) => k === kind)![1](os.length), ofObs(os)) }
  named('law-changed', 'law-changed')
  named('rule-removed', 'rule-removed')
  const weakened = gate.kind === 'read' ? (gate.rules ?? []).filter((r) => r.state === 'weakened').map((r) => visible(r.name)) : []
  if (weakened.length) add('rule-weakened', `${plural(weakened.length, 'rule')} weakened`, { names: weakened, fold: 'merge' })
  const zones = gate.kind === 'read' ? gate.zonesLowered.map(visible) : []
  if (zones.length) add('zone-lowered', `${plural(zones.length, 'zone')} lowered`, { names: zones })

  for (const [kind, os] of groupBy(s.others, (o) => o.kind)) {
    add(`obs:${kind}`, kind === 'binary' ? binaryWords(os.length) : `${plural(os.length, `${visible(kind)} change`)} in no decision`, ofObs(os))
  }
  if (s.lost) add('obs:missing', `${s.lost} not in the comparison`, { fold: 'observations' })

  if (checks.state === 'unknown') add('no-check', /no check on this head/.test(checks.text) ? 'No check is reported on this head' : 'The checks of this head are not established', { names: [visible(checks.text)], fold: 'merge' })

  if (gate.kind === 'read') {
    const bare = (i: { coverage: string }) => i.coverage === 'uncovered' || i.coverage === 'unknown'
    const { byId, rest } = linkDecisions(report, gate)
    const none = gate.rules?.length === 0 // then no decision is covered
    const mine = decisions.filter((d) => none || (byId.has(d.id) && bare(byId.get(d.id)!)))
    const apart = none && decisions.length ? [] : rest.filter((i) => none || bare(i))
    const n = none ? decisions.length || (items?.length ?? 0) : (items ?? []).filter(bare).length
    if (!gate.rules) add('no-rule', 'The declared rules could not be read', { fold: 'merge' })
    else if (n) add('no-rule', n === 1 ? 'No rule covers 1 decision' : `No rule covers these ${n} decisions`, { names: [...mine.map((d) => visible(d.after.text)), ...apart.map((i) => visible(i.summary))], at: mine.map((d) => d.id), fold: apart.length ? 'other' : undefined })
    else if (!gate.rules.length) add('no-rule', 'No rule is declared', { fold: 'merge' })
    if (gate.baseRefused !== false) add('base-rules', gate.baseRefused ? 'The rules of the base are refused' : 'Whether the rules of the base were applied is unknown', { names: [baseWords(gate.baseRefused)], fold: 'merge' })
    const stale = staleBanner(gate.review.stale)
    if (stale) add('stale-review', visible(stale), { fold: 'other' })
  }

  const [removed, lowered] = [of('test-removed'), of('assertions-lowered')]
  if (removed.length + lowered.length) {
    const words = removed.length && lowered.length ? `${plural(removed.length, 'test')} removed, ${lowered.length} checking less` : removed.length ? NAMED[0][1](removed.length) : NAMED[1][1](lowered.length)
    add('tests', words, { ...ofObs([...removed, ...lowered]), names: [...texts([...removed, ...lowered]), 'Counted by name: a moved or renamed test looks the same.'] })
  }
  if (s.wide.length) add('wide', 'Widely used code in no decision', ofObs([...s.wide].sort((a, b) => usesOf(b) - usesOf(a))))

  const bare = decisions.filter((d) => !d.evidence.length)
  if (bare.length) add('no-source', `${plural(bare.length, 'decision')} without a source`, { names: bare.map((d) => visible(d.after.text)), at: bare.map((d) => d.id) })

  for (const [code, ls] of groupBy(limits, (l) => l.code)) add(`limit:${code}`, ls.map((l) => visible(l.text)).join(' · '), { fold: 'report' })
  return out
}

export type Ranked = { id: string; path: string; uses: number; risk: 'high' | 'medium' | 'low' | null; refused: boolean; contradicted: boolean }
const RANK = { high: 0, unknown: 1, medium: 2, low: 3 }
const SHOWN = 7

/** Refused or contradicted first, then the risk, the uses and the path; past seven, what is not grave is folded. */
export function rankDecisions(rows: Ranked[]): { listed: string[]; rest: string[]; highest: Ranked['risk'] } {
  const grave = (r: Ranked) => r.refused || r.contradicted
  const all = [...rows].sort((a, b) => Number(grave(b)) - Number(grave(a)) || RANK[a.risk ?? 'unknown'] - RANK[b.risk ?? 'unknown'] || b.uses - a.uses || (a.path < b.path ? -1 : a.path > b.path ? 1 : 0))
  const keep = (r: Ranked, i: number) => i < SHOWN || grave(r) || r.risk === 'high'
  const rest = all.filter((r, i) => !keep(r, i))
  return { listed: all.filter(keep).map((r) => r.id), rest: rest.map((r) => r.id), highest: rest[0]?.risk ?? null }
}
