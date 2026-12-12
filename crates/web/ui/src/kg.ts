// Knowledge v2 (ST-175): read model and inputs of `arbitre.kg.*`. No I/O here. SKELETON: bodies are filled by the coder.
import type { Obj } from './api.ts'
import type { EnvFilter, Scope } from './scope.ts'

const todo = (): never => {
  throw new Error('ST-175 skeleton')
}

export const CLASSES = ['Decision', 'Finding', 'Hypothesis', 'Convention', 'Concept', 'Question'] as const
export const NODE_MAX = 2000

export type KgNode = { id: string; cls: string; statement: string; environment?: string; project?: string; by?: string; polarity?: 'positive' | 'negative'; name?: string; withdrawn: boolean; freshness?: string }
export type KgScope = { mode: 'all' } | { mode: 'env' } | { mode: 'project'; project: string }
export type Page = { nodes: KgNode[]; next?: string }
export type Neighbour = { node: KgNode; hop: 1 | 2 | 3 }
export type Inspector = { node: KgNode; provenance: string; scope: string; freshness: string; mark: string }

/** One node of a `search`, `read`, `lineage` or `question.list` row; null without id or statement. */
export const toNode = (_o: Obj): KgNode | null => todo()
/** A `search` answer: its nodes and the token of the next page. */
export const toPage = (_d: Obj): Page => todo()
/** The next page appended to the nodes already listed (no id twice, order kept); `next` is the new token. */
export const mergePage = (_prev: KgNode[], _page: Page): Page => todo()
/** The `search` input: trimmed words, `project` only in project mode, `page` only when given. */
export const searchInput = (_words: string, _scope: KgScope, _page?: string): Obj => todo()
/** The scope mode the global filter implies: a chosen project, else everything. */
export const scopeOf = (_s: Scope): KgScope => todo()
/** Whether a node shows under a mode and the global environment filter; a node whose scope is not read yet shows. */
export const inScope = (_mode: KgScope, _env: EnvFilter, _n: KgNode): boolean => todo()
/** The class pills: All first, then each class with its count. */
export const classPills = (_nodes: KgNode[]): { cls: string; count: number }[] => todo()
export const byClass = (_nodes: KgNode[], _cls: string): KgNode[] => todo()
/** `Finding (-)`: the class with its polarity mark when it has one. */
export const classLabel = (_n: KgNode): string => todo()
/** The neighbours of a `read` answer: not the node itself, each id once at its nearest hop, nearest first then by id. */
export const neighbours = (_d: Obj): Neighbour[] => todo()
/** The inspector of a `read` answer; null without a node. */
export const inspect = (_d: Obj): Inspector | null => todo()
export const readInput = (_id: string, _hops?: number): Obj => todo()

export type NodeForm = { cls: string; statement: string; polarity: string; name: string; level: 'project' | 'environment'; project: string; environment: string; concerns: string[] }
/** The `node.add` input; null when it would be refused: blank or too long, a Finding with no concern, a Concept with no name, a project level with no project. */
export const addNodeInput = (_f: NodeForm): Obj | null => todo()
/** `link` / `unlink` input; null when an end or the relation is blank. */
export const linkInput = (_s: string, _rel: string, _o: string): Obj | null => todo()
/** The `supersede` input from the corrected statement; null when blank or too long. */
export const supersedeInput = (_id: string, _statement: string): Obj | null => todo()
/** `withdraw` / `restore` input. */
export const traceInput = (_id: string): Obj => todo()
/** The `question.answer` input; null when the decision is blank or too long. */
export const answerInput = (_id: string, _statement: string): Obj | null => todo()
/** The open questions of `question.list` (state `open` unless said). */
export const toQuestions = (_d: Obj): (KgNode & { state: string })[] => todo()
/** Ids a question raises and the decisions that answer it (`question.show`). */
export const toQuestionShow = (_d: Obj): { raises: string[]; answers: string[] } => todo()
