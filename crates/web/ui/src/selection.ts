// What the screen has selected, for the agent panel's reference line (ST-177). Ids only, never content.
import { useSyncExternalStore } from 'react'

export type Selection = { node?: string; pr?: { locator: string; head?: string; decision?: string }; story?: { id: string; project: string; phase?: string } }

let state: Selection = {}
const subs = new Set<() => void>()
/** Sets one key (undefined clears it); no notice when it does not change. */
export const setSelection = <K extends keyof Selection>(_k: K, _v: Selection[K] | undefined): void => {
  throw new Error('todo')
}
export const getSelection = (): Selection => state
export const subscribeSelection = (f: () => void) => {
  subs.add(f)
  return () => void subs.delete(f)
}
export const useSelection = (): Selection => useSyncExternalStore(subscribeSelection, getSelection)
