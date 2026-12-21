// Proof state of the review screen (C.3): which evidence the pilot opened, which proof the Inspect panel shows, the verdict gate.
export type Target = { fx: string; dec: string; key: string }
type Ev = { key: string }

export function createProofs() {
  const open = new Set<string>() // proofs the pilot has shown in the reader
  const subs = new Set<() => void>()
  let cur: Target | null = null
  let ver = 0
  const k = (fx: string, dec: string, key: string) => `${fx}|${dec}|${key}`
  const bump = () => { ver++; subs.forEach((f) => f()) }
  return {
    // counts only what the pilot opened or inspected: a contradicting proof shown by default is not read yet
    count: (fx: string, dec: string, es: Ev[]) => es.filter((e) => open.has(k(fx, dec, e.key))).length,
    inspect(t: Target | null) { if (t) open.add(k(t.fx, t.dec, t.key)); cur = t; bump() },
    target: () => cur,
    subscribe(f: () => void) { subs.add(f); return () => void subs.delete(f) },
    snapshot: () => ver,
  }
}

export const proofs = createProofs()

/** What the verdict controls say about the sources; they stay off either way on sample data. */
export function gate(open: number, total: number, live = false): { opened: boolean; text: string } {
  const why = live ? 'this report carries no allowed_actions' : 'this is sample data'
  if (total === 0) return { opened: true, text: `No source is attached to this decision: there is nothing to open. Accept and Refuse stay off: ${why}.` }
  if (open < total) return { opened: false, text: live ? `Accept and Refuse are off: ${why}; sources opened: ${open} of ${total}.` : `Accept and Refuse are off on sample data; sources opened: ${open} of ${total}.` }
  return { opened: true, text: `Every source opened. Accept and Refuse stay off: ${why}, it cannot record a verdict.` }
}

/** The key one proof away, clamped; the first key when `cur` is unknown. */
export function step(keys: string[], cur: string, dir: 1 | -1): string {
  const i = keys.indexOf(cur)
  return i < 0 ? keys[0] : keys[Math.min(keys.length - 1, Math.max(0, i + dir))]
}
