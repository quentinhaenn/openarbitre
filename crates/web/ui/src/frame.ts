// Frame logic (ST-203 R-18..R-24): layers, layer memory, show in source, output info, provenance. Pure; bodies are T-13.
export { age } from './motion.ts'

export type Layer = 1 | 2 | 3 | 4
export type Range = { start: number; end: number }
export type Scroll = { layer: Layer; scroll: number }
export type SourceState = { layer: 4; at: Range; back: Scroll }

export const LAYERS: readonly { n: Layer; id: string; label: string }[] = []

export function layerOf(_x: unknown): Layer {
  throw new Error('TODO ST-203 T-13')
}
export function rememberLayer(_mem: ReadonlyMap<string, Layer>, _id: string, _layer: unknown): ReadonlyMap<string, Layer> {
  throw new Error('TODO ST-203 T-13')
}
export function openLayer(_mem: ReadonlyMap<string, Layer>, _id: string, _routeLayer: Layer | undefined): Layer {
  throw new Error('TODO ST-203 T-13')
}
/** `cur.back` is the way back already stored when the current layer is 4 (a second hop keeps it). */
export function showInSource(_cur: Scroll & { back?: Scroll }, _range: unknown): SourceState | undefined {
  throw new Error('TODO ST-203 T-13')
}
export function backFromSource(_state: SourceState): Scroll {
  throw new Error('TODO ST-203 T-13')
}

export type OutputInfo = { revision: string; age: string; stale: boolean; words: string; action?: { id: 'refresh'; label: 'Refresh' } }
export function outputInfo(_o: { rev?: string; ageSecs: number; currentRev?: string; superseded?: boolean }): OutputInfo {
  throw new Error('TODO ST-203 T-13')
}

export type Provenance = { raisedBy?: string; resultFrom?: string }
export function provenanceOf(_p: { raised?: { by: string; rev?: string; id?: string }; result?: { kind: string; rev?: string; head?: string } }): Provenance {
  throw new Error('TODO ST-203 T-13')
}
