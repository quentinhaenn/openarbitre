// Laws screen logic (ST-174): `law.status` read as domains, diagnostics on lines, verdict badges, the verify task state.
import { list, num, str, strings, type Obj, type Result } from './api.ts'

export const STATUS = 'law.status'
export const COMPILE = 'law.compile'
export const VERIFY = 'law.verify'

export type Diag = { file: string; line: number; col: number; code: string; kind: string; message: string }
export type Verdict = { id: string; verdict: string; detail: string; at: number; head: string; stale: boolean }
export type Domain = { domain: string; law: string; spec: string; diagnostics: Diag[]; locked: boolean; lockedBy: string[]; verdicts: Verdict[] }

export const toDomains = (d: Obj): Domain[] =>
  list(d, 'domains').map((o) => ({
    domain: str(o, 'domain') ?? '',
    law: str(o, 'law') ?? '',
    spec: str(o, 'spec') ?? '',
    diagnostics: list(o, 'diagnostics').map((x) => ({ file: str(x, 'file') ?? '', line: num(x, 'line') ?? 0, col: num(x, 'col') ?? 0, code: str(x, 'code') ?? '', kind: str(x, 'kind') ?? '', message: str(x, 'message') ?? '' })),
    locked: str(o, 'skeleton_lock') === 'locked',
    lockedBy: strings(o, 'locked_by'),
    verdicts: list(o, 'verdicts').map((x) => ({ id: str(x, 'id') ?? '', verdict: str(x, 'verdict') ?? '', detail: str(x, 'detail') ?? '', at: num(x, 'at') ?? 0, head: str(x, 'head') ?? '', stale: x.stale !== false })),
  }))

/** A finding of the committed `.spec`, not of the law's text. */
const ofSpec = (x: Diag) => x.file.endsWith('.spec')

/** Law text split in 1-based lines with the diagnostics of each; `unplaced` holds those outside the text. */
export const lawLines = (d: Domain): { lines: { n: number; text: string; diags: Diag[] }[]; unplaced: Diag[] } => {
  const texts = d.law === '' ? [] : d.law.replace(/\n$/, '').split('\n')
  const lines = texts.map((text, i) => ({ n: i + 1, text, diags: d.diagnostics.filter((x) => !ofSpec(x) && x.line === i + 1) }))
  return { lines, unplaced: d.diagnostics.filter((x) => ofSpec(x) || x.line < 1 || x.line > texts.length) }
}

export const resolutionTable = (d: Domain): Diag[] => d.diagnostics.filter((x) => x.kind === 'resolve' && !ofSpec(x))

export const modelCheck = (d: Domain): { state: 'passed' | 'failed' | 'not compiled'; diags: Diag[] } => {
  const diags = d.diagnostics.filter((x) => x.kind === 'model_check')
  return { state: d.spec === '' ? 'not compiled' : diags.length ? 'failed' : 'passed', diags }
}

export const verdictBadge = (v: string, stale = false): { label: string; tone: 'ok' | 'bad' | 'warn' } => {
  const u = v.toUpperCase()
  const tone = u === 'PASS' ? (stale ? 'warn' : 'ok') : u === 'FAIL' || u === 'DRIFT' ? 'bad' : 'warn'
  return { label: stale ? `${v} · stale` : v, tone }
}

export const lockLine = (d: Domain): string => (d.locked ? `Skeleton locked${d.lockedBy.length ? ` by ${d.lockedBy.join(', ')}` : ''}` : 'Skeleton free')

export const statusInput = (repo: string): Obj => ({ repo })
export const compileInput = (repo: string): Obj => ({ check: true, repo })
export const verifyInput = (repo: string): Obj => ({ repo })

export type Verify = { s: 'idle' } | { s: 'running' } | { s: 'done'; lines: string[] } | { s: 'failed'; lines: string[] }
export type VerifyAction = { t: 'start' } | { t: 'finish'; ok: boolean; lines: string[] } | { t: 'reset' }
export const verifyReduce = (s: Verify, a: VerifyAction): Verify => {
  if (a.t === 'reset') return { s: 'idle' }
  if (a.t === 'start') return s.s === 'running' ? s : { s: 'running' }
  return s.s === 'running' ? { s: a.ok ? 'done' : 'failed', lines: a.lines } : s
}

export const parseVerdictLine = (l: string): { id: string; verdict: string; detail: string } => {
  const m = /^\s*(\S+)\s*(\S*)\s*(.*)$/.exec(l)
  return { id: m?.[1] ?? '', verdict: m?.[2] ?? '', detail: (m?.[3] ?? '').trim() }
}

export type VerifyBadge = { id: string; verdict: string; detail: string; stale: boolean }

/** A `law.verify` answer as badges and plain lines; a badge only for a recorded verdict, never green on a refusal (RG-209-8, -10). */
export const verifyLines = (r: Result): { badges: VerifyBadge[]; lines: string[] } => {
  if (r.ok) {
    const revisions = list(r.data, 'revisions')
    const stale = !revisions.length || revisions.some((x) => x.clean !== true)
    return { badges: strings(r.data, 'verdicts').map((l) => ({ ...parseVerdictLine(l), stale })), lines: strings(r.data, 'diagnostics') }
  }
  const lines = r.message.split('\n')
  if (r.id === 'verdict_not_recorded') return { badges: [], lines: ['No verdict was recorded.', ...lines] }
  if (r.id !== 'law_verify_failed') return { badges: [], lines }
  const bad = (l: string) => ['FAIL', 'VACUOUS', 'MISSING', 'DRIFT'].includes(parseVerdictLine(l).verdict)
  return { badges: lines.filter(bad).map((l) => ({ ...parseVerdictLine(l), stale: false })), lines: lines.filter((l) => !bad(l)) }
}
