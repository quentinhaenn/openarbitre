// Frame logic (ST-203 R-18..R-24): layers, layer memory, show in source, output info, provenance. Pure.
import { age } from './motion.ts'
export { age }

export type Layer = 1 | 2 | 3 | 4
export type Range = { start: number; end: number }
export type Scroll = { layer: Layer; scroll: number }
export type SourceState = { layer: 4; at: Range; back: Scroll }

export const LAYERS: readonly { n: Layer; id: string; label: string }[] = [
  { n: 1, id: 'gist', label: 'Gist' },
  { n: 2, id: 'behaviour', label: 'Behaviour' },
  { n: 3, id: 'grounds', label: 'Grounds' },
  { n: 4, id: 'source', label: 'Source' },
]

export const layerOf = (x: unknown): Layer => (x === 1 || x === 2 || x === 3 || x === 4 ? x : 1)
export function rememberLayer(mem: ReadonlyMap<string, Layer>, id: string, layer: unknown): ReadonlyMap<string, Layer> {
  return typeof id === 'string' && id ? new Map(mem).set(id, layerOf(layer)) : mem
}
export const openLayer = (mem: ReadonlyMap<string, Layer>, id: string, routeLayer: Layer | undefined): Layer => routeLayer ?? mem.get(id) ?? 1

const validRange = (r: unknown): r is Range => {
  const { start, end } = (r ?? {}) as Partial<Range>
  return Number.isInteger(start) && Number.isInteger(end) && start! >= 1 && end! >= start!
}
/** `cur.back` is the way back already stored when the current layer is 4 (a second hop keeps it). */
export function showInSource(cur: Scroll & { back?: Scroll }, range: unknown): SourceState | undefined {
  if (!validRange(range)) return undefined
  return { layer: 4, at: range, back: cur.layer === 4 && cur.back ? cur.back : { layer: cur.layer, scroll: cur.scroll } }
}
export const backFromSource = (state: SourceState): Scroll => state.back

export type OutputInfo = { revision: string; age: string; stale: boolean; words: string; action?: { id: 'refresh'; label: 'Refresh' } }
/** Stale only when the engine says so: superseded, or a different current revision. */
export function outputInfo(o: { rev?: string; ageSecs: number; currentRev?: string; superseded?: boolean }): OutputInfo {
  const revision = o.rev || 'unknown'
  const when = age(o.ageSecs)
  const behind = o.currentRev !== undefined && o.currentRev !== o.rev
  const stale = !!o.superseded || behind
  const rev = o.rev ? `rev ${o.rev}` : 'revision unknown'
  const words = stale ? [o.superseded ? 'superseded' : 'stale', rev, when, ...(!o.superseded && behind ? [`current is ${o.currentRev}`] : [])].join(' · ') : `${rev} · ${when}`
  return { revision, age: when, stale, words, ...(stale && { action: { id: 'refresh', label: 'Refresh' } as const }) }
}

export type Provenance = { raisedBy?: string; resultFrom?: string }
export function provenanceOf(p: { raised?: { by: string; rev?: string; id?: string }; result?: { kind: string; rev?: string; head?: string } }): Provenance {
  const { raised: r, result: x } = p
  return {
    ...(r && { raisedBy: ['Raised by ' + r.by, r.rev ?? r.id].filter(Boolean).join(' · ') }),
    ...(x && { resultFrom: `Result from ${x.kind.replaceAll('_', ' ')}${x.rev ? ` · ${x.rev}` : ''}${x.head ? `${x.rev ? ' on' : ' ·'} head ${x.head}` : ''}` }),
  }
}
