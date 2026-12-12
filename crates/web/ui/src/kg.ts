// Knowledge v2 (ST-175): read model and inputs of `arbitre.kg.*`. No I/O here.
import { list, str, strings, type Obj } from './api.ts'
import type { EnvFilter, Scope } from './scope.ts'

export const CLASSES = ['decision', 'finding', 'hypothesis', 'convention', 'concept', 'question'] as const
export const NODE_MAX = 2000

export type KgNode = { id: string; cls: string; statement: string; environment?: string; project?: string; by?: string; polarity?: 'positive' | 'negative'; name?: string; withdrawn: boolean; freshness?: string }
export type KgScope = { mode: 'all' } | { mode: 'env' } | { mode: 'project'; project: string }
export type Page = { nodes: KgNode[]; next?: string }
export type Neighbour = { node: KgNode; hop: 1 | 2 | 3 }
export type Inspector = { node: KgNode; provenance: string; scope: string; freshness: string; mark: string }

/** One node of a `search`, `read`, `lineage` or `question.list` row; null without id or statement. */
export const toNode = (o: Obj): KgNode | null => {
  const id = str(o, 'id')
  const statement = str(o, 'statement')
  if (!id || statement === undefined) return null
  const pol = str(o, 'polarity')
  return { id, cls: str(o, 'class') ?? '', statement, environment: str(o, 'environment'), project: str(o, 'project'), by: str(o, 'by'), polarity: pol === 'positive' || pol === 'negative' ? pol : undefined, name: str(o, 'name'), withdrawn: o.withdrawn === true, freshness: str(o, 'freshness') }
}
const nodesOf = (d: Obj, k: string): KgNode[] =>
  list(d, k).flatMap((o) => {
    const n = toNode(o)
    return n ? [n] : []
  })
/** A `search` answer: its nodes and the token of the next page. */
export const toPage = (d: Obj): Page => ({ nodes: nodesOf(d, 'results'), next: str(d, 'next') })
/** The next page appended to the nodes already listed (no id twice, order kept); `next` is the new token. */
export const mergePage = (prev: KgNode[], page: Page): Page => {
  const seen = new Set(prev.map((n) => n.id))
  return { nodes: [...prev, ...page.nodes.filter((n) => !seen.has(n.id))], next: page.next }
}
/** The `search` input: trimmed words, `project` only in project mode, `page` only when given. */
export const searchInput = (words: string, scope: KgScope, page?: string): Obj => ({ words: words.trim(), ...(scope.mode === 'project' ? { project: scope.project } : {}), ...(page ? { page } : {}) })
/** The scope mode the global filter implies: a chosen project, else everything. */
export const scopeOf = (s: Scope): KgScope => (s.project ? { mode: 'project', project: s.project } : { mode: 'all' })
/** Whether a node shows under a mode and the global environment filter; a node whose scope is not read yet shows. */
export const inScope = (mode: KgScope, env: EnvFilter, n: KgNode): boolean => {
  if (n.environment === undefined) return true
  if (env !== 'all' && n.environment !== env) return false
  if (mode.mode === 'env') return !n.project
  if (mode.mode === 'project') return !n.project || n.project === mode.project
  return true
}
/** The class pills: All first, then each class with its count. */
export const classPills = (nodes: KgNode[]): { cls: string; count: number }[] => [{ cls: 'All', count: nodes.length }, ...CLASSES.map((cls) => ({ cls, count: nodes.filter((n) => n.cls === cls).length }))]
export const byClass = (nodes: KgNode[], cls: string): KgNode[] => (cls === 'All' ? nodes : nodes.filter((n) => n.cls === cls))
/** Display text of a class name (the wire name is lowercase). */
export const clsText = (c: string): string => c.charAt(0).toUpperCase() + c.slice(1)
/** `Finding (-)`: the class label with its polarity mark when it has one. */
export const classLabel = (n: KgNode): string => (n.polarity ? `${clsText(n.cls)} (${n.polarity === 'negative' ? '-' : '+'})` : clsText(n.cls))
/** The neighbours of a `read` answer: not the node itself, each id once at its nearest hop, nearest first then by id. */
export const neighbours = (d: Obj): Neighbour[] => {
  const self = str(d, 'id')
  const best = new Map<string, Neighbour>()
  for (const o of list(d, 'neighbours')) {
    const node = toNode(o)
    const hop = Number(/^hop([123])$/.exec(str(o, 'reason') ?? '')?.[1])
    if (!node || !hop || node.id === self) continue
    const cur = best.get(node.id)
    if (!cur || hop < cur.hop) best.set(node.id, { node, hop: hop as 1 | 2 | 3 })
  }
  return [...best.values()].sort((a, b) => a.hop - b.hop || a.node.id.localeCompare(b.node.id))
}
/** The inspector of a `read` answer; null without a node. */
export const inspect = (d: Obj): Inspector | null => {
  const node = toNode(d)
  if (!node) return null
  const by = node.by ?? ''
  const provenance = by === 'pilot' ? 'you' : by.startsWith('agent:') ? `agent ${by.slice(6)}` : by || 'unknown'
  return { node, provenance, scope: `${node.environment ?? 'unknown'} / ${node.project ?? 'environment'}`, freshness: node.withdrawn ? 'withdrawn' : (node.freshness ?? 'fresh'), mark: node.cls }
}
export const readInput = (id: string, hops = 1): Obj => ({ id, hops: Math.min(3, Math.max(0, hops)) })

export type NodeForm = { cls: string; statement: string; polarity: string; name: string; level: 'project' | 'environment'; project: string; environment: string; concerns: string[] }
const okText = (t: string) => t.trim() !== '' && t.trim().length <= NODE_MAX
/** The `node.add` input; null when it would be refused: blank or too long, a Finding with no concern, a Concept with no name, a project level with no project. */
export const addNodeInput = (f: NodeForm): Obj | null => {
  const concerns = f.concerns.map((c) => c.trim()).filter(Boolean)
  if (!okText(f.statement) || (f.cls === 'finding' && !concerns.length) || (f.cls === 'concept' && !f.name.trim())) return null
  if (f.level === 'project' && !f.project) return null
  return {
    class: f.cls,
    statement: f.statement.trim(),
    ...(f.cls === 'finding' ? { polarity: f.polarity === 'negative' ? 'negative' : 'positive' } : {}),
    ...(f.cls === 'concept' ? { name: f.name.trim() } : {}),
    ...(f.level === 'project' ? { project: f.project } : { environment: f.environment }),
    ...(concerns.length ? { links: concerns.map((c) => `concerns:${c}`) } : {}),
  }
}
/** `link` / `unlink` input; null when an end or the relation is blank. */
export const linkInput = (s: string, rel: string, o: string): Obj | null => (s.trim() && rel.trim() && o.trim() ? { s: s.trim(), rel: rel.trim(), o: o.trim() } : null)
/** The `supersede` input from the corrected statement; null when blank or too long. */
export const supersedeInput = (id: string, statement: string): Obj | null => (okText(statement) ? { id, statement: statement.trim() } : null)
/** `withdraw` / `restore` input. */
export const traceInput = (id: string): Obj => ({ id })
/** The `question.answer` input; null when the decision is blank or too long. */
export const answerInput = (id: string, statement: string): Obj | null => supersedeInput(id, statement)
/** The open questions of `question.list` (state `open` unless said). */
export const toQuestions = (d: Obj): (KgNode & { state: string })[] =>
  list(d, 'questions').flatMap((o) => {
    const n = toNode(o)
    return n ? [{ ...n, state: str(o, 'state') ?? 'open' }] : []
  })
/** Ids a question raises and the decisions that answer it (`question.show`). */
export const toQuestionShow = (d: Obj): { raises: string[]; answers: string[] } => ({ raises: strings(d, 'raises'), answers: strings(d, 'answers') })
/** The nodes of `lineage` with why each is there (`ancestor`, `question`, `motive`). */
export const lineageOf = (d: Obj): { node: KgNode; reason: string }[] =>
  list(d, 'nodes').flatMap((o) => {
    const node = toNode(o)
    return node ? [{ node, reason: str(o, 'reason') ?? '' }] : []
  })
