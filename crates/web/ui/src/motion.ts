// Motion catalogue and age words (ST-203 R-22, R-41): seven moments, each with a still equivalent built from its data. Skeleton: logic in T-3.
export type MomentId = 'revision' | 'strike' | 'broken' | 'unblocked' | 'new-ask' | 'agent-active' | 'phase'
export type Moment = { id: MomentId; event: string; motion: string; maxMs: number }
/** Event data of a moment; times are shown as HH:MM, 24 h, on the reader's clock. */
export type StillData = { ageSecs?: number; rev?: string; at?: Date; by?: string; phase?: string; since?: Date }

// TODO(T-3): the seven rows of R-41.
export const MOMENTS: readonly Moment[] = []

/** `ageWords(secs) ?? 'just now'`, reusing orchestrator.ts. */
export function age(secs: number): string {
  void secs
  throw new Error('TODO ST-203 T-3: age')
}

/** The still equivalent of a moment, or undefined when the id is unknown or the data is missing. */
export function stillOf(id: string, data: StillData): string | undefined {
  void [id, data]
  throw new Error('TODO ST-203 T-3: stillOf')
}
