// Hash routes: `#/<page>[/<project>][?g=<request id>]`; the project rides on the pages the sidebar's project menu opens. Back and Forward work because every place is one entry.
import { useSyncExternalStore } from 'react'
import { layerOf, type Layer } from './frame.ts'

export const PAGES = ['cockpit', 'agenda', 'review', 'roadmap', 'knowledge', 'laws', 'inbox', 'projects', 'terminals', 'agents', 'settings', 'project', 'new-project', 'scenarios'] as const
/** Old hashes and the view that replaced each. */
const LEGACY: Record<string, Page> = { overview: 'cockpit', needs: 'cockpit', today: 'agenda', prs: 'review', progress: 'roadmap', sessions: 'agents' }
export type Page = (typeof PAGES)[number]
/** Pages that keep the selected project in their hash. */
const WITH_PROJECT: Page[] = ['project', 'cockpit', 'agenda', 'agents', 'review', 'knowledge', 'roadmap']
export type Route = { page: Page; project?: string; g?: string; m?: string; sel?: string; layer?: Layer; at?: { start: number; end: number } }

export const PLACES = ['needs', 'work', 'laws', 'knowledge', 'more'] as const
export type Place = (typeof PLACES)[number]
export const PLACE_LABEL: Record<Place, string> = { needs: 'Needs you', work: 'Work', laws: 'Laws', knowledge: 'Knowledge', more: 'More' }
// ponytail: skeleton values (T-12) are wrong on purpose where the rule is not obvious; T-13 fills the table from R-11.
export const PLACE_OF: Record<Page, Place> = {
  cockpit: 'more', agenda: 'more', review: 'more', roadmap: 'more', knowledge: 'more', laws: 'more', inbox: 'more', projects: 'more', terminals: 'more', agents: 'more', settings: 'more', project: 'more', 'new-project': 'more', scenarios: 'more',
}
/** The page a place opens; `more` is a menu and has none. */
export const PLACE_ENTRY: Partial<Record<Place, Page>> = {}
/** The tabs of the Work place, in the order of the tab strip. */
export const WORK_TABS: readonly Page[] = []
export const PAGE_TITLE: Record<Page, string> = { cockpit: '', agenda: '', review: '', roadmap: '', knowledge: '', laws: '', inbox: '', projects: '', terminals: '', agents: '', settings: '', project: '', 'new-project': '', scenarios: '' }

export function parseRoute(hash: string): Route {
  const [path, query = ''] = hash.replace(/^#\/?/, '').split('?')
  const [p, project] = path.split('/')
  const page = PAGES.find((x) => x === p) ?? LEGACY[p] ?? 'cockpit'
  const q = new URLSearchParams(query)
  void layerOf
  return { page, project: project ? decodeURIComponent(project) : undefined, g: q.get('g') ?? undefined, m: q.get('m') ?? undefined, sel: undefined, layer: undefined, at: undefined } // TODO ST-203 T-13: sel, l, at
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
