// Hash routes: `#/<page>[/<project>][?g=<request id>]`; the project rides on the pages the sidebar's project menu opens. Back and Forward work because every place is one entry.
import { useSyncExternalStore } from 'react'

export const PAGES = ['cockpit', 'agenda', 'review', 'roadmap', 'knowledge', 'inbox', 'projects', 'terminals', 'agents', 'settings', 'project', 'new-project'] as const
/** Old hashes and the view that replaced each. */
const LEGACY: Record<string, Page> = { overview: 'cockpit', needs: 'cockpit', today: 'agenda', prs: 'review', progress: 'roadmap', sessions: 'agents' }
export type Page = (typeof PAGES)[number]
/** Pages that keep the selected project in their hash. */
const WITH_PROJECT: Page[] = ['project', 'cockpit', 'agenda', 'agents', 'review', 'knowledge', 'roadmap']
export type Route = { page: Page; project?: string; g?: string; m?: string }

export function parseRoute(hash: string): Route {
  const [path, query = ''] = hash.replace(/^#\/?/, '').split('?')
  const [p, project] = path.split('/')
  const page = PAGES.find((x) => x === p) ?? LEGACY[p] ?? 'cockpit'
  const q = new URLSearchParams(query)
  return { page, project: project ? decodeURIComponent(project) : undefined, g: q.get('g') ?? undefined, m: q.get('m') ?? undefined }
}

export function hashOf(r: Route): string {
  const path = WITH_PROJECT.includes(r.page) && r.project ? `${r.page}/${encodeURIComponent(r.project)}` : r.page
  const q = [r.g && `g=${encodeURIComponent(r.g)}`, r.m && `m=${encodeURIComponent(r.m)}`].filter(Boolean).join('&')
  return `#/${path}${q ? `?${q}` : ''}`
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
