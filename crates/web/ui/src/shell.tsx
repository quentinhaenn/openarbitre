// The shell parts (ST-203 R-45..R-52, R-60..R-62): Places (rail or bar), More menu, Work tabs, status line, live region. Skeleton (T-14).
import { createContext, useContext, type ReactNode } from 'react'

/** The one writer of the single `[data-live-region]`; the toast and the fixture actions go through it. */
export const Announce = createContext<(text: string) => void>(() => {})
export const useAnnounce = () => useContext(Announce)

export function Places(): ReactNode {
  return null
}
export function WorkTabs(): ReactNode {
  return null
}
export function StatusLine(_p: { fixture: boolean; onAgent: () => void; agentOpen: boolean }): ReactNode {
  return null
}
export function LiveRegion(_p: { text: string }): ReactNode {
  return null // TODO ST-203 T-14: the single polite status element
}
/** True below the 768 px breakpoint: the Inspect panel is then not rendered at all. */
export function useNarrow(): boolean {
  return false
}
