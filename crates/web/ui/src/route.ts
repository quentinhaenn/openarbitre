// Hash routes: `#/<page>[/<project>][?g=<request id>]`. Back and Forward work because every place is one entry.
import { useSyncExternalStore } from 'react'

export const PAGES = ['overview', 'needs', 'today', 'sessions', 'prs', 'knowledge', 'progress', 'inbox', 'settings', 'project', 'new-project'] as const
export type Page = (typeof PAGES)[number]
export type Route = { page: Page; project?: string; g?: string }

export function parseRoute(hash: string): Route {
  const [path, query = ''] = hash.replace(/^#\/?/, '').split('?')
  const [p, project] = path.split('/')
  const page = PAGES.find((x) => x === p) ?? 'needs'
  const g = new URLSearchParams(query).get('g') ?? undefined
  return { page, project: project ? decodeURIComponent(project) : undefined, g }
}

export function hashOf(r: Route): string {
  const path = r.page === 'project' && r.project ? `project/${encodeURIComponent(r.project)}` : r.page
  return `#/${path}${r.g ? `?g=${encodeURIComponent(r.g)}` : ''}`
}

const subscribe = (f: () => void) => {
  addEventListener('hashchange', f)
  return () => removeEventListener('hashchange', f)
}
export const useRoute = (): Route => parseRoute(useSyncExternalStore(subscribe, () => location.hash))
export const go = (r: Route) => {
  location.hash = hashOf(r)
}
export const href = hashOf
