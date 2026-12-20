// Hallmarks (ST-203 R-06..R-09): the seal of a verdict; only pass and passed are struck.
export type Kind = 'L' | 'T' | 'I' | 'P'
export type Shape = 'struck' | 'unstruck' | 'broken' | 'tarnished'
export type Rim = 'bronze' | 'error' | 'ink'
export type Hallmark = { kind?: Kind; shape: Shape; word: string; rim: Rim; struck: boolean }

type Row = Omit<Hallmark, 'kind'>
/** Anything unrecognised never looks like success. */
const FALLBACK: Row = { shape: 'unstruck', word: 'unknown', rim: 'ink', struck: false }
const row = (shape: Shape, word: string, rim: Rim, struck = false): Row => ({ shape, word, rim, struck })
const TABLE: Readonly<Record<string, Row>> = Object.freeze({
  pass: row('struck', 'pass', 'bronze', true),
  passed: row('struck', 'passed', 'bronze', true),
  fail: row('broken', 'fail', 'error'),
  failed: row('broken', 'failed', 'error'),
  violated: row('broken', 'violated', 'error'),
  vacuous: row('unstruck', 'vacuous', 'ink'),
  none: row('unstruck', 'none', 'ink'),
  not_run: row('unstruck', 'not run', 'ink'),
  missing: row('unstruck', 'missing', 'ink'),
  unknown: FALLBACK,
  stale: row('tarnished', 'stale', 'ink'),
  drift: row('tarnished', 'drift', 'ink'),
})

export function hallmarkOf(kind: unknown, result: unknown): Hallmark {
  const r = typeof result === 'string' && Object.hasOwn(TABLE, result) ? TABLE[result] : FALLBACK
  return kind === 'L' || kind === 'T' || kind === 'I' || kind === 'P' ? { kind, ...r } : { ...r }
}
