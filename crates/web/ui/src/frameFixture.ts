import type { Range } from './frame.ts'
import type { MomentId, StillData } from './motion.ts'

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
  ref: string
  moments: Record<MomentId, StillData>
  history: { rev: string; note: string }[]
  reads: string[]
}

const at = (h: number, m: number) => new Date(2026, 11, 18, h, m)
const SOURCE: Range = { start: 14, end: 19 }

// Invented data for the shell and frame (R-56); deleted with Scenarios.tsx when C.3 lands. Nothing here is real.
export const FIXTURE: Fixture = {
  id: 'fx-d1',
  title: 'Grace period after a share link expires',
  kind: 'decide',
  status: 'Proposed',
  ageSecs: 120,
  ref: 'REF-01',
  statements: [
    { id: 'S1', basis: 'declared', text: 'A reader who opened a shared document before noon keeps reading until 12:15.', by: 'declared by spec-writer, 18 Dec', range: SOURCE },
    { id: 'S2', basis: 'inferred', text: 'Anvil reads: pages opened after 12:15 are refused.' },
    { id: 'S3', basis: 'observed', text: 'link.expires_at is read in 3 places', by: 'observed in the repository, 18 Dec', range: SOURCE },
  ],
  unknown: { id: 'U1', basis: 'unknown', text: 'Unknown: the measured effect on download time. No run is attached.' },
  question: 'Open question: should a page streamed across 12:15 be cut?',
  rows: [
    { when: '11:58 open, 12:01 next page', now: 'page refused', proposed: 'page served' },
    { when: '12:14 open, 12:16 next page', now: 'page refused', proposed: 'page refused' },
  ],
  contradicts: ['Spec line RG-1.2 requires refusal after 12:00'],
  hallmarks: [
    { kind: 'L', result: 'pass' },
    { kind: 'T', result: 'not_run' },
    { kind: 'I', result: 'fail' },
    { kind: 'L', result: 'stale' },
  ],
  outputs: [
    { id: 'o1', label: 'Verification output', rev: 'f52a19c', ageSecs: 120 },
    { id: 'o2', label: 'Verification output', rev: 'f52a19c', ageSecs: 7200, currentRev: '9e41b02' },
  ],
  source: {
    file: 'sharing.law',
    start: 14,
    lines: [
      { n: 14, text: 'rule RG-1 "shared link expiry"' },
      { n: 15, sign: '−', text: '  refuse page when opened_at > link.expires_at' },
      { n: 16, sign: '+', text: '  refuse page when opened_at > link.expires_at + grace' },
      { n: 17, sign: '+', text: '  where grace = 15 min' },
      { n: 18, text: '  a reader who opened before expiry keeps reading' },
      { n: 19, text: 'end' },
    ],
  },
  provenance: { raised: { by: 'B report', rev: 'r3' }, result: { kind: 'verdict', rev: 'r2', head: '9f8e7d6' } },
  moments: {
    revision: { ageSecs: 120 },
    strike: { rev: 'f52a19c', at: at(12, 4) },
    broken: { rev: 'f52a19c', at: at(12, 4) },
    unblocked: { by: 'AT-11', at: at(12, 3) },
    'new-ask': { ageSecs: 120 },
    'agent-active': { ageSecs: 180 },
    phase: { phase: 'code', since: at(11, 40) },
  },
  history: [
    'first draft of the grace rule', 'grace set to 10 min', 'grace set to 15 min', 'wording of RG-1 tightened', 'reader case added', 'streamed pages left open',
    'note on download time', 'conflict with RG-1.2 recorded', 'source range fixed', 'two outputs attached', 'stale output flagged', 'proposed for decision',
    'owner asked for a second reading', 'second reading attached', 'audit log wording changed', 'mail reminder text changed', 'export gate checked', 'link status endpoint checked',
    'expiry banner text changed', 'wording of the reader case changed', 'grace made a named value', 'check of the 12:15 boundary added', 'note on time zones added', 'proposed again after review',
  ].map((note, i) => ({ rev: `r${i + 1}`, note })),
  reads: ['link', 'page', 'stream', 'audit', 'mail', 'export', 'api', 'ui', 'cache', 'search', 'quota', 'preview', 'embed', 'print', 'share', 'revoke', 'renew', 'notify', 'sync', 'batch', 'admin', 'report', 'metrics', 'tests'].map((m) => `sharing/${m}.rs reads link.expires_at`),
}
