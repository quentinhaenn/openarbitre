// Proof state of the review screen (C.3): which evidence the pilot opened, which proof the Inspect panel shows, the verdict gate.
export type Target = { fx: string; dec: string; key: string }
type Ev = { key: string }

export function createProofs() {
  const shown = new Set<string>() // proofs whose text was shown
  const failed = new Map<string, string>() // proofs whose read failed, with its cause
  const subs = new Set<() => void>()
  let cur: Target | null = null
  let ver = 0
  const k = (fx: string, dec: string, key: string) => `${fx}|${dec}|${key}`
  const id = (t: Target) => k(t.fx, t.dec, t.key)
  const bump = () => { ver++; subs.forEach((f) => f()) }
  return {
    // a proof counts once its text was shown, never when its read failed (ST-235 R-2)
    count: (fx: string, dec: string, es: Ev[]) => es.filter((e) => shown.has(k(fx, dec, e.key))).length,
    inspect(t: Target | null) { cur = t; bump() },
    unread: (fx: string, dec: string, es: Ev[]) => es.filter((e) => failed.has(k(fx, dec, e.key))).length,
    mark(t: Target) { if (!shown.has(id(t))) (shown.add(id(t)), failed.delete(id(t)), bump()) },
    fail(t: Target, cause: string) { if (!shown.has(id(t)) && failed.get(id(t)) !== cause) (failed.set(id(t), cause), bump()) },
    cause: (t: Target) => failed.get(id(t)) ?? null,
    retry(t: Target) { if (failed.delete(id(t))) bump() },
    target: () => cur,
    subscribe(f: () => void) { subs.add(f); return () => void subs.delete(f) },
    snapshot: () => ver,
  }
}

export const proofs = createProofs()

/** What the verdict controls say about the sources on sample data; they stay off either way. */
export function gate(open: number, total: number): { opened: boolean; text: string } {
  if (total === 0) return { opened: false, text: 'No source is attached to this decision: nothing backs it here. Accept and Refuse stay off: this is sample data.' }
  if (open < total) return { opened: false, text: `Accept and Refuse are off on sample data; sources opened: ${open} of ${total}.` }
  return { opened: true, text: 'Every source opened. Accept and Refuse stay off: this is sample data, it cannot record a verdict.' }
}

/** The key one proof away, clamped; the first key when `cur` is unknown. */
export function step(keys: string[], cur: string, dir: 1 | -1): string {
  const i = keys.indexOf(cur)
  return i < 0 ? keys[0] : keys[Math.min(keys.length - 1, Math.max(0, i + dir))]
}
