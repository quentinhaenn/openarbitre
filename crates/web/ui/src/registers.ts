// Registers (ST-203 R-01 to R-04): the word and rune of a basis; anything unrecognised is `unknown`, never a fact.
export type Register = 'fact' | 'intent' | 'reading' | 'unknown'
export type RegisterMark = { register: Register; word: string; rune: string }

/** Anything that is not a basis: never a fact. */
const FALLBACK: RegisterMark = { register: 'unknown', word: 'unknown', rune: 'perthro' }
const TABLE: Readonly<Record<string, RegisterMark>> = Object.freeze({
  observed: { register: 'fact', word: 'observed', rune: 'struck-block' },
  executed: { register: 'fact', word: 'ran', rune: 'struck-block' },
  declared: { register: 'intent', word: 'declared', rune: 'ansuz' },
  confirmed: { register: 'intent', word: 'confirmed', rune: 'ansuz' },
  inferred: { register: 'reading', word: 'Anvil reads', rune: 'kenaz' },
  unknown: FALLBACK,
})

export function registerOf(basis: unknown): RegisterMark {
  return typeof basis === 'string' && Object.hasOwn(TABLE, basis) ? { ...TABLE[basis] } : { ...FALLBACK }
}
