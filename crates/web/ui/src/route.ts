// Hash routes: `#/<page>[/<project>]?g&m&sel&l&at` (ST-203 R-11..R-17); the project rides on the pages the project menu opens. Every place or layer is one history entry.
import { useSyncExternalStore } from 'react'
import { layerOf, type Layer, type Range } from './frame.ts'

export const PAGES = ['cockpit', 'agenda', 'review', 'roadmap', 'knowledge', 'laws', 'inbox', 'projects', 'terminals', 'agents', 'settings', 'project', 'new-project', 'scenarios'] as const
/** Old hashes and the view that replaced each. */
const LEGACY: Record<string, Page> = { overview: 'cockpit', needs: 'cockpit', today: 'agenda', prs: 'review', progress: 'roadmap', sessions: 'agents' }
export type Page = (typeof PAGES)[number]
/** Pages that keep the selected project in their hash. */
const WITH_PROJECT: Page[] = ['project', 'cockpit', 'agenda', 'agents', 'review', 'knowledge', 'roadmap']
export type Route = { page: Page; project?: string; g?: string; m?: string; sel?: string; layer?: Layer; at?: Range }

export const PLACES = ['needs', 'work', 'laws', 'knowledge', 'more'] as const
export type Place = (typeof PLACES)[number]
export const PLACE_LABEL: Record<Place, string> = { needs: 'Needs you', work: 'Work', laws: 'Laws', knowledge: 'Knowledge', more: 'More' }
export const PLACE_OF: Record<Page, Place> = {
  cockpit: 'needs', agents: 'work', review: 'work', roadmap: 'work', laws: 'laws', knowledge: 'knowledge',
  settings: 'more', inbox: 'more', scenarios: 'more', agenda: 'more', projects: 'more', terminals: 'more', project: 'more', 'new-project': 'more',
}
/** The page a place opens; `more` is a menu and has none. */
export const PLACE_ENTRY: Partial<Record<Place, Page>> = { needs: 'cockpit', work: 'review', laws: 'laws', knowledge: 'knowledge' }
/** The tabs of the Work place, in the order of the tab strip. */
export const WORK_TABS: readonly Page[] = ['review', 'agents', 'roadmap']
export const PAGE_TITLE: Record<Page, string> = { cockpit: 'Needs you', agenda: 'Agenda', review: 'Review', roadmap: 'Roadmap & C-TDD', knowledge: 'Knowledge', inbox: 'Inbox', projects: 'Projects', terminals: 'Terminals', agents: 'Agents', settings: 'Settings', project: 'Project', 'new-project': 'New project', laws: 'Laws', scenarios: 'Scenarios' }

const decode = (s: string) => {
  try {
    return decodeURIComponent(s)
  } catch {
    return s
  }
}
const validRange = (a?: Range): a is Range => !!a && Number.isInteger(a.start) && Number.isInteger(a.end) && a.start >= 1 && a.end >= a.start

export function parseRoute(hash: string): Route {
  const [path, query = ''] = hash.replace(/^#\/?/, '').split('?')
  const [p, project] = path.split('/')
  const page = PAGES.find((x) => x === p) ?? (Object.hasOwn(LEGACY, p) ? LEGACY[p] : 'cockpit')
  const q = new URLSearchParams(query)
  const sel = q.get('sel') || undefined
  const l = sel ? q.get('l') : null
  const layer = l === null ? undefined : layerOf(/^[1-4]$/.test(l) ? Number(l) : 0)
  const m = layer === 4 ? /^([1-9]\d*)-([1-9]\d*)$/.exec(q.get('at') ?? '') : null
  const at = m && Number(m[2]) >= Number(m[1]) ? { start: Number(m[1]), end: Number(m[2]) } : undefined
  return { page, project: project ? decode(project) : undefined, g: q.get('g') ?? undefined, m: q.get('m') ?? undefined, sel, layer, at }
}

export function hashOf(r: Route): string {
  const path = WITH_PROJECT.includes(r.page) && r.project ? `${r.page}/${encodeURIComponent(r.project)}` : r.page
  const l = r.sel && r.layer ? layerOf(r.layer) : undefined
  const q = [r.g && `g=${encodeURIComponent(r.g)}`, r.m && `m=${encodeURIComponent(r.m)}`, r.sel && `sel=${encodeURIComponent(r.sel)}`, l && `l=${l}`, l === 4 && validRange(r.at) && `at=${r.at.start}-${r.at.end}`].filter(Boolean).join('&')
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
