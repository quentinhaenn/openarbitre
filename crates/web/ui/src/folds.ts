// The long sections of a Review, folded and counted (ST-242 delivery 1, .ctdd/stories/ST-242/01_delivery1.md): pure.
import { visible, type Comparison, type Model, type Report } from './renderDecision.ts'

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

/** What a closed fold of observations names, the gravest first; only the routine kinds stay silent. */
export function observationWarnings(ids: string[], c?: Comparison): string[] {
  const known = new Map((c?.observations ?? []).map((o) => [o.id, o]))
  const obs = ids.flatMap((id) => known.get(id) ?? [])
  const count = (test: (o: Observation) => boolean, words: (n: number) => string) => {
    const n = obs.filter(test).length
    return n ? [words(n)] : []
  }
  const others = obs.filter((o) => !ROUTINE.includes(o.kind) && o.kind !== 'binary' && !NAMED.some(([k]) => k === o.kind))
  const lost = ids.length - obs.length
  return [
    ...count((o) => !NAMED.some(([k]) => k === o.kind) && o.evidence.some((e) => e.role === 'contradicts'), (n) => `${n} contradicted by a source`),
    ...NAMED.flatMap(([kind, words]) => count((o) => o.kind === kind, words)),
    ...count((o) => o.kind === 'callers' && o.evidence.filter((e) => !TEST_PATH.test(e.path)).length >= WIDE, (n) => `${plural(n, 'changed item')} used in ${WIDE} places or more`),
    ...count((o) => o.kind === 'binary', (n) => `${plural(n, 'binary file')}, content not shown`),
    ...(others.length ? [`${plural(others.length, 'other')} to look at: ${[...new Set(others.map((o) => visible(o.kind)))].join(', ')}`] : []),
    ...(lost ? [`${lost} not in the comparison`] : []),
  ]
}

/** The share of changed lines in no decision, rounded down; nothing at zero. */
export function unexplainedWarning(a: Model['accounting']): string | null {
  if (!a) return 'Lines not counted: the report carries no line accounting'
  const { total, uncited } = a.lines
  if (!uncited) return null
  const share = Math.floor((uncited * 100) / total)
  return `${share < 1 ? 'Less than 1%' : `${share}%`} of the changed lines are in no decision`
}

export type Reading = { at: 'before'; words: string } | { at: 'decision'; id: string } | { at: 'past' } | null
/** What the running head may name: a decision only once one is read. */
export function reading(cur: string | null, decisions: { id: string }[]): Reading {
  if (!decisions.length) return null
  if (cur === 'past') return { at: 'past' }
  if (cur && decisions.some((d) => d.id === cur)) return { at: 'decision', id: cur }
  return { at: 'before', words: `${plural(decisions.length, 'decision')} below` }
}
