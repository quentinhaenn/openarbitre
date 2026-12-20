// The labelled fixture of the Scenarios place (ST-203 R-51, R-56): typed so C.3's real decisions can replace it. Deleted when C.3 lands.
import type { Range } from './frame.ts'

export type Statement = { id: string; basis: string; text: string; by?: string; range?: Range }
export type FixtureOutput = { id: string; label: string; rev: string; ageSecs: number; currentRev?: string }
export type Fixture = {
  id: string
  title: string
  kind: string
  status: string
  ageSecs: number
  statements: Statement[]
  unknown: Statement
  question: string
  rows: { when: string; now: string; proposed: string }[]
  contradicts: string[]
  hallmarks: { kind: string; result: string }[]
  outputs: FixtureOutput[]
  source: { file: string; start: number; lines: { n: number; sign?: '+' | '−'; text: string }[] }
  provenance: { raised: { by: string; rev: string }; result: { kind: string; rev: string; head: string } }
}

export const FIXTURE: Fixture | undefined = undefined // TODO ST-203 T-15: the data of R-56
