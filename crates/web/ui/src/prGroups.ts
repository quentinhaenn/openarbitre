// The pull request list by project then repository, and what is folded on this device (ST-231). Pure but for `readClosed` and `writeClosed`. Tested by prGroups.test.ts.
import { NO_PROJECT } from './projects.ts'
import { locatorParts, prsOfProject } from './prs.ts'
import type { ReviewRow } from './review.ts'
import { safeStore } from './theme.ts'

export type RepoGroup = { key: string; repo: string; rows: ReviewRow[] }
export type ProjectGroup = { key: string; project: string; repos: RepoGroup[]; rows: ReviewRow[] }
type Declared = { name: string; repos: string[]; environment?: string }[]
type Store = Pick<Storage, 'getItem' | 'setItem'>
const KEY = 'anvil.work.closed'

/** Declared projects in their order, "No project" last; the rows keep theirs (R-1). */
export function groupPrs(rows: ReviewRow[], projects: Declared): ProjectGroup[] {
  let left = rows
  return [...projects, { name: NO_PROJECT, repos: null, environment: '' }].flatMap(({ name, repos, environment }) => {
    const near = environment ? left.filter((p) => !p.environment || p.environment === environment) : left
    const held = repos ? (prsOfProject(near, repos) as ReviewRow[]) : left
    if (!held.length) return []
    left = left.filter((p) => !held.includes(p))
    const byRepo = new Map<string, ReviewRow[]>()
    for (const p of held) {
      const at = locatorParts(p.locator)
      const repo = at ? `${at.owner}/${at.repo}` : p.locator
      byRepo.set(repo, [...(byRepo.get(repo) ?? []), p])
    }
    return [{ key: `p:${name}`, project: name, repos: [...byRepo].map(([repo, rs]) => ({ key: `r:${repo}`, repo, rows: rs })), rows: held }]
  })
}

/** "3 open · 2 drafts", a zero part left out (R-2). */
export function countWords(rows: Pick<ReviewRow, 'draft'>[]): string {
  const drafts = rows.filter((p) => p.draft).length
  const open = rows.length - drafts
  return [open && `${open} open`, drafts && `${drafts} draft${drafts > 1 ? 's' : ''}`].filter(Boolean).join(' · ') || 'none'
}

/** The folded keys kept on this device; none when the storage is refused or unreadable (R-3). */
export function readClosed(store: Store | undefined = safeStore()): Set<string> {
  try {
    const kept: unknown = JSON.parse(store?.getItem(KEY) ?? '[]')
    return new Set(Array.isArray(kept) ? kept.filter((k): k is string => typeof k === 'string') : [])
  } catch {
    return new Set()
  }
}

/** Folds or unfolds `key` and keeps it; returns the new set. */
export function writeClosed(closed: Set<string>, key: string, open: boolean, store: Store | undefined = safeStore()): Set<string> {
  const next = new Set(closed)
  if (open) next.delete(key)
  else next.add(key)
  try {
    store?.setItem(KEY, JSON.stringify([...next]))
  } catch {
    /* kept for this visit only */
  }
  return next
}
