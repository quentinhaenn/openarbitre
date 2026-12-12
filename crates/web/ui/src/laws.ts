// Laws screen logic (ST-174). Skeleton: the coder fills it in.
import type { Obj } from './api.ts'

const todo = (): never => { throw new Error('todo') }
export const STATUS = 'law.status'
export const COMPILE = 'law.compile'
export const VERIFY = 'law.verify'

export type Diag = { line: number; col: number; code: string; kind: string; message: string }
export type Verdict = { id: string; verdict: string; detail: string; at: number; head: string }
export type Domain = { domain: string; law: string; spec: string; diagnostics: Diag[]; locked: boolean; lockedBy: string[]; verdicts: Verdict[] }

export const toDomains = (_d: Obj): Domain[] => todo()
/** Law text split in 1-based lines with the diagnostics of each; `unplaced` holds those outside the text. */
export const lawLines = (_d: Domain): { lines: { n: number; text: string; diags: Diag[] }[]; unplaced: Diag[] } => todo()
export const resolutionTable = (_d: Domain): Diag[] => todo()
export const modelCheck = (_d: Domain): { state: 'passed' | 'failed' | 'not compiled'; diags: Diag[] } => todo()
export const verdictBadge = (_v: string): { label: string; tone: 'ok' | 'bad' | 'warn' } => todo()
export const lockLine = (_d: Domain): string => todo()
export const statusInput = (_repo: string): Obj => todo()
export const compileInput = (_repo: string): Obj => todo()
export const verifyInput = (_repo: string): Obj => todo()

export type Verify = { s: 'idle' } | { s: 'running' } | { s: 'done'; lines: string[] } | { s: 'failed'; lines: string[] }
export type VerifyAction = { t: 'start' } | { t: 'finish'; ok: boolean; lines: string[] } | { t: 'reset' }
export const verifyReduce = (_s: Verify, _a: VerifyAction): Verify => todo()
export const parseVerdictLine = (_l: string): { id: string; verdict: string; detail: string } => todo()
