// THROWAWAY prototype for ST-45 (v2). Reads are real (/api), actions and everything stubbed are fake.
import * as Dialog from '@radix-ui/react-dialog'
import * as Popover from '@radix-ui/react-popover'
import { Pin, NotebookPen, Bell, BookOpen, CalendarDays, ChevronLeft, ListChecks, SquareTerminal, CheckCircle2, ChevronRight, Fingerprint, GitPullRequest, Inbox, LayoutGrid, LogOut, Settings as Cog, TerminalSquare, X, XCircle } from 'lucide-react'
import { useEffect, useState } from 'react'
import { NOTIFS, PROJECTS, waits } from './data'
import { GestureDrawer } from './screens/GestureDrawer'
import { Knowledge } from './screens/Knowledge'
import { Overview } from './screens/Overview'
import { ProjectHome } from './screens/ProjectHome'
import { Prs } from './screens/Prs'
import { SessionsSheet } from './screens/Sessions'
import { NewTaskDialog, Progress } from './screens/Progress'
import { StoryScreen } from './screens/Story'
import { LevelCount, useLevels } from './screens/Levels'
import { CaptureDialog, Inbox as InboxScreen } from './screens/Inbox'
import { PrSheet } from './screens/Prs'
import { Settings } from './screens/Settings'
import { TerminalDock } from './screens/Terminals'
import { Today } from './screens/Today'
import { StoreProvider, useStore, type Page } from './store'
import { Button, cx, ProjectTag } from './ui'

document.documentElement.dataset.theme = localStorage.getItem('theme') ?? 'light'
document.documentElement.dataset.font = localStorage.getItem('font') ?? 'inter'

export default function App() {
  return <StoreProvider><Shell /></StoreProvider>
}

const PAGE_NAME: Record<Page, string> = { home: 'Overview', today: 'Today', prs: 'Pull requests', knowledge: 'Knowledge', progress: 'Progress', story: 'Story', inbox: 'Inbox', settings: 'Settings' }

function Shell() {
  const s = useStore()
  useEffect(() => {
    const k = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement
      if (e.key.toLowerCase() === 'f' && !e.metaKey && !e.ctrlKey && !e.altKey && !el.closest('input, textarea, select, .xterm, [contenteditable]')) { e.preventDefault(); s.setCapture(true) }
    }
    addEventListener('keydown', k); return () => removeEventListener('keydown', k)
  }, [s])
  const screen = s.page === 'home' ? (s.project ? <ProjectHome /> : <Overview />)
    : s.page === 'today' ? <Today /> : s.page === 'prs' ? <Prs /> : s.page === 'knowledge' ? <Knowledge /> : s.page === 'progress' ? <Progress /> : s.page === 'story' ? <StoryScreen /> : s.page === 'inbox' ? <InboxScreen /> : <Settings />
  return (
    <div className="flex h-screen overflow-hidden">
      <Sidebar />
      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar />
        <main className="flex-1 overflow-y-auto">
          {s.err && <div className="mx-8 mt-4 flex items-center gap-2 rounded-lg border border-rose-200 bg-rose-50 px-3 py-2 text-rose-800"><XCircle className="size-4" />The local service does not answer. What you see is the last known state, not live; actions wait until it answers. <span className="text-xs opacity-70">({s.err})</span></div>}
          <div className="mx-auto max-w-[1320px] px-8 py-6">{screen}</div>
        </main>
        <TerminalDock />
      </div>
      <GestureDrawer />
      <SessionsSheet />
      <NewTaskDialog />
      <PrSheet />
      <CaptureDialog />
      <TouchIdPrompt />
      <Annotations />
      {s.toast && (
        <div role="status" aria-live="polite" className="fixed bottom-5 left-1/2 z-[60] flex -translate-x-1/2 items-center gap-2 rounded-lg bg-zinc-900 px-4 py-2.5 text-sm text-white shadow-xl anim-fade">
          {s.toast.tone === 'ok' ? <CheckCircle2 className="size-4 text-emerald-400" /> : s.toast.tone === 'err' ? <XCircle className="size-4 text-rose-400" /> : null}{s.toast.text}<span title="Prototype: nothing ran. The real product shows pending, applied or error from the server." className="ml-1 rounded bg-white/15 px-1 text-[10px] font-semibold uppercase tracking-wide">simulated</span>
        </div>
      )}
    </div>
  )
}

function NavItem({ icon: I, label, active, count, onClick, indent, badge }: { icon: typeof Inbox; label: string; active: boolean; count?: number; onClick: () => void; indent?: boolean; badge?: React.ReactNode }) {
  return (
    <button onClick={onClick} title={label} className={cx('flex h-8 w-full items-center gap-2.5 rounded-md px-2 text-left text-[13px] cursor-pointer', indent && 'pl-7 c-indent',
      active ? 'bg-zinc-200/70 font-medium text-zinc-900' : 'text-zinc-600 hover:bg-zinc-100 hover:text-zinc-900')}>
      <I className="size-4 shrink-0 opacity-80" /><span className="hide-c flex-1 truncate">{label}</span>
      {badge ? <span className="hide-c">{badge}</span> : (!!count && <span className="hide-c rounded-full bg-zinc-100 px-1.5 py-px text-[11px] font-semibold tabular-nums text-zinc-900 ring-1 ring-zinc-300">{count}</span>)}
    </button>
  )
}

function Sidebar() {
  const s = useStore()
  const lv = useLevels()
  const on = (p: Page, proj: string | null) => s.page === p && s.project === proj
  return (
    // folds to icons while a side panel is open, so the page behind keeps its width
    <aside data-c={s.gesture || s.prId || s.sessionsOpen ? '1' : '0'} className="flex w-60 shrink-0 flex-col border-r border-zinc-200 bg-zinc-50/80 px-3 py-3 transition-[width] data-[c=1]:w-14 data-[c=1]:px-1.5">
      <div className="mb-4 flex items-center gap-2 px-2 pt-1">
        <div className="grid size-7 place-items-center rounded-lg bg-zinc-900 text-sm font-bold text-white">A</div>
        <span className="hide-c font-semibold tracking-tight">Arbitre</span>
      </div>
      <nav className="space-y-0.5">
        <NavItem icon={LayoutGrid} label="Overview" active={on('home', null)} onClick={() => s.go('home', null)} />
        <NavItem icon={CalendarDays} label="Today" active={on('today', null)} onClick={() => s.go('today', null)} />
        <NavItem icon={GitPullRequest} label="Pull requests" active={on('prs', null)} badge={<LevelCount levels={s.prs.map(lv.ofPr)} />} onClick={() => s.go('prs', null)} />
        <NavItem icon={BookOpen} label="Knowledge" active={on('knowledge', null)} onClick={() => s.go('knowledge', null)} />
        <NavItem icon={NotebookPen} label="Inbox" active={on('inbox', null)} count={s.frictions.filter((f) => f.status === 'new').length} onClick={() => s.go('inbox', null)} />
      </nav>
      <p className="hide-c mt-6 mb-1 px-2 text-[11px] font-medium uppercase tracking-wider text-zinc-500">Projects</p>
      <nav className="space-y-0.5">
        {PROJECTS.map((p) => {
          const active = s.project === p.id
          return (
            <div key={p.id}>
              <button onClick={() => s.go('home', p.id)} className={cx('flex h-8 w-full items-center gap-2.5 rounded-md px-2 text-[13px] cursor-pointer',
                active && s.page === 'home' ? 'bg-zinc-200/70 font-medium' : 'text-zinc-700 hover:bg-zinc-100')}>
                <ChevronRight className={cx('size-3.5 text-zinc-500 transition-transform', active && 'rotate-90')} />
                <span title={p.name} className={cx('size-2.5 shrink-0 rounded-sm', p.color)} /><span className="hide-c flex-1 text-left">{p.name}</span>
                <span className="hide-c"><LevelCount levels={s.open.filter((g) => g.project === p.id).map(lv.ofGesture)} /></span>
              </button>
              {active && (
                <div className="space-y-0.5 py-0.5">
                  <NavItem indent icon={Inbox} label="Needs you" active={on('home', p.id)} onClick={() => s.go('home', p.id)} />
                  <NavItem indent icon={ListChecks} label="Progress" active={on('progress', p.id)} onClick={() => s.go('progress', p.id)} />
                  <NavItem indent icon={CalendarDays} label="Today" active={on('today', p.id)} onClick={() => s.go('today', p.id)} />
                  <NavItem indent icon={GitPullRequest} label="Pull requests" active={on('prs', p.id)} onClick={() => s.go('prs', p.id)} />
                  <NavItem indent icon={BookOpen} label="Knowledge" active={on('knowledge', p.id)} onClick={() => s.go('knowledge', p.id)} />
                </div>
              )}
            </div>
          )
        })}
      </nav>
      <div className="mt-auto space-y-0.5">
        <NavItem icon={SquareTerminal} label="Terminals" active={s.dockOpen} count={s.terms.length} onClick={() => s.terms.length ? s.setDockOpen(!s.dockOpen) : s.openTerminal({ title: s.project ?? 'home', cwd: s.project ? `~/work/${s.project}` : '~', project: s.project })} />
        <NavItem icon={Cog} label="Settings" active={s.page === 'settings'} onClick={() => s.go('settings', null)} />
      </div>
    </aside>
  )
}

function TopBar() {
  const s = useStore()
  const waiting = s.sessions.filter((x) => waits(x.state) && (!s.project || x.project === s.project)).length
  return (
    <header className="flex h-12 shrink-0 items-center gap-3 border-b border-zinc-200 bg-white px-5">
      {s.depth > 0 && <button onClick={() => history.back()} title={`Back to ${s.labels.current[s.depth - 1] ?? 'where you were'}`}
        className="flex h-7 max-w-[220px] shrink-0 items-center gap-1 rounded-md border border-zinc-200 pr-2.5 pl-1.5 text-xs text-zinc-600 hover:bg-zinc-50 hover:text-zinc-900 cursor-pointer">
        <ChevronLeft className="size-3.5 shrink-0" /><span className="truncate">{s.labels.current[s.depth - 1] ?? 'Back'}</span></button>}
      <div className="flex min-w-0 flex-1 items-center gap-1.5 text-[13px]">
        <button className="text-zinc-500 hover:text-zinc-900 cursor-pointer" onClick={() => s.go('home', null)}>All projects</button>
        {s.project && <><ChevronRight className="size-3.5 text-zinc-300" />
          <button className="flex items-center gap-1 rounded-md px-1 py-0.5 font-medium hover:bg-zinc-100 cursor-pointer" onClick={() => s.go('home')}><ProjectTag p={s.project} /></button>
          <button aria-label="Leave project" title="Leave this project" className="rounded p-0.5 text-zinc-500 hover:bg-zinc-100 hover:text-zinc-700 cursor-pointer" onClick={() => s.setProject(null)}><X className="size-3.5" /></button></>}
        {s.page === 'story' && s.project && <><ChevronRight className="size-3.5 text-zinc-300" /><button className="text-zinc-500 hover:text-zinc-900 cursor-pointer" onClick={() => s.go('progress')}>Progress</button></>}
        {!(s.page === 'home') && <><ChevronRight className="size-3.5 text-zinc-300" /><span className="font-medium text-zinc-900">{s.page === 'story' ? s.storyId : PAGE_NAME[s.page]}</span></>}
      </div>
      {s.presence ? (
        <span data-ann="window" title={`Merges and approvals need no touch for ${s.presence} min. Critical targets (${s.criticalTargets.join(', ')}) still ask Touch ID every time.`} className="flex h-7 items-center gap-1.5 rounded-full bg-emerald-50 pr-1 pl-2.5 text-xs font-medium whitespace-nowrap text-emerald-800 ring-1 ring-emerald-200">
          <Fingerprint className="size-3.5" />Touch ID window · {s.presence} min · critical still asks
          <button aria-label="Close the Touch ID window" title="Close the window now" onClick={() => s.setPresence(0)} className="grid size-5 place-items-center rounded-full hover:bg-emerald-100 cursor-pointer"><X className="size-3" /></button>
        </span>
      ) : (
        <button data-ann="window" onClick={s.openWindow} title="Opening the window always asks Touch ID"
          className="flex h-7 items-center gap-1.5 rounded-full bg-zinc-50 px-2.5 text-xs font-medium whitespace-nowrap text-zinc-600 ring-1 ring-zinc-200 hover:bg-zinc-100 cursor-pointer">
          <Fingerprint className="size-3.5" />Touch ID window closed
        </button>
      )}
      <PinChip />
      <Button v="ghost" size="sm" onClick={() => s.openSessions()}><TerminalSquare className="size-4" />Sessions{waiting > 0 && <span className="rounded-full bg-amber-100 px-1.5 text-[11px] text-amber-800">{waiting} waiting</span>}</Button>
      <button aria-label="Terminals" title="Terminals" onClick={() => s.terms.length ? s.setDockOpen(!s.dockOpen) : s.openTerminal({ title: s.project ?? 'home', cwd: s.project ? `~/work/${s.project}` : '~', project: s.project })}
        className={cx('relative grid size-8 place-items-center rounded-md hover:bg-zinc-100 cursor-pointer', s.dockOpen ? 'bg-zinc-100 text-zinc-900' : 'text-zinc-600')}>
        <SquareTerminal className="size-4" />{s.terms.length > 0 && <span className="absolute top-0.5 right-0.5 grid h-3.5 min-w-3.5 place-items-center rounded-full bg-zinc-800 px-0.5 text-[9px] font-semibold text-white">{s.terms.length}</span>}
      </button>
      <button aria-label="Note a friction (F)" title="Note a friction or a need (F)" onClick={() => s.setCapture(true)} className="grid size-8 place-items-center rounded-md text-zinc-600 hover:bg-zinc-100 cursor-pointer"><NotebookPen className="size-4" /></button>
      <Notifications />
      <Avatar />
    </header>
  )
}

function Notifications() {
  const s = useStore()
  const [read, setRead] = useState<string[]>([])
  const muted = s.mutedKinds
  const [open, setOpen] = useState(false)
  const items = NOTIFS.filter((n) => !muted.includes(n.kind))
  const unread = items.filter((n) => !read.includes(n.id)).length
  const follow = (n: (typeof NOTIFS)[number]) => {
    setRead((r) => [...r, n.id]); setOpen(false)
    if (n.target.type === 'prs') return s.go('prs', n.project)
    if (n.target.type === 'session') return s.openSessions(n.target.id)
    const t = n.target.match; const g = s.all.find((x) => x.title.toLowerCase().includes(t))
    s.go('home', n.project); if (g) s.openGesture(g.id)
  }
  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger asChild>
        <button aria-label="Notifications" className="relative grid size-8 place-items-center rounded-md text-zinc-600 hover:bg-zinc-100 cursor-pointer">
          <Bell className="size-4" />{unread > 0 && <span className="absolute top-1 right-1 grid h-4 min-w-4 place-items-center rounded-full bg-rose-500 px-1 text-[10px] font-semibold text-white">{unread}</span>}
        </button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content align="end" sideOffset={8} className="z-50 w-[400px] rounded-xl border border-zinc-200 bg-white shadow-xl anim-fade">
          <div className="flex items-center justify-between border-b border-zinc-100 px-4 py-2.5">
            <span className="font-semibold">Notifications</span>
            <button className="text-xs text-zinc-500 hover:text-zinc-900 cursor-pointer" onClick={() => setRead(NOTIFS.map((n) => n.id))}>Mark all as read</button>
          </div>
          <ul className="max-h-[420px] divide-y divide-zinc-100 overflow-y-auto">
            {items.map((n) => (
              <li key={n.id} className="group flex gap-3 px-4 py-3 hover:bg-zinc-50">
                <span className={cx('mt-1.5 size-2 shrink-0 rounded-full', read.includes(n.id) ? 'bg-transparent' : 'bg-indigo-500')} />
                <button className="min-w-0 flex-1 text-left cursor-pointer" onClick={() => follow(n)}>
                  <p className="text-[11px] font-medium uppercase tracking-wide text-zinc-500">{n.kind}</p>
                  <p className="text-[13px] text-zinc-900">{n.text}</p>
                  <p className="mt-0.5 flex items-center gap-2 text-xs text-zinc-500"><ProjectTag p={n.project} />· {n.when} ago</p>
                </button>
                <button className="self-start text-[11px] text-zinc-500 opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 focus-visible:opacity-100 hover:text-zinc-700 cursor-pointer" onClick={() => { s.setMuted([...muted, n.kind]); s.say(`Muted: “${n.kind}”. Turn it back on in Settings › Notifications.`) }}>Mute this kind</button>
              </li>
            ))}
            {items.length === 0 && <li className="px-4 py-8 text-center text-zinc-500">You are all caught up.</li>}
          </ul>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  )
}

function Avatar() {
  const s = useStore()
  return (
    <Popover.Root>
      <Popover.Trigger asChild>
        <button aria-label="Your profile" className="grid size-8 place-items-center rounded-full bg-gradient-to-br from-indigo-500 to-violet-500 text-xs font-semibold text-white ring-2 ring-white hover:ring-indigo-100 cursor-pointer">QH</button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content align="end" sideOffset={8} className="z-50 w-72 rounded-xl border border-zinc-200 bg-white p-1.5 shadow-xl anim-fade">
          <div className="flex items-center gap-3 px-2.5 py-2">
            <div className="grid size-9 place-items-center rounded-full bg-gradient-to-br from-indigo-500 to-violet-500 text-sm font-semibold text-white">QH</div>
            <div><p className="font-medium">Quentin</p><p className="text-xs text-zinc-500">Pilot · this Mac</p></div>
          </div>
          <div className="my-1 h-px bg-zinc-100" />
          <ThemePicker />
          <div className="my-1 h-px bg-zinc-100" />
          <Popover.Close asChild><button className="flex w-full items-center gap-2 rounded-md px-2.5 py-1.5 text-left hover:bg-zinc-100 cursor-pointer" onClick={() => s.go('settings', null)}><Cog className="size-4 text-zinc-500" />Settings</button></Popover.Close>
          <Popover.Close asChild><button className="flex w-full items-center gap-2 rounded-md px-2.5 py-1.5 text-left hover:bg-zinc-100 cursor-pointer" onClick={() => s.setPresence(0)}><LogOut className="size-4 text-zinc-500" />Close the Touch ID window</button></Popover.Close>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  )
}

const THEMES = [['light', 'Light', '#ffffff', '#4f46e5'], ['tokyo', 'Tokyo Night', '#1a1b26', '#7aa2f7'], ['dracula', 'Dracula', '#282a36', '#bd93f9'], ['solarized', 'Solarized', '#fdf6e3', '#268bd2']]
const FONTS = [['inter', 'Inter'], ['jetbrains', 'JetBrains Mono'], ['plex', 'IBM Plex'], ['system', 'System']]
const pref = (k: string, d: string) => localStorage.getItem(k) ?? d

function ThemePicker() {
  const [theme, setTheme] = useState(() => pref('theme', 'light'))
  const [font, setFont] = useState(() => pref('font', 'inter'))
  useEffect(() => { document.documentElement.dataset.theme = theme; localStorage.setItem('theme', theme) }, [theme])
  useEffect(() => { document.documentElement.dataset.font = font; localStorage.setItem('font', font) }, [font])
  return (
    <div className="space-y-2 px-2.5 py-1.5">
      <p className="text-[11px] font-medium uppercase tracking-wider text-zinc-500">Theme</p>
      <div className="grid grid-cols-4 gap-1.5">{THEMES.map(([id, label, bg, accent]) => (
        <button key={id} onClick={() => setTheme(id)} title={label} className={cx('flex flex-col items-center gap-1 rounded-md p-1 text-[10px] cursor-pointer', theme === id ? 'ring-2 ring-indigo-500' : 'hover:bg-zinc-100')}>
          <span className="flex h-7 w-full items-end gap-0.5 rounded border border-zinc-200 p-1" style={{ background: bg }}><span className="h-2 w-2 rounded-sm" style={{ background: accent }} /><span className="h-1 flex-1 rounded-sm opacity-40" style={{ background: accent }} /></span>
          <span className="truncate text-zinc-600">{label}</span>
        </button>))}</div>
      <p className="pt-1 text-[11px] font-medium uppercase tracking-wider text-zinc-500">Font</p>
      <div className="grid grid-cols-2 gap-1">{FONTS.map(([id, label]) => (
        <button key={id} onClick={() => setFont(id)} className={cx('rounded-md px-2 py-1 text-left text-xs cursor-pointer', font === id ? 'bg-zinc-900 text-white' : 'text-zinc-600 hover:bg-zinc-100')}>{label}</button>))}</div>
    </div>
  )
}

function TouchIdPrompt() {
  const s = useStore()
  const t = s.touch
  if (!t) return null
  return (
    <Dialog.Root open onOpenChange={(o) => !o && s.closeTouch()}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-[90] bg-zinc-900/40 anim-fade" />
        <Dialog.Content data-ann="touchid" aria-describedby={undefined} className="fixed top-1/2 left-1/2 z-[91] w-[380px] -translate-x-1/2 -translate-y-1/2 rounded-2xl bg-white p-6 text-center shadow-2xl anim-fade">
          <div className={cx('mx-auto grid size-16 place-items-center rounded-full', t.critical ? 'bg-rose-50 text-rose-600' : 'bg-indigo-50 text-indigo-600')}><Fingerprint className="size-9" /></div>
          <Dialog.Title className="mt-3 text-lg font-semibold">{t.critical ? 'Touch ID required again' : 'Touch ID'}</Dialog.Title>
          <p className="mt-1 text-[13px] text-zinc-600">{t.why}</p>
          {t.critical && <p className="mt-3 rounded-lg bg-rose-50 px-3 py-2 text-left text-xs text-rose-800 ring-1 ring-rose-200">“{t.critical}” is a critical target (Settings › Safety): Touch ID is asked for every go on it, even while the Touch ID window is open.</p>}
          {!t.critical && <p className="mt-3 text-xs text-zinc-500">Opens the Touch ID window for 15 min: merges and approvals inside it need no touch.</p>}
          <div className="mt-5 flex justify-center gap-2">
            <Button v="ghost" onClick={s.closeTouch}>Cancel</Button>
            <Button v={t.critical ? 'risky' : 'primary'} onClick={() => { s.closeTouch(); t.then() }}><Fingerprint className="size-4" />Touch the sensor (simulated)</Button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}

// Screenshot annotations: #ann=key1,key2 draws numbered markers on [data-ann=key] elements, numbered in that order.
function Annotations() {
  const keys = new URLSearchParams(location.hash.slice(1)).get('ann')?.split(',') ?? []
  const [, tick] = useState(0)
  useEffect(() => { if (!keys.length) return; let f = 0; const loop = () => { tick((n) => n + 1); f = requestAnimationFrame(loop) }; f = requestAnimationFrame(loop); const r = () => tick((n) => n + 1); addEventListener('resize', r); return () => { cancelAnimationFrame(f); removeEventListener('resize', r) } }, [keys.length])
  if (!keys.length) return null
  return <>{keys.map((k, i) => {
    const el = document.querySelector(`[data-ann="${k}"]`)
    if (!el) return null
    const r = el.getBoundingClientRect()
    // inside a footer stuck to the viewport bottom: anchor to the bottom (headless resizes after layout)
    const st = el.closest('.sticky')?.getBoundingClientRect()
    const pos = st && Math.abs(st.bottom - innerHeight) < 2 ? { bottom: innerHeight - r.top - 20, left: Math.max(2, r.left - 30) } : { top: Math.max(2, r.top - 4), left: Math.max(2, r.left - 30) }
    return <span key={k} className="pointer-events-none fixed z-[200] grid size-6 place-items-center rounded-full bg-fuchsia-600 text-xs font-bold text-white shadow-lg ring-2 ring-white" style={pos}>{i + 1}</span>
  })}</>
}

// Requests with sub-steps still open: pinned in the top bar until done or closed.
function PinChip() {
  const s = useStore()
  const pins = s.project ? s.pinned.filter((g) => g.project === s.project) : s.pinned
  if (!pins.length) return null
  const prog = (g: (typeof pins)[number]) => { const c = s.checklistOf(g)!; return `${c.filter((x) => x.done).length}/${c.length}` }
  return (
    <Popover.Root>
      <Popover.Trigger asChild>
        <button data-ann="pin" title="In progress for you" className="flex h-7 max-w-[260px] items-center gap-1.5 rounded-full bg-violet-50 px-2.5 text-xs font-medium text-violet-800 ring-1 ring-violet-200 hover:bg-violet-100 cursor-pointer">
          <Pin className="size-3.5 shrink-0" /><span className="tabular-nums">{prog(pins[0])}</span><span className="truncate">{pins[0].title}</span>{pins.length > 1 && <span className="shrink-0 rounded-full bg-violet-200 px-1.5">+{pins.length - 1}</span>}
        </button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content align="end" sideOffset={8} className="z-50 w-80 rounded-xl border border-zinc-200 bg-white p-1.5 shadow-xl anim-fade">
          <p className="px-2.5 pt-1.5 pb-1 text-[11px] font-medium uppercase tracking-wider text-zinc-500">In progress for you</p>
          {pins.map((g) => (
            <Popover.Close asChild key={g.id}><button onClick={() => { s.go('home', g.project); s.openGesture(g.id) }} className="flex w-full items-center gap-2 rounded-md px-2.5 py-2 text-left hover:bg-zinc-100 cursor-pointer">
              <span className="font-mono text-xs tabular-nums text-violet-700">{prog(g)}</span><span className="min-w-0 flex-1 truncate text-[13px]">{g.title}</span><ProjectTag p={g.project} /></button></Popover.Close>))}
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  )
}
