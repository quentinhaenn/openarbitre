// Canonical dump of the inputs the page sends, and the scanner that lists the actions it names.
import type { Obj } from './api.ts'

export type Pair = { action: string; input: Obj }

/** Sorted-keys JSON, undefined keys dropped (as JSON.stringify does). */
const canon = (v: unknown): string => {
  if (Array.isArray(v)) return `[${v.map((x) => canon(x ?? null)).join(',')}]`
  if (v && typeof v === 'object') {
    const o = v as Obj
    const keys = Object.keys(o).filter((k) => o[k] !== undefined).sort()
    return `{${keys.map((k) => `${JSON.stringify(k)}:${canon(o[k])}`).join(',')}}`
  }
  return JSON.stringify(v) ?? 'null'
}

/** One line per distinct (action, input), sorted; the fixture `ui-inputs.json`. */
export function dumpPairs(pairs: Pair[]): string {
  const rows = new Map<string, { action: string; input: string }>()
  for (const p of pairs) rows.set(`${p.action}\n${canon(p.input)}`, { action: p.action, input: canon(p.input) })
  const sorted = [...rows.values()].sort((a, b) => (a.action < b.action ? -1 : a.action > b.action ? 1 : a.input < b.input ? -1 : a.input > b.input ? 1 : 0))
  return `[${sorted.map((r) => `{"action":${JSON.stringify(r.action)},"input":${r.input}}`).join(',')}]\n`
}

const CALL = /\b(?:read|post|pilot|useRead|run|setting|runInWindow|readSetting)\(\s*'([a-z][\w-]*(?:\.[\w-]+)+)'/g

/** Sorted unique dotted action names passed as a single-quoted first argument. */
export function scanActions(source: string): string[] {
  return [...new Set([...source.matchAll(CALL)].map((m) => m[1]))].sort()
}
