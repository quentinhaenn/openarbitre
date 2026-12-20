// Marks (ST-203 R-05, R-10, R-43, R-44): rune, statement, hallmark and moment components. Look-ups only; styling in index.css.
import { useEffect, useState, type ReactNode } from 'react'
import { GLYPHS, STROKE_WIDTH } from './glyphs.ts'
import { hallmarkOf } from './hallmark.ts'
import { stillOf, type MomentId, type StillData } from './motion.ts'
import { registerOf } from './registers.ts'

/** A drawn rune beside its word, never alone: aria-hidden, no title. */
export function Rune({ id, className }: { id: string; className?: string }): ReactNode {
  const g = GLYPHS.find((x) => x.id === id)
  if (!g) return null
  return (
    <svg className={className} viewBox={`0 0 ${g.width} 16`} width={g.width} height={16} fill="none" stroke="currentColor" strokeWidth={STROKE_WIDTH} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      {g.paths.map((d) => <path key={d} d={d} />)}
    </svg>
  )
}
export const Glyph = Rune

/** A statement with its register mark (rune and word), text, attribution and an optional source link. */
export function Statement({ basis, children, by, onSource }: { basis: unknown; children: ReactNode; by?: string; onSource?: () => void }): ReactNode {
  const m = registerOf(basis)
  return (
    <div data-register={m.register} className="flex flex-col gap-1">
      <span className="inline-flex items-center gap-1.5 text-[13px] text-soft"><Rune id={m.rune} />{m.word}</span>
      <p className="text-ink">{children}</p>
      <p className="flex items-center gap-2 text-[13px] text-soft">
        {by && <span>{by}</span>}
        {onSource ? <button type="button" className="underline" onClick={onSource}>Show in source</button> : <span>no source</span>}
      </p>
    </div>
  )
}

/** A hallmark seal: `data-hallmark=<shape>`, kind letter, rim, word. Never a control. */
export function Hallmark({ kind, result }: { kind: string; result: unknown }): ReactNode {
  const h = hallmarkOf(kind, result)
  return (
    <span data-hallmark={h.shape} className="inline-flex items-center gap-1.5 text-[13px] text-ink">
      {h.kind && <span>{h.kind} </span>}
      <Rune id={h.shape} />
      <span>{h.kind ? `· ${h.word}` : h.word}</span>
    </span>
  )
}

/** A moment: `data-moment` wrapper plus its always-present `data-still` text. */
export function Moment({ id, data, children }: { id: MomentId; data: StillData; children?: ReactNode }): ReactNode {
  const still = stillOf(id, data)
  return (
    <span data-moment={id}>
      {children}
      {still !== undefined && <span data-still={id}>{still}</span>}
    </span>
  )
}

/** Re-renders once a minute (the `agent-active` still). */
export function useMinute(): number {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 60_000)
    return () => clearInterval(t)
  }, [])
  return now
}
