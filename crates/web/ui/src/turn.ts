// Which answers of a re-asked question reach the screen (ST-225, ST-233).
export type Turn = { of: string; asked: number; shown: number }
export const newTurn = (): Turn => ({ of: '', asked: 0, shown: 0 }) // the question, how many times it was asked, which asking is on screen

/** Asks `of` once more; the returned check says, when this answer arrives, whether to show it. */
export function ask(turn: { current: Turn }, of: string): () => boolean {
  if (turn.current.of !== of) turn.current = { ...newTurn(), of }
  const t = turn.current
  const n = ++t.asked
  return () => {
    if (turn.current !== t || n <= t.shown) return false
    t.shown = n
    return true
  }
}
