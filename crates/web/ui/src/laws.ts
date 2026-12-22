// Laws screen logic (ST-174, ST-205): `law.status` read as domains, findings on their lines, results by rule, the verify task state. Rules LW-nn: .ctdd/stories/ST-205/02_specs.md
import { list, num, str, strings, type Obj } from './api.ts'
import type { Hallmark } from './hallmark.ts'
import type { Rule } from './lawMode.ts'

export const STATUS = 'law.status'
export const COMPILE = 'law.compile'
export const VERIFY = 'law.verify'

export type Diag = { line: number; col: number; code: string; kind: string; message: string }
/** `stale` is absent when the engine does not say whether the result still holds (LW-109). */
export type Verdict = { id: string; verdict: string; detail: string; at: number; head: string; stale?: boolean }
export type Domain = { domain: string; law: string; spec: string; diagnostics: Diag[]; locked: boolean; lockedBy: string[]; verdicts: Verdict[] }

export const toDomains = (d: Obj): Domain[] =>
  list(d, 'domains').map((o) => ({
    domain: str(o, 'domain') ?? '',
    law: str(o, 'law') ?? '',
    spec: str(o, 'spec') ?? '',
    diagnostics: list(o, 'diagnostics').map((x) => ({ line: num(x, 'line') ?? 0, col: num(x, 'col') ?? 0, code: str(x, 'code') ?? '', kind: str(x, 'kind') ?? '', message: str(x, 'message') ?? '' })),
    locked: str(o, 'skeleton_lock') === 'locked',
    lockedBy: strings(o, 'locked_by'),
    verdicts: list(o, 'verdicts').map((x) => ({ id: str(x, 'id') ?? '', verdict: str(x, 'verdict') ?? '', detail: str(x, 'detail') ?? '', at: num(x, 'at') ?? 0, head: str(x, 'head') ?? '' })),
  }))

export const resolutionTable = (d: Domain): Diag[] => d.diagnostics.filter((x) => x.kind === 'resolve')

const todo = (): never => { throw new Error('ST-205 T-2') }

export type Place = { line: number; col: number } | { outside: string }
/** Where a finding sits in the text; never moved to a nearby line (LW-101). */
export const placeOf = (_d: Diag, _lines: string[]): Place => todo()

/** Findings by line, those outside the text, and whether the compiled spec is older than the law (LW-101, LW-114). */
export const findingsOf = (_d: Domain, _lines: string[]): { on: Map<number, Diag[]>; outside: { d: Diag; why: string }[]; all: Diag[]; oldSpec: boolean } => todo()

/** What the page says about the findings of a law just read. */
export const findingsLine = (_n: number): string => todo()

/** The mark and the words of a result; `null` is a rule without one (LW-40, LW-41, LW-109). */
export const resultOf = (_v: Verdict | null): { mark: Hallmark; words: string } => todo()

/** Results attached by rule id, and those whose rule is gone (LW-41). */
export const bindResults = (_rules: Rule[], _verdicts: Verdict[]): { of: (id: string) => Verdict | null; orphans: Verdict[] } => todo()

/** Badge of the rules card on the story and project pages: green only for a result the engine says is current (LW-109). */
export const verdictBadge = (_v: Verdict): { label: string; tone: 'ok' | 'bad' | 'warn' } => todo()

export type Read = { repo: string; domains: Domain[] }
export type Picked = { repo: string; domain: string; id: string } | { say: string }
/** The rule an address names (LW-111): `g` a repository, `sel` `<domain>/<rule id>`, `<domain>/` for the whole file, or a bare rule id. `null`: nothing asked. */
export const pickOf = (_g: string | undefined, _sel: string | undefined, _reads: Read[]): Picked | null => todo()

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
