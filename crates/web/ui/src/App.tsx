// The shell: sidebar, top bar, banners, and the prompts that stand between a click and a pilot action.
import { Bell, BookOpen, CalendarDays, CheckCircle2, ChevronRight, Fingerprint, FolderPlus, GitPullRequest, Inbox, LayoutGrid, ListChecks, NotebookPen, Settings as Cog, SquareTerminal, TerminalSquare, User, X, XCircle } from 'lucide-react'
import { useEffect, useState, type ReactNode } from 'react'
import { hasSecret, list, str } from './api.ts'
import { isPinned, subsCount } from './card.ts'
import { inboxNew, projectWaiting, reviewBadge } from './counters.ts'
import { isCaptureKey, NEEDS, toFrictions } from './inbox.ts'
import { chipText, originNote } from './presence.ts'
import { href, useRoute, type Page } from './route.ts'
import { followRoute, useScope, type EnvFilter } from './scope.ts'
import { Capture, Inbox as InboxScreen } from './screens/Inbox.tsx'
import { Knowledge } from './screens/Knowledge.tsx'
import { NewProject } from './screens/NewProject.tsx'
import { Cockpit } from './screens/Cockpit.tsx'
import { Review } from './screens/Review.tsx'
import { Roadmap } from './screens/Roadmap.tsx'
import { Project } from './screens/Project.tsx'
import { SessionsScreen } from './screens/Sessions.tsx'
import { Settings } from './screens/Settings.tsx'
import { TerminalDock } from './screens/TerminalDock.tsx'
import { Agenda } from './screens/Agenda.tsx'
import { AgentBubble } from './screens/AgentPanel.tsx'
import { StoreProvider, useLastRead, useProjects, useRead, useReviewCounts, useStore } from './store.tsx'
import { Button, cx, LevelCount, Modal } from './ui.tsx'
import { UsageChips, useUsage, type Usage } from './UsageChips.tsx'

export default function App() {
  return (
    <StoreProvider>
      <Shell />
    </StoreProvider>
  )
}

const TITLE: Record<Page, string> = { cockpit: 'Cockpit', agenda: 'Agenda', review: 'Review', roadmap: 'Roadmap & C-TDD', knowledge: 'Knowledge', inbox: 'Inbox', projects: 'Projects', terminals: 'Terminals', agents: 'Agents', settings: 'Settings', project: 'Project', 'new-project': 'New project' }

function Shell() {
  const s = useStore()
  const r = useRoute()
  const note = originNote(location.origin)
  const usage = useUsage()
  const [dock, setDock] = useState(false)
  const [hidden, setHidden] = useState<string[]>([]) // banners hidden in this page; back after a reload
  const alerts = usage.greyed ? [] : (usage.view?.alerts ?? []).filter((a) => !hidden.includes(a.key))
  const screen: ReactNode = {
    cockpit: <Cockpit />,
    agenda: <Agenda />,
    review: <Review />,
    roadmap: <Roadmap />,
    knowledge: <Knowledge />,
    inbox: <InboxScreen />,
    projects: <ProjectsList />,
    terminals: <p className="text-zinc-600">Terminals open in the dock at the bottom.</p>,
    agents: <SessionsScreen />,
    settings: <Settings />,
    project: <Project />,
    'new-project': <NewProject />,
  }[r.page]
  return (
    <div className="flex h-dvh overflow-clip">
      <Sidebar dock={dock} onDock={() => setDock(!dock)} />
      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar usage={usage} />
        <main className="min-h-0 min-w-0 flex-1 overflow-x-hidden overflow-y-auto pb-24">
          {s.conn === 'down' && (
            <div role="alert" className="mx-8 mt-4 flex items-center gap-2 rounded-lg border border-rose-200 bg-rose-50 px-3 py-2 text-rose-900">
              <XCircle className="size-4" aria-hidden />
              The local service does not answer. What you see is the last known state, not live; actions wait until it answers.
            </div>
          )}
          {note && (
            <p role="alert" className="mx-8 mt-4 rounded-lg border border-amber-300 bg-amber-50 px-3 py-2 text-amber-900">
              {note}
            </p>
          )}
          {s.presence?.authenticators.length === 0 && (
            <p role="alert" className="mx-8 mt-4 rounded-lg border border-amber-300 bg-amber-50 px-3 py-2 text-amber-900">
              No authenticator is enrolled: enrol this device in <a className="underline" href={href({ page: 'settings' })}>Settings</a> to open a Touch ID window.
            </p>
          )}
          {alerts.map((a) => (
            <p key={a.key} role="alert" className="mx-8 mt-4 flex items-center gap-2 rounded-lg border border-amber-300 bg-amber-50 px-3 py-2 text-amber-900">
              <span className="flex-1">{a.text}</span>
              <button aria-label="Hide this alert" onClick={() => setHidden([...hidden, a.key])} className="grid size-5 cursor-pointer place-items-center rounded-full hover:bg-amber-100">
                <X className="size-3" />
              </button>
            </p>
          ))}
          <div className="mx-auto max-w-[1320px] min-w-0 px-8 py-6 [overflow-wrap:anywhere]">
            {screen}
          </div>
        </main>
        <TerminalDock show={dock} onHide={() => setDock(false)} />
      </div>
      <AgentBubble />
      <TouchPrompt />
      <ConfirmPrompt />
      {s.say && (
        <div role="status" aria-live="polite" className="fixed bottom-5 left-1/2 z-[80] flex -translate-x-1/2 items-center gap-2 rounded-lg bg-zinc-900 px-4 py-2.5 text-sm text-white shadow-xl">
          {s.say.ok ? <CheckCircle2 className="size-4 text-emerald-300" aria-hidden /> : <XCircle className="size-4 text-rose-300" aria-hidden />}
          {s.say.text}
        </div>
      )}
    </div>
  )
}

function NavItem({ icon: I, label, page, project, count, badge, indent, grey }: { icon: typeof Inbox; label: string; page: Page; project?: string; count?: number; badge?: ReactNode; indent?: boolean; grey?: boolean }) {
  const r = useRoute()
  const active = r.page === page && r.project === project
  return (
    <a
      href={href({ page, project })}
      aria-current={active ? 'page' : undefined}
      title={grey ? `${label}: not implemented yet` : label}
      className={cx('flex h-8 items-center gap-2.5 rounded-md px-2 text-[13px]', indent && 'pl-7', active ? 'bg-zinc-200/70 font-medium text-zinc-900' : 'text-zinc-700 hover:bg-zinc-100', grey && !active && 'text-zinc-500')}
    >
      <I className="size-4 shrink-0" aria-hidden />
      <span className="flex-1 truncate">{label}</span>
      {badge ?? (!!count && <span className="rounded-full bg-white px-1.5 py-px text-[11px] font-semibold tabular-nums ring-1 ring-zinc-300">{count}</span>)}
    </a>
  )
}

/** Review: waiting for you in amber, open non-draft in grey (counters.ts). */
function ReviewBadge() {
  const b = reviewBadge(useReviewCounts())
  if (b.waiting === null && b.open === null) return null
  return (
    <span aria-label={b.label} title={b.label} className="inline-flex items-center gap-1 text-[11px] font-semibold tabular-nums">
      {b.waiting !== null && <span className="rounded-full bg-amber-100 px-1.5 py-px text-amber-900 ring-1 ring-amber-300">{b.waiting}</span>}
      {b.open !== null && <span className="rounded-full bg-white px-1.5 py-px ring-1 ring-zinc-300">{b.open}</span>}
    </span>
  )
}

function Sidebar({ dock, onDock }: { dock: boolean; onDock: () => void }) {
  const { cards, catalogue, can } = useStore()
  const selected = useRoute().project
  const projects = useRead('anvil.memory.project.list')
  const pr = useProjects()
  const inbox = useLastRead('inbox.list', { status: 'all' })
  const [scope] = useScope()
  const waiting = can(NEEDS).real && inbox?.ok ? inboxNew(toFrictions(inbox.data), scope, (p) => pr.data?.projects.find((x) => x.name === p)?.environment || undefined) : 0
  const rows = new Map((pr.data?.projects ?? []).map((p) => [p.name, p]))
  const names = pr.data ? [...rows.keys()] : projects?.ok ? list(projects.data, 'projects').flatMap((p) => (str(p, 'name') ? [str(p, 'name')!] : [])) : []
  return (
    <aside className="flex w-60 shrink-0 flex-col border-r border-zinc-200 bg-zinc-50 px-3 py-3">
      <div className="mb-4 flex items-center gap-2 px-2 pt-1">
        <div className="grid size-7 place-items-center rounded-lg bg-zinc-900 text-sm font-bold text-white">A</div>
        <span aria-hidden="true" className="inline-block size-6 shrink-0 bg-current" style={{ maskImage: 'url(/anvil-mark.svg)', WebkitMaskImage: 'url(/anvil-mark.svg)', maskSize: 'contain', WebkitMaskSize: 'contain', maskRepeat: 'no-repeat', WebkitMaskRepeat: 'no-repeat', maskPosition: 'center', WebkitMaskPosition: 'center' }} />
        <span className="font-semibold tracking-tight">Anvil</span>
      </div>
      <nav aria-label="Main" className="space-y-0.5">
        <NavItem icon={LayoutGrid} label="Cockpit" page="cockpit" badge={<LevelCount critical={cards.filter((c) => c.critical).length} total={cards.length} />} />
        <NavItem icon={CalendarDays} label="Agenda" page="agenda" />
        <NavItem icon={GitPullRequest} label="Review" page="review" badge={<ReviewBadge />} />
        <NavItem icon={ListChecks} label="Roadmap & C-TDD" page="roadmap" />
        <NavItem icon={BookOpen} label="Knowledge" page="knowledge" />
        <NavItem icon={NotebookPen} label="Inbox" page="inbox" count={waiting} />
        <NavItem icon={FolderPlus} label="Projects" page="projects" />
      </nav>
      {catalogue && (
        <>
          <p className="mt-6 mb-1 px-2 text-[11px] font-medium tracking-wider text-zinc-600 uppercase">Projects</p>
          <nav aria-label="Projects" className="space-y-0.5">
            {names.map((n) => (
              <div key={n}>
                <NavItem icon={ChevronRight} label={n} page="project" project={n} badge={<LevelCount critical={rows.get(n)?.critical ?? 0} total={projectWaiting(rows.get(n))} />} />
                {selected === n && (
                  <div className="space-y-0.5 py-0.5">
                    <NavItem indent icon={Inbox} label="Cockpit" page="cockpit" project={n} />
                    <NavItem indent icon={ListChecks} label="Roadmap" page="roadmap" project={n} />
                    <NavItem indent icon={CalendarDays} label="Agenda" page="agenda" project={n} />
                    <NavItem indent icon={TerminalSquare} label="Agents" page="agents" project={n} />
                    <NavItem indent icon={GitPullRequest} label="Review" page="review" project={n} />
                    <NavItem indent icon={BookOpen} label="Knowledge" page="knowledge" project={n} />
                  </div>
                )}
              </div>
            ))}
          </nav>
        </>
      )}
      <div className="mt-auto space-y-0.5">
        <button onClick={onDock} aria-expanded={dock} className={cx('flex h-8 w-full cursor-pointer items-center gap-2.5 rounded-md px-2 text-[13px]', dock ? 'bg-zinc-200/70 font-medium text-zinc-900' : 'text-zinc-700 hover:bg-zinc-100')}>
          <SquareTerminal className="size-4" aria-hidden />
          Terminals
        </button>
        <NavItem icon={TerminalSquare} label="Agents" page="agents" />
        <NavItem icon={Cog} label="Settings" page="settings" />
      </div>
    </aside>
  )
}

/** The top-bar pin (frame 10a): sub-steps ticked over all of the open requests that have some; a click lists them. */
function PinChip() {
  const { cards } = useStore()
  const pinned = cards.filter(isPinned)
  if (pinned.length === 0) return null
  const sum = pinned.reduce((a, c) => ({ done: a.done + subsCount(c).done, total: a.total + subsCount(c).total }), { done: 0, total: 0 })
  return (
    <details className="relative">
      <summary className="flex h-7 cursor-pointer list-none items-center gap-1.5 rounded-full bg-indigo-50 px-2.5 text-xs font-medium whitespace-nowrap text-indigo-900 ring-1 ring-indigo-200">
        <ListChecks className="size-3.5" aria-hidden />
        In progress {sum.done}/{sum.total}
      </summary>
      <ul className="absolute right-0 z-20 mt-1 w-72 rounded-lg bg-white p-1 shadow-lg ring-1 ring-zinc-200">
        {pinned.map((c) => (
          <li key={c.id}>
            <a className="flex items-center gap-2 rounded-md px-2.5 py-1.5 text-[13px] hover:bg-zinc-50" href={href({ page: 'cockpit', g: c.id })}>
              <span className="min-w-0 flex-1 truncate">{c.title}</span>
              <span className="text-xs text-zinc-700 tabular-nums">{subsCount(c).done}/{subsCount(c).total}</span>
            </a>
          </li>
        ))}
      </ul>
    </details>
  )
}

function TopBar({ usage }: { usage: Usage }) {
  const s = useStore()
  const r = useRoute()
  const p = s.presence
  const [capture, setCapture] = useState(false)
  const ready = s.can(NEEDS).real
  useEffect(() => {
    if (!ready) return
    const key = (e: KeyboardEvent) => isCaptureKey(e) && (e.preventDefault(), setCapture(true))
    addEventListener('keydown', key)
    return () => removeEventListener('keydown', key)
  }, [ready])
  return (
    <header className="flex h-12 shrink-0 items-center gap-3 border-b border-zinc-200 bg-white px-5">
      <nav aria-label="Where you are" className="flex min-w-0 flex-1 basis-0 items-center gap-1.5 text-[13px]">
        <span className="truncate font-medium text-zinc-900" title={r.page === 'project' ? r.project : TITLE[r.page]}>{r.page === 'project' ? r.project : TITLE[r.page]}</span>
      </nav>
      <ScopeFilter />
      <UsageChips usage={usage} />
      {!usage.greyed && usage.view?.mode && <ModeWord mode={usage.view.mode} />}
      <PinChip />
      {p &&
        (p.open && !hasSecret() ? (
          <button
            onClick={() => void s.reopenWindow('This page has no Touch ID session (reloaded, or the window was opened elsewhere).')}
            title="The window is open, but not for this page: reopen it here"
            className="flex h-7 cursor-pointer items-center gap-1.5 rounded-full bg-amber-50 px-2.5 text-xs font-medium whitespace-nowrap text-amber-900 ring-1 ring-amber-300"
          >
            <Fingerprint className="size-3.5" aria-hidden />
            Touch ID window open elsewhere · reopen here
          </button>
        ) : p.open ? (
          <span className="flex h-7 items-center gap-1.5 rounded-full bg-emerald-50 pr-1 pl-2.5 text-xs font-medium whitespace-nowrap text-emerald-900 ring-1 ring-emerald-300" title="Critical targets still ask Touch ID on every go.">
            <Fingerprint className="size-3.5" aria-hidden />
            {chipText(p)} · critical still asks
            <button aria-label="Close the Touch ID window" onClick={() => void s.toggleWindow()} className="grid size-5 cursor-pointer place-items-center rounded-full hover:bg-emerald-100">
              <X className="size-3" />
            </button>
          </span>
        ) : (
          <button
            onClick={() => void s.toggleWindow()}
            title="Opening the window always asks Touch ID"
            className="flex h-7 cursor-pointer items-center gap-1.5 rounded-full bg-white px-2.5 text-xs font-medium whitespace-nowrap text-zinc-700 ring-1 ring-zinc-300 hover:bg-zinc-50"
          >
            <Fingerprint className="size-3.5" aria-hidden />
            {chipText(p)}
          </button>
        ))}
      <Button v="ghost" size="icon" disabled={!ready} aria-label="Note a friction" title={ready ? 'Note a friction (F)' : 'Note a friction: turn the inbox on in the Inbox screen'} onClick={() => setCapture(true)}>
        <NotebookPen className="size-4" />
      </Button>
      {capture && <Capture onClose={() => setCapture(false)} />}
      <Button v="ghost" size="icon" disabled aria-label="Notifications (not implemented yet)" title="Notifications: not implemented yet">
        <Bell className="size-4" />
      </Button>
      <Avatar />
    </header>
  )
}

/** The avatar menu: Settings, and the same close action as the chip's X. */
function Avatar() {
  const s = useStore()
  const open = s.presence?.open === true
  const item = 'flex w-full items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-[13px] hover:bg-zinc-50 disabled:cursor-not-allowed disabled:text-zinc-500'
  return (
    <details className="relative">
      <summary aria-label="Your menu" className="grid size-8 cursor-pointer list-none place-items-center rounded-full bg-zinc-900 text-white">
        <User className="size-4" aria-hidden />
      </summary>
      <div className="absolute right-0 z-20 mt-1 w-56 rounded-lg bg-white p-1 shadow-lg ring-1 ring-zinc-200">
        <a className={item} href={href({ page: 'settings' })}><Cog className="size-4" aria-hidden />Settings</a>
        <button className={item} disabled={!open} title={open ? undefined : 'The Touch ID window is closed'} onClick={() => void s.toggleWindow()}><Fingerprint className="size-4" aria-hidden />Close the Touch ID window</button>
      </div>
    </details>
  )
}

/** Frame 02a: the prompt before Touch ID; a critical target asks again even with the window open. */
function TouchPrompt() {
  const { touchAsk: t } = useStore()
  const [err, setErr] = useState('')
  const [busy, setBusy] = useState(false)
  useEffect(() => setErr(''), [t])
  if (!t) return null
  return (
    <Modal title={t.title} onClose={() => !busy && t.done(false)} className="fixed top-1/2 left-1/2 w-[380px] max-w-[92vw] -translate-x-1/2 -translate-y-1/2">
      <div className="rounded-2xl bg-white p-6 text-center shadow-2xl">
        <div className={cx('mx-auto grid size-16 place-items-center rounded-full', t.critical ? 'bg-rose-50 text-rose-700' : 'bg-indigo-50 text-indigo-700')}>
          <Fingerprint className="size-9" aria-hidden />
        </div>
        <p className="mt-3 text-lg font-semibold">{t.title}</p>
        <p className="mt-1 text-[13px] text-zinc-700">{t.why}</p>
        {t.critical && (
          <p className="mt-3 rounded-lg bg-rose-50 px-3 py-2 text-left text-xs text-rose-900 ring-1 ring-rose-200">
            “{t.critical}” is a critical target (Settings › Safety): Touch ID is asked for every go on it, even while the Touch ID window is open.
          </p>
        )}
        {err && <p role="alert" className="mt-3 text-left text-xs text-rose-800">{err}</p>}
        <div className="mt-5 flex justify-center gap-2">
          <Button v="ghost" disabled={busy} onClick={() => t.done(false)}>Cancel</Button>
          <Button
            v={t.critical ? 'risky' : 'primary'}
            disabled={busy}
            onClick={async () => {
              setBusy(true)
              const r = await t.run()
              setBusy(false)
              if (r.ok) t.done(true)
              else setErr(r.text)
            }}
          >
            <Fingerprint className="size-4" aria-hidden />
            {err ? 'Try again' : 'Use Touch ID'}
          </Button>
        </div>
      </div>
    </Modal>
  )
}

/** A production go is typed: the server refuses it without the exact target name. */
function ConfirmPrompt() {
  const { confirmAsk: c } = useStore()
  const [typed, setTyped] = useState('')
  useEffect(() => setTyped(''), [c])
  if (!c) return null
  return (
    <Modal title="This is production" onClose={() => c.done(null)} className="fixed top-1/2 left-1/2 w-[420px] max-w-[92vw] -translate-x-1/2 -translate-y-1/2">
      <div className="rounded-2xl bg-white p-6 shadow-2xl">
        <p className="text-lg font-semibold">This is production</p>
        <label className="mt-2 block text-[13px] text-zinc-700">
          Type <b className="font-mono">{c.text}</b> to confirm.
          <input data-autofocus value={typed} onChange={(e) => setTyped(e.target.value)} className="mt-2 h-9 w-full rounded-md border border-zinc-300 px-2.5 font-mono text-[13px]" />
        </label>
        <div className="mt-4 flex justify-end gap-2">
          <Button v="ghost" onClick={() => c.done(null)}>Cancel</Button>
          <Button v="risky" disabled={typed !== c.text} onClick={() => c.done(typed)}>Authorize</Button>
        </div>
      </div>
    </Modal>
  )
}

const PILLS: [EnvFilter, string, string][] = [
  ['all', 'All', 'bg-zinc-900 text-white ring-zinc-900'],
  ['employer', 'Employer', 'bg-blue-100 text-blue-900 ring-blue-400'],
  ['personal', 'Personal', 'bg-emerald-100 text-emerald-900 ring-emerald-400'],
]

/** The global environment pills and the project chip (a click clears it). */
function ScopeFilter() {
  const [scope, dispatch] = useScope()
  const project = useRoute().project
  const rows = useProjects().data?.projects
  const env = rows?.find((p) => p.name === project)?.environment
  // Opening a project page sets the project and its environment; leaving it clears the project.
  useEffect(() => {
    const a = followRoute(scope, project, env)
    if (a) dispatch(a)
  }, [project, env])
  return (
    <div role="group" aria-label="Filter" className="flex shrink-0 items-center gap-1.5 whitespace-nowrap">
      {PILLS.map(([id, label, on]) => (
        <button key={id} aria-pressed={scope.env === id} onClick={() => dispatch({ type: 'env', env: id })} className={cx('h-7 cursor-pointer rounded-full px-2.5 text-xs font-medium ring-1', scope.env === id ? on : 'bg-white text-zinc-700 ring-zinc-300 hover:bg-zinc-50')}>
          {label}
        </button>
      ))}
      {scope.project && (
        <button onClick={() => dispatch({ type: 'project', project: null })} title="Clear the project filter" className="flex h-7 cursor-pointer items-center gap-1 rounded-full bg-white px-2.5 text-xs font-medium text-zinc-900 ring-1 ring-zinc-400">
          {scope.project}
          <X className="size-3" aria-hidden />
        </button>
      )}
    </div>
  )
}

const MODE_TONE = { ok: 'text-zinc-700 ring-zinc-300', warn: 'bg-amber-50 text-amber-900 ring-amber-300', crit: 'bg-rose-50 text-rose-900 ring-rose-300' } as const
const ModeWord = ({ mode }: { mode: { label: string; tone: keyof typeof MODE_TONE; hint: string } }) => (
  <span title={`Quota mode (from the highest of the 5-hour and 7-day usage). ${mode.hint}`} className={cx('flex h-7 items-center rounded-full px-2.5 text-xs font-medium whitespace-nowrap ring-1', MODE_TONE[mode.tone])}>Quota: {mode.label.toLowerCase()}</span>
)

/** The Projects view: every project, and New project. */
function ProjectsList() {
  const pr = useProjects()
  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <h1 className="text-2xl font-semibold tracking-tight">Projects</h1>
        <a className="text-[13px] text-indigo-700 hover:underline" href={href({ page: 'new-project' })}>New project</a>
      </div>
      <ul className="divide-y divide-zinc-100 rounded-xl border border-zinc-200 bg-white">
        {(pr.data?.projects ?? []).map((p) => (
          <li key={p.name} className="flex items-center gap-3 px-4 py-3">
            <a className="flex-1 font-medium hover:underline" href={href({ page: 'project', project: p.name })}>{p.name}</a>
            <span className="text-xs text-zinc-600">{p.environment} · {projectWaiting(p)} waiting · {p.live} running</span>
          </li>
        ))}
      </ul>
    </div>
  )
}
