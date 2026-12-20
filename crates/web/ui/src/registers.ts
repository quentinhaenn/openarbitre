// Registers (ST-203 R-01..R-04): the word and rune that tell fact, intent, reading and unknown apart. Skeleton: logic in T-3.
export type Register = 'fact' | 'intent' | 'reading' | 'unknown'
export type RegisterMark = { register: Register; word: string; rune: string }

/** Anything that is not a basis: never a fact. */
const FALLBACK: RegisterMark = { register: 'unknown', word: 'unknown', rune: 'perthro' }
// TODO(T-3): the six rows of R-01, looked up with Object.hasOwn (never table[basis]).
const TABLE: Readonly<Record<string, RegisterMark>> = Object.freeze({})

export function registerOf(basis: unknown): RegisterMark {
  void [basis, FALLBACK, TABLE]
  throw new Error('TODO ST-203 T-3: registerOf')
}
