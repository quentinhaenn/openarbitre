import type { Comparison } from './renderDecision.ts'

// Excerpts (C.3, RC-R6): a window of file lines around a cited range, with context that can grow by five lines.
export type Kind = 'add' | 'del' | 'ctx'
export type Window = { side: string; path: string; start: number; end: number; lines: [number, string, Kind][] }
export type Row = { n: number; text: string; kind: Kind; hit: boolean }
export type Excerpt = { side: string; path: string; range: { start: number; end: number }; rows: Row[]; canUp: boolean; canDown: boolean }

const STEP = 5
const rowsOf = (w: Window, from: number, to: number, r: { start: number; end: number }): Row[] =>
  w.lines.filter(([n]) => n >= from && n <= to).map(([n, text, kind]) => ({ n, text, kind, hit: n >= r.start && n <= r.end }))
const make = (w: Window, r: { start: number; end: number }, from: number, to: number): Excerpt => ({ side: w.side, path: w.path, range: r, rows: rowsOf(w, from, to, r), canUp: from > w.start, canDown: to < w.end })

/** The excerpt of `range` with `context` lines each side, clamped to its window; null when no window holds the range. */
export function pick(ws: Window[], side: string, path: string, range: { start: number; end: number }, context: number): Excerpt | null {
  const w = ws.find((x) => x.side === side && x.path === path && x.start <= range.start && x.end >= range.end)
  return w ? make(w, range, Math.max(w.start, range.start - context), Math.min(w.end, range.end + context)) : null
}

/** Five more lines above or below. */
export function expand(x: Excerpt, w: Window, dir: 'up' | 'down'): Excerpt {
  const first = x.rows[0].n
  const last = x.rows.at(-1)!.n
  return make(w, x.range, dir === 'up' ? Math.max(w.start, first - STEP) : first, dir === 'down' ? Math.min(w.end, last + STEP) : last)
}

/** The window an excerpt was cut from. */
export const windowOf = (ws: Window[], x: Excerpt): Window => ws.find((w) => w.side === x.side && w.path === x.path && w.start <= x.range.start && w.end >= x.range.end)!

/** Windows grouped by path in first-seen order, before side first: the fixture's own text of a full diff. */
export function byPath(ws: Window[]): { path: string; windows: Window[] }[] {
  const out: { path: string; windows: Window[] }[] = []
  for (const w of ws) (out.find((o) => o.path === w.path) ?? out[out.push({ path: w.path, windows: [] }) - 1]).windows.push(w)
  for (const o of out) o.windows.sort((a, b) => Number(b.side === 'old') - Number(a.side === 'old') || a.start - b.start)
  return out
}

/** Pair only ranges from the same comparison block. Take context from one side. */
export function hunks(path: string, windows: Window[], blocks: Comparison['blocks']) {
  const seen = new Set<string>()
  const groups: Row[][] = []
  for (const block of blocks) {
    if (block.path !== path) continue
    const before = block.old && pick(windows, 'old', path, block.old, 1)
    const after = block.new && pick(windows, 'new', path, block.new, 1)
    const context = after ?? before
    if (!context) continue
    const edge = (n: number) => context.rows.filter(r => r.n === n && r.kind === 'ctx' && !seen.has(context.side + n))
    const rows = [
      ...edge(context.range.start - 1),
      ...(before?.rows.filter(r => r.hit && r.kind === 'del') ?? []),
      ...(after?.rows.filter(r => r.hit && r.kind === 'add') ?? []),
      ...edge(context.range.end + 1),
    ]
    if (!rows.some(r => r.hit)) continue
    for (const r of rows) if (!r.hit) seen.add(context.side + r.n)
    groups.push(rows)
  }
  return groups
}
