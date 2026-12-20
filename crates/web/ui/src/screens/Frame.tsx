import { createContext, useContext, useEffect, useLayoutEffect, useRef, type MouseEvent, type ReactNode } from 'react'
import { LAYERS, openLayer, rememberLayer, showInSource, type Layer, type Range } from '../frame.ts'
import { go, hashOf, useRoute } from '../route.ts'
import { useAgent, useNarrow } from '../shell.tsx'
import { cx } from '../ui.tsx'
import { AgentPanel } from './AgentPanel.tsx'

export type FrameProps = {
  id: string
  title: string
  status: ReactNode
  actions: ReactNode
  fixture?: boolean
  layers: Record<Layer, ReactNode>
  inspect?: ReactNode
}

const FOCUSABLE = 'a[href], button:not([disabled])'
type Saved = { scroll?: unknown; focus?: unknown } | null

/** The layer last shown per object, this session only (R-19). */
let memory: ReadonlyMap<string, Layer> = new Map()

const Ctx = createContext<(range: Range) => void>(() => {})
/** `Show in source` for content inside a frame: stores the way back, then opens layer 4 at `range` (R-58). */
export const useShowInSource = () => useContext(Ctx)

/** Generic object frame: sticky header, layer bar, scroll and focus memory in history.state, Inspect and agent slots (R-53..R-55, R-60, R-64). */
export function Frame({ id, title, status, actions, fixture, layers, inspect }: FrameProps): ReactNode {
  const r = useRoute()
  const narrow = useNarrow()
  const { at, set } = useAgent()
  const layer = openLayer(memory, id, r.layer)
  const root = useRef<HTMLElement>(null)
  const body = useRef<HTMLDivElement>(null)
  const talk = useRef<HTMLButtonElement>(null)
  const mounted = useRef(false)
  const wantHeading = useRef(false)
  const wasOpen = useRef(false)

  useEffect(() => {
    memory = rememberLayer(memory, id, layer)
  }, [id, layer])

  // Scroll and focus of the entry we arrive on: from its history state, else the top (R-55), the layer heading, or the title.
  useLayoutEffect(() => {
    const first = !mounted.current
    mounted.current = true
    const st = history.state as Saved
    if (body.current) body.current.scrollTop = typeof st?.scroll === 'number' ? st.scroll : 0
    const target =
      typeof st?.focus === 'number' ? root.current?.querySelectorAll<HTMLElement>(FOCUSABLE)[st.focus]
      : wantHeading.current && layer === 4 ? body.current?.querySelector<HTMLElement>('h2[tabindex="-1"]')
      : first ? root.current?.querySelector<HTMLElement>('h1')
      : undefined
    if (layer === 4) wantHeading.current = false
    target?.focus({ preventScroll: true })
  }, [id, layer])

  useEffect(() => {
    if (wasOpen.current && at === null) talk.current?.focus()
    wasOpen.current = at === 'frame'
  }, [at])
  useEffect(() => () => set((a) => (a === 'frame' ? null : a)), [set])

  // Before the browser leaves this entry: its scroll and the control that was used (R-55, R-60).
  const save = (e: MouseEvent) => {
    const hit = (e.target as HTMLElement).closest<HTMLElement>(FOCUSABLE)
    const list = [...(root.current?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? [])]
    history.replaceState({ ...(history.state ?? {}), scroll: body.current?.scrollTop ?? 0, focus: hit ? list.indexOf(hit) : undefined }, '')
  }
  const showSource = (range: Range) => {
    const s = showInSource({ layer, scroll: body.current?.scrollTop ?? 0 }, range)
    if (!s) return
    wantHeading.current = true
    go({ ...r, sel: id, layer: s.layer, at: s.at })
  }
  const toList = () => go({ ...r, sel: undefined, layer: undefined, at: undefined })

  return (
    <section ref={root} data-frame data-layer={layer} onClickCapture={save} className="relative min-w-0 flex-1 md:flex md:items-start md:gap-4">
      <button type="button" onClick={toList} className="min-h-11 cursor-pointer px-3 text-[13px] md:hidden">Back to list</button>
      <div className="leaf min-w-0 flex-1">
        <div ref={body} data-frame-body>
          <header data-frame-header className="sticky top-0 z-10 bg-surface px-5 py-3">
            {fixture && <p className="runhead"><span>Fixture</span></p>}
            <h1 tabIndex={-1} className="t-hero">{title}</h1>
            <p className="flex items-center gap-1.5 text-[13px]">{status}</p>
            <div className="flex flex-wrap gap-2 py-2">
              {actions}
              <button ref={talk} type="button" aria-expanded={at === 'frame'} onClick={() => set(at === 'frame' ? null : 'frame')} className="h-8 cursor-pointer rounded-md border border-line-strong bg-surface px-3 text-sm font-medium whitespace-nowrap">Talk to the agent</button>
            </div>
            <nav aria-label="Depth" className="flex gap-1 text-[13px]">
              {LAYERS.map(({ n, label }) => (
                <a key={n} href={hashOf({ ...r, sel: id, layer: n, at: undefined })} aria-current={n === layer ? 'true' : undefined} className={cx('flex min-h-9 items-center px-3', n === layer && 'font-medium')}>
                  {label}
                </a>
              ))}
            </nav>
          </header>
          {at === 'frame' && <div className="px-5 py-3"><AgentPanel onClose={() => set(null)} /></div>}
          <Ctx.Provider value={showSource}>
            <div className="px-5 py-4">{layers[layer]}</div>
          </Ctx.Provider>
        </div>
      </div>
      {!narrow && inspect && <aside data-inspect aria-label="Inspect" className="px-4 py-3">{inspect}</aside>}
    </section>
  )
}
