// The results the pilot asked for (ST-224, `agents.result.*`): read model and words; no DOM, tested by results.test.ts.
import type { Obj } from './api.ts'

export const RESULTS = 'agents.result.list'
export const CLOSE_RESULT = 'agents.result.close'

export type Awaited = { project: string; key: string; what: string; chantier: string; state: 'awaited' | 'ready'; rev: number; askedBy: string; askedAt: number; result: string; where: string; decision: string; readyAt: number; readyBy: string }

/** The served rows, in their order; a row without project, key or a known state is dropped. */
export const toResults = (_d: Obj): Awaited[] => { throw new Error('ST-224 T-3') }
export const closeResultInput = (_r: Pick<Awaited, 'project' | 'key' | 'rev'>): Obj => { throw new Error('ST-224 T-3') }
/** "you", "session s-1", or "a local command, not verified". */
export const byWords = (_by: string): string => { throw new Error('ST-224 T-3') }
/** Where a result is: a link for a pull request or a work item, a path to copy for a file, null for anything else. */
export const placeOf = (_where: string): { label: string; href: string } | { path: string } | null => { throw new Error('ST-224 T-3') }
/** "Still awaited 2, oldest 3 h": empty when none. */
export const awaitedLine = (_rs: Awaited[], _now: number): string => { throw new Error('ST-224 T-3') }
/** What the live region says of the ready results not in `known` (`project`, `key`, `rev`), and the marks to keep. */
export const announceNew = (_rs: Awaited[], _known: Set<string> | null): { text: string; known: Set<string> } => { throw new Error('ST-224 T-3') }
/** What the page says after a close: the refusals in words, a moved result asks to read again. */
export const closedLine = (_r: import('./api.ts').Result): { ok: boolean; text: string } => { throw new Error('ST-224 T-3') }
