// Proof state of the review screen (C.3): which evidence the pilot opened, which proof the Inspect panel shows, the verdict gate.
export type Target = { fx: string; dec: string; key: string }
type Ev = { key: string; role: string }

export function createProofs() {
  const open = new Map<string, boolean>()
  const subs = new Set<() => void>()
  let cur: Target | null = null
  let ver = 0
  const k = (fx: string, dec: string, key: string) => `${fx}|${dec}|${key}`
  const bump = () => { ver++; subs.forEach((f) => f()) }
  const isOpen = (fx: string, dec: string, e: Ev) => open.get(k(fx, dec, e.key)) ?? e.role === 'contradicts'
  return {
    isOpen,
    setOpen(fx: string, dec: string, key: string, on: boolean) { open.set(k(fx, dec, key), on); bump() },
    openAll(fx: string, dec: string, es: Ev[]) { es.forEach((e) => open.set(k(fx, dec, e.key), true)); bump() },
    // counts only what the pilot opened or inspected: a contradicting proof shown by default is not read yet
    count: (fx: string, dec: string, es: Ev[]) => es.filter((e) => open.get(k(fx, dec, e.key)) === true).length,
    inspect(t: Target | null) { if (t) open.set(k(t.fx, t.dec, t.key), true); cur = t; bump() },
    target: () => cur,
    subscribe(f: () => void) { subs.add(f); return () => void subs.delete(f) },
    snapshot: () => ver,
  }
}

export const proofs = createProofs()

/** What the verdict controls say about the evidence; they stay inert either way (no allowed_actions). */
export function gate(open: number, total: number, src = 'the fixture'): { opened: boolean; text: string } {
  if (total === 0) return { opened: true, text: `No evidence is attached to this decision: there is nothing to open. Accept and Refuse stay inert, ${src} serves no allowed_actions.` }
  if (open < total) return { opened: false, text: `Open the evidence to enable Accept / Refuse: ${open} of ${total} proof${total === 1 ? '' : 's'} opened by you.` }
  return { opened: true, text: `Evidence opened. Accept and Refuse are not wired: ${src} serves no allowed_actions (B.3).` }
}

/** The key one proof away, clamped; the first key when `cur` is unknown. */
export function step(keys: string[], cur: string, dir: 1 | -1): string {
  const i = keys.indexOf(cur)
  return i < 0 ? keys[0] : keys[Math.min(keys.length - 1, Math.max(0, i + dir))]
}
