// Marks (ST-203 R-05, R-10, R-43, R-44): the rune, statement, hallmark and moment components. Look-ups only; skeleton (T-7b).
import type { ReactNode } from 'react'
import { GLYPHS } from './glyphs.ts'
import { hallmarkOf } from './hallmark.ts'
import { MOMENTS, stillOf, type MomentId, type StillData } from './motion.ts'
import { registerOf } from './registers.ts'

/** A drawn rune beside its word, never alone: aria-hidden, no title. */
export function Rune(_p: { id: string; className?: string }): ReactNode {
  void GLYPHS
  return null
}
export function Glyph(p: { id: string; className?: string }): ReactNode {
  return Rune(p)
}
/** A statement with its register mark (rune and word), text, attribution and an optional source link. */
export function Statement(_p: { basis: unknown; children: ReactNode; by?: string; onSource?: () => void }): ReactNode {
  void registerOf
  return null
}
/** A hallmark seal: `data-hallmark=<shape>`, kind letter, rim, word. Never a control. */
export function Hallmark(_p: { kind: string; result: unknown }): ReactNode {
  void hallmarkOf
  return null
}
/** A moment: `data-moment` wrapper plus its always-present `data-still` text. */
export function Moment(_p: { id: MomentId; data: StillData; children?: ReactNode }): ReactNode {
  void MOMENTS
  void stillOf
  return null
}
/** Re-renders once a minute (the `agent-active` still). */
export function useMinute(): number {
  return 0
}
