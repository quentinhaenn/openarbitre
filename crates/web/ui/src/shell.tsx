// The shell parts (ST-203 R-45..R-52, R-60..R-62): Places (rail or bar), More menu, Work tabs, status line, live region.
import { useCallback, createContext, useContext, useEffect, useId, useRef, useState, useSyncExternalStore, type Dispatch, type ReactNode, type SetStateAction } from 'react'
import { inboxNew, reviewBadge } from './counters.ts'
import { NEEDS, toFrictions } from './inbox.ts'
import { Rune } from './marks.tsx'
import { href, PAGE_TITLE, PLACE_ENTRY, PLACE_LABEL, PLACE_OF, PLACES, useRoute, WORK_TABS, type Page, type Place } from './route.ts'
import { useScope } from './scope.ts'
import { useLastRead, useProjects, useReviewCounts, useStore } from './store.tsx'
import { cx, LevelCount } from './ui.tsx'

/** The one writer of the single `[data-live-region]`; the toast and the fixture actions go through it. */
export const Announce = createContext<(text: string) => void>(() => {})
export const useAnnounce = () => useContext(Announce)

/** Where the one agent panel is open (R-47: at most one); each opener refocuses its button when it closes. */
export type AgentAt = 'status' | 'frame' | null
export const AgentSlot = createContext<{ at: AgentAt; set: Dispatch<SetStateAction<AgentAt>> }>({ at: null, set: () => {} })
export const useAgent = () => useContext(AgentSlot)

const ENTRY = 'flex min-h-11 min-w-[72px] items-center gap-2 text-sm max-md:flex-1 max-md:flex-col max-md:justify-center'
const MENU_ITEM = 'flex w-full items-center gap-2 px-2.5 py-1.5 text-left text-sm'
const MORE: [Page, string][] = [['settings', 'Settings'], ['inbox', 'Inbox'], ['scenarios', 'Scenarios'], ['agenda', 'Agenda'], ['projects', 'Projects']]

/** Review: waiting for you in amber, open non-draft in grey (counters.ts). */
function ReviewBadge() {
  const b = reviewBadge(useReviewCounts())
  if (b.waiting === null && b.open === null) return null
  return (
    <span aria-label={b.label} title={b.label} className="inline-flex items-center gap-1 text-xs font-medium tabular-nums">
      {b.waiting !== null && <span className="rounded-full bg-attention/15 px-1.5 py-px text-attention ring-1 ring-attention/40">{b.waiting}</span>}
      {b.open !== null && <span className="rounded-full bg-surface px-1.5 py-px ring-1 ring-line-strong">{b.open}</span>}
    </span>
  )
}

function InboxCount() {
  const { can } = useStore()
  const pr = useProjects()
  const inbox = useLastRead('inbox.list', { status: 'all' })
  const [scope] = useScope()
  const n = can(NEEDS).real && inbox?.ok ? inboxNew(toFrictions(inbox.data), scope, (p) => pr.data?.projects.find((x) => x.name === p)?.environment || undefined) : 0
  return n > 0 ? <span className="rounded-full bg-surface px-1.5 py-px text-xs font-medium tabular-nums ring-1 ring-line-strong">{n}</span> : null
}

/** The one `nav[aria-label="Places"]`: four places and the More menu; rail or bar by CSS. */
export function Places({ onTerminals }: { onTerminals: () => void }): ReactNode {
  const r = useRoute()
  const { cards } = useStore()
  const here = PLACE_OF[r.page]
  const count: Partial<Record<Place, ReactNode>> = {
    needs: <LevelCount critical={cards.filter((c) => c.critical).length} total={cards.length} />,
    work: <ReviewBadge />,
  }
  return (
    <nav aria-label="Places" data-place={here} className="flex shrink-0 gap-1 border-line bg-sidebar p-2 md:w-48 md:flex-col md:border-r max-md:fixed max-md:inset-x-0 max-md:bottom-0 max-md:z-40 max-md:border-t">
      <span data-brand className="hidden"><img src="/anvil-mark.svg" alt="" width="20" height="20" /><span>Anvil</span></span>
      {PLACES.map((p) => {
        const entry = PLACE_ENTRY[p]
        const cur = here === p ? ('page' as const) : undefined
        if (!entry) return <More key={p} current={cur} onTerminals={onTerminals} />
        return (
          <a key={p} href={href({ page: entry, project: r.project })} aria-current={cur} title={PLACE_LABEL[p]} className={ENTRY}>
            <Rune id={p} />
            <span>{PLACE_LABEL[p]}</span>
            {count[p]}
            {cur && <i data-place-bar aria-hidden="true" />}
          </a>
        )
      })}
    </nav>
  )
}

/** The More button and its menu: a menu of pages, not a place; Esc closes it and returns the focus. */
function More({ current, onTerminals }: { current?: 'page'; onTerminals: () => void }) {
  const [open, setOpen] = useState(false)
  const btn = useRef<HTMLButtonElement>(null)
  const box = useRef<HTMLDivElement>(null)
  const initialFocus = useRef<number | null>(null)
  const id = useId()
  const items = () => [...(box.current?.querySelectorAll<HTMLElement>('[role=menuitem]') ?? [])]
  useEffect(() => {
    if (!open) return
    if (initialFocus.current !== null) {
      items().at(initialFocus.current)?.focus()
      initialFocus.current = null
    }
    const away = (e: MouseEvent) => !box.current?.contains(e.target as Node) && setOpen(false)
    const esc = (e: KeyboardEvent) => { if (e.key === 'Escape' && !e.defaultPrevented) (setOpen(false), btn.current?.focus()) } // focus may be on body after a mouse open (Safari)
    addEventListener('mousedown', away)
    addEventListener('keydown', esc)
    return () => (removeEventListener('mousedown', away), removeEventListener('keydown', esc))
  }, [open])
  const key = (e: React.KeyboardEvent) => {
    if (open && e.key === 'Escape') {
      e.preventDefault()
      setOpen(false)
      btn.current?.focus()
      return
    }
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp' && !(open && (e.key === 'Home' || e.key === 'End'))) return
    e.preventDefault()
    if (!open) {
      initialFocus.current = e.key === 'ArrowDown' ? 0 : -1
      setOpen(true)
      return
    }
    const all = items()
    const i = all.indexOf(document.activeElement as HTMLElement)
    if (e.key === 'Home') all[0]?.focus()
    if (e.key === 'End') all.at(-1)?.focus()
    if (e.key === 'ArrowDown') all[(i + 1) % all.length]?.focus()
    if (e.key === 'ArrowUp') all.at(i <= 0 ? -1 : i - 1)?.focus()
  }
  return (
    <div ref={box} onBlur={e => { if (e.relatedTarget && !e.currentTarget.contains(e.relatedTarget)) setOpen(false) }} onKeyDown={key} className="relative max-md:flex-1">
      <button ref={btn} type="button" title={PLACE_LABEL.more} aria-haspopup="menu" aria-expanded={open} aria-controls={id} aria-current={current} onClick={() => setOpen(!open)} className={cx(ENTRY, 'w-full cursor-pointer')}>
        <Rune id="more" />
        <span>{PLACE_LABEL.more}</span>
      </button>
      {open && (
        <div id={id} role="menu" aria-label="More" className="absolute bottom-full left-0 z-40 mb-1 w-48 rounded-lg bg-surface p-1 shadow-pop ring-1 ring-line-strong">
          {MORE.map(([page, label]) => (
            <a key={page} role="menuitem" href={href({ page })} onClick={() => setOpen(false)} className={MENU_ITEM}>
              <span className="flex-1">{label}</span>
              {page === 'inbox' && <InboxCount />}
            </a>
          ))}
          <button type="button" role="menuitem" onClick={() => (setOpen(false), onTerminals())} className={cx(MENU_ITEM, 'cursor-pointer')}>Terminals</button>
        </div>
      )}
    </div>
  )
}

const TAB_LABEL: Partial<Record<Page, string>> = { review: 'Review', agents: 'Agents', roadmap: 'Roadmap' }

/** The tab strip of the Work place; shown only on its pages. */
export function WorkTabs(): ReactNode {
  const r = useRoute()
  if (PLACE_OF[r.page] !== 'work') return null
  return (
    <nav aria-label="Work" className="flex gap-1 px-8 pt-4 text-sm">
      {WORK_TABS.map((p) => (
        <a key={p} href={href({ page: p, project: r.project })} aria-current={r.page === p ? 'page' : undefined} className="rounded-md px-3 py-1.5">
          {TAB_LABEL[p] ?? PAGE_TITLE[p]}
        </a>
      ))}
    </nav>
  )
}

/** Three things only: service state, the fixture word, the Agent button (R-46). */
export function StatusLine({ fixture, onAgent, agentOpen, children }: { fixture: boolean; onAgent: () => void; agentOpen: boolean; children?: ReactNode }): ReactNode {
  const { conn } = useStore()
  const btn = useRef<HTMLButtonElement>(null)
  const was = useRef(false)
  const { at } = useAgent()
  useEffect(() => {
    if (was.current && !agentOpen && at === null) btn.current?.focus()
    was.current = agentOpen
  }, [agentOpen, at])
  return (
    <div data-status-line data-conn={conn} className="flex shrink-0 items-center gap-4 border-t border-line px-5 py-1.5 text-sm text-soft max-md:mb-14">
      <span>{conn === 'live' ? 'Local service: answering' : 'Local service: not answering'}</span>
      {fixture && <span>Fixture data</span>}
      <div className="ml-auto flex items-center gap-2 max-md:hidden">{children}</div>
      <button ref={btn} type="button" aria-expanded={agentOpen} onClick={onAgent} className="cursor-pointer max-md:ml-auto rounded-md px-2 py-1 text-ink">Agent</button>
    </div>
  )
}

export function LiveRegion({ text }: { text: string }): ReactNode {
  return <div data-live-region role="status" aria-live="polite" className="sr-only">{text}</div>
}

const NARROW = '(max-width: 767px)'
/** Whether the window matches `query`, followed across resizes. */
export function useMedia(query: string): boolean {
  const watch = useCallback((f: () => void) => {
    const m = matchMedia(query)
    m.addEventListener('change', f)
    return () => m.removeEventListener('change', f)
  }, [query])
  return useSyncExternalStore(watch, () => matchMedia(query).matches)
}
/** True below the 768 px breakpoint: the Inspect panel is then not rendered at all. */
export const useNarrow = (): boolean => useMedia(NARROW)
