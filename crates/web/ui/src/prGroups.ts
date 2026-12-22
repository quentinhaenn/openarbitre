// The pull request list by project then repository, and what is folded on this device (ST-231). Pure but for `readClosed` and `writeClosed`. Tested by prGroups.test.ts.
import type { ReviewRow } from './review.ts'

export type RepoGroup = { key: string; repo: string; rows: ReviewRow[] }
export type ProjectGroup = { key: string; project: string; repos: RepoGroup[]; rows: ReviewRow[] }
type Declared = { name: string; repos: string[] }[]
type Store = Pick<Storage, 'getItem' | 'setItem'>

/** Declared projects in their order, "No project" last; the rows keep theirs (R-1). */
export function groupPrs(_rows: ReviewRow[], _projects: Declared): ProjectGroup[] {
  throw new Error('ST-231 T-2')
}

/** "3 open · 2 drafts", a zero part left out (R-2). */
export function countWords(_rows: Pick<ReviewRow, 'draft'>[]): string {
  throw new Error('ST-231 T-2')
}

/** The folded keys kept on this device; none when the storage is refused or unreadable (R-3). */
export function readClosed(_store?: Store): Set<string> {
  throw new Error('ST-231 T-2')
}

/** Folds or unfolds `key` and keeps it; returns the new set. */
export function writeClosed(_closed: Set<string>, _key: string, _open: boolean, _store?: Store): Set<string> {
  throw new Error('ST-231 T-2')
}
