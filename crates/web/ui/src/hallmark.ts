// Hallmarks (ST-203 R-06..R-09): the seal of a verdict; only pass and passed are struck. Skeleton: logic in T-3.
export type Kind = 'L' | 'T' | 'I' | 'P'
export type Shape = 'struck' | 'unstruck' | 'broken' | 'tarnished'
export type Rim = 'bronze' | 'error' | 'ink'
export type Hallmark = { kind?: Kind; shape: Shape; word: string; rim: Rim; struck: boolean }

/** Anything unrecognised never looks like success. */
const FALLBACK = { shape: 'unstruck', word: 'unknown', rim: 'ink', struck: false } as const
// TODO(T-3): the twelve rows of R-06, looked up with Object.hasOwn (never table[result]).
const TABLE: Readonly<Record<string, Omit<Hallmark, 'kind'>>> = Object.freeze({})

export function hallmarkOf(kind: unknown, result: unknown): Hallmark {
  void [kind, result, FALLBACK, TABLE]
  throw new Error('TODO ST-203 T-3: hallmarkOf')
}
