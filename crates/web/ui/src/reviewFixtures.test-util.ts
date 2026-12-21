// Test helper: B's report fixtures read from disk (never imported by the app).
import { readFileSync } from 'node:fs'
import type { Comparison, Report } from './renderDecision.ts'

const dir = new URL('../../../diff/tests/fixtures/report/', import.meta.url)
const load = <T>(n: string): T => JSON.parse(readFileSync(new URL(`${n}.json`, dir), 'utf8')) as T
export const report = (n: string): Report => load<Report>(n)
export const comparison = (n: string): Comparison => load<Comparison>(n)
