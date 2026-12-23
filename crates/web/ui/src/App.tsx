// The shell composition: places, top bar, banners, status line, and the prompts that stand between a click and a pilot action.
import { Bell, CheckCircle2, Fingerprint, ListChecks, NotebookPen, User, X, XCircle } from 'lucide-react'
import { useEffect, useRef, useState, type ReactNode } from 'react'
import { hasSecret } from './api.ts'
import { isPinned, subsCount } from './card.ts'
import { projectWaiting } from './counters.ts'
import { isCaptureKey, NEEDS } from './inbox.ts'
import { chipText, timeLeft, originNote } from './presence.ts'
import { onOpenTerminal } from './terminal.ts'
import { go, href, PAGE_TITLE, useRoute } from './route.ts'
import { followRoute, useScope, type EnvFilter } from './scope.ts'
import { Capture, Inbox as InboxScreen } from './screens/Inbox.tsx'
import { Knowledge } from './screens/Knowledge.tsx'
import { Laws } from './screens/Laws.tsx'
import { Scenarios } from './screens/Scenarios.tsx'
import { NewProject } from './screens/NewProject.tsx'
import { Cockpit } from './screens/Cockpit.tsx'
import { useResults } from './screens/Results.tsx'
import { announceNew } from './results.ts'
import { Review } from './screens/Review.tsx'
import { ReviewG3 } from './screens/ReviewG3.tsx'
import { Roadmap } from './screens/Roadmap.tsx'
import { Project } from './screens/Project.tsx'
import { SessionsScreen } from './screens/Sessions.tsx'
import { Settings } from './screens/Settings.tsx'
import { TerminalDock } from './screens/TerminalDock.tsx'
import { Agenda } from './screens/Agenda.tsx'
import { AgentPanel } from './screens/AgentPanel.tsx'
import { AgentSlot, Announce, LiveRegion, Places, StatusLine, useAnnounce, WorkTabs, type AgentAt } from './shell.tsx'
import { StoreProvider, useProjects, useStore } from './store.tsx'
import { Button, cx, Empty, Modal, PageHead } from './ui.tsx'
import { UsageChips, useUsage, type Usage } from './UsageChips.tsx'

export default function App() {
  const [live, setLive] = useState('')
  return (
    <StoreProvider>
      <Announce.Provider value={setLive}>
        <Shell />
        <LiveRegion text={live} />
      </Announce.Provider>
    </StoreProvider>
  )
}

function Shell() {
  const s = useStore()
  const r = useRoute()
  const note = originNote(location.origin)
  const usage = useUsage()
  const [dock, setDock] = useState(false)
  const [agent, setAgent] = useState<AgentAt>(null)
  useEffect(() => onOpenTerminal(() => setDock(true)), [])
  const [hidden, setHidden] = useState<string[]>([]) // banners hidden in this page; back after a reload
  const firstPage = useRef(true)
  useEffect(() => { // a new page takes the focus on its title, so keyboard and screen readers start there
    if (firstPage.current) return void (firstPage.current = false)
    const h = document.querySelector<HTMLElement>('main h1')
    if (h) (h.tabIndex = -1, h.focus({ preventScroll: true }))
  }, [r.page])
  const alerts = usage.greyed ? [] : (usage.view?.alerts ?? []).filter((a) => !hidden.includes(a.key))
  const screen: ReactNode = {
    cockpit: <Cockpit />,
    agenda: <Agenda />,
    review: r.m === 'live' ? <Review /> : <ReviewG3 />,
    roadmap: <Roadmap />,
    knowledge: <Knowledge />,
    inbox: <InboxScreen />,
    projects: <ProjectsList />,
    terminals: <p className="text-soft">Terminals open in the dock at the bottom.</p>,
    agents: <SessionsScreen />,
    settings: <Settings />,
    project: <Project />,
    'new-project': <NewProject />,
    laws: <Laws />,
    scenarios: <Scenarios />,
  }[r.page]
  return (
    <AgentSlot.Provider value={{ at: agent, set: setAgent }}>
    <div data-shell={r.page === 'scenarios' ? 'rail' : 'lintel'} className="flex h-dvh overflow-clip">
      <Places onTerminals={() => setDock(!dock)} />
      <div data-shell-col className="flex min-w-0 flex-1 flex-col">
        <TopBar usage={usage} />
        <main className="min-h-0 min-w-0 flex-1 overflow-x-hidden overflow-y-auto pb-24">
          {note && (
            <p role="alert" className="mx-8 mt-4 rounded-lg border border-attention/40 bg-attention/10 px-3 py-2 text-attention">
              {note}
            </p>
          )}
          {s.presence?.copy && (
            <div role="alert" className="mx-8 mt-4 flex flex-col items-start gap-2 rounded-lg border border-attention/40 bg-attention/10 px-3 py-2 text-attention">
              <p className="font-medium">This is a copy: it only reads.</p>
              <p className="[overflow-wrap:anywhere]">Taking it over makes <code>{s.presence.copy.path}</code> the store that acts. The other store must no longer be used.</p>
              <p>Sessions that would be released: {s.presence.copy.sessions}. Approvals that would be cancelled: {s.presence.copy.approvals}.</p>
              <Button v="primary" onClick={() => void s.takeOver()}><Fingerprint className="size-4" aria-hidden />Take this store over (Touch ID)</Button>
            </div>
          )}
          {!s.presence?.copy && s.presence?.authenticators.length === 0 && (
            <p role="alert" className="mx-8 mt-4 rounded-lg border border-attention/40 bg-attention/10 px-3 py-2 text-attention">
              No authenticator is enrolled: enrol this device in <a className="underline" href={href({ page: 'settings' })}>Settings</a> to open a Touch ID window.
            </p>
          )}
          {alerts.map((a) => (
            <p key={a.key} role="alert" className="mx-8 mt-4 flex items-center gap-2 rounded-lg border border-attention/40 bg-attention/10 px-3 py-2 text-attention">
              <span className="flex-1">{a.text}</span>
              <button aria-label="Hide this alert" onClick={() => setHidden([...hidden, a.key])} className="grid size-5 cursor-pointer place-items-center rounded-full hover:bg-attention/15">
                <X className="size-3" />
              </button>
            </p>
          ))}
          <WorkTabs />
          <div className="mx-auto max-w-[1320px] min-w-0 px-8 py-6 [overflow-wrap:anywhere]">
            {agent === 'status' && <AgentPanel onClose={() => setAgent(null)} />}
            {screen}
          </div>
        </main>
        <TerminalDock show={dock} onHide={() => setDock(false)} />
        <StatusLine fixture={r.page === 'scenarios' && !!r.sel} onAgent={() => setAgent(agent === 'status' ? null : 'status')} agentOpen={agent === 'status'}><Quota usage={usage} /></StatusLine>
      </div>
      <TouchPrompt />
      <ConfirmPrompt />
      <Toast />
    </div>
    </AgentSlot.Provider>
  )
}

/** The visual toast; its text reaches screen readers through the one live region. */
function Toast() {
  const { say } = useStore()
  const announce = useAnnounce()
  useEffect(() => {
    if (say) announce(say.text)
  }, [say])
  return (
    <>
      {say && (
        <div aria-hidden="true" className="fixed bottom-5 left-1/2 z-[80] flex -translate-x-1/2 items-center gap-2 rounded-lg border border-edge bg-surface px-4 py-2.5 text-sm text-ink shadow-window">
          {say.ok ? <CheckCircle2 className="size-4 text-success" aria-hidden /> : <XCircle className="size-4 text-error" aria-hidden />}
          {say.text}
        </div>
      )}
    </>
  )
}

/** The quotas: in the status line, in the top bar on a phone, which has no room below. */
const Quota = ({ usage }: { usage: Usage }) => <><UsageChips usage={usage} />{!usage.greyed && usage.view?.mode && <ModeWord mode={usage.view.mode} />}</>

/** The top-bar pin (frame 10a): sub-steps ticked over all of the open requests that have some; a click lists them. */
function PinChip() {
  const { cards } = useStore()
  const pinned = cards.filter(isPinned)
  if (pinned.length === 0) return null
  const sum = pinned.reduce((a, c) => ({ done: a.done + subsCount(c).done, total: a.total + subsCount(c).total }), { done: 0, total: 0 })
  return (
    <details className="relative">
      <summary title={`In progress: ${sum.done} of ${sum.total} steps done`} className="flex h-7 cursor-pointer list-none items-center gap-1.5 rounded-full bg-action/10 px-2.5 text-xs font-medium whitespace-nowrap text-action ring-1 ring-action/40">
        <ListChecks className="size-3.5" aria-hidden />
        <span className="sr-only">In progress</span>
        {sum.done}/{sum.total}
      </summary>
      <ul className="absolute right-0 z-20 mt-1 w-72 max-md:fixed max-md:inset-x-2 max-md:top-12 max-md:w-auto rounded-lg bg-surface p-1 shadow-pop ring-1 ring-line-strong">
        {pinned.map((c) => (
          <li key={c.id}>
            <a className="flex items-center gap-2 rounded-md px-2.5 py-1.5 text-sm hover:bg-page" href={href({ page: 'cockpit', g: c.id })}>
              <span className="min-w-0 flex-1 truncate">{c.title}</span>
              <span className="text-xs text-soft tabular-nums">{subsCount(c).done}/{subsCount(c).total}</span>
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
    <header className="flex h-12 shrink-0 items-center gap-3 border-b border-line bg-surface px-5">
      <nav aria-label="Where you are" className="flex min-w-0 flex-1 basis-0 items-center gap-1.5 text-sm">
        <span className="truncate font-medium text-ink" title={r.page === 'project' ? r.project : PAGE_TITLE[r.page]}>{r.page === 'project' ? r.project : PAGE_TITLE[r.page]}</span>
      </nav>
      {s.conn === 'down' && (
        <span data-offline role="alert" title="The local service does not answer. You see the last saved data; actions wait until it answers." className="flex h-7 shrink-0 items-center gap-1.5 rounded-full px-2.5 text-sm font-medium whitespace-nowrap text-error ring-1 ring-error/40">
          <XCircle className="size-3.5" aria-hidden />
          <span className="max-[1440px]:sr-only">Offline<span className="sr-only">: saved data, actions paused</span></span>
        </span>
      )}
      <ScopeFilter />
      {!usage.greyed && <div className="contents md:hidden"><Quota usage={usage} /></div>}
      <PinChip />
      {p &&
        (p.open && !hasSecret() ? (
          <button
            onClick={() => void s.reopenWindow('This page has no Touch ID session (reloaded, or the window was opened elsewhere).')}
            title="The window is open, but not for this page: reopen it here"
            className="flex h-7 cursor-pointer items-center gap-1.5 rounded-full bg-attention/10 px-2.5 text-sm font-medium whitespace-nowrap text-attention ring-1 ring-attention/40"
          >
            <Fingerprint className="size-3.5" aria-hidden />
            <span className="sr-only">Touch ID window open elsewhere: </span><span className="max-lg:sr-only">Reopen here</span>
          </button>
        ) : p.open ? (
          <span className="flex h-7 items-center gap-1.5 rounded-full bg-success/10 pr-1 pl-2.5 text-xs font-medium whitespace-nowrap text-success ring-1 ring-success/40" title={`${chipText(p)}. Critical targets still ask Touch ID on every go.`}>
            <Fingerprint className="size-3.5" aria-hidden />
            <span className="sr-only">{chipText(p)}, critical still asks</span>
            <span aria-hidden className="max-lg:hidden">{timeLeft(p)}</span>
            <button aria-label="Close the Touch ID window" onClick={() => void s.toggleWindow()} className="grid size-5 cursor-pointer place-items-center rounded-full hover:bg-success/15">
              <X className="size-3" />
            </button>
          </span>
        ) : (
          <button
            onClick={() => void s.toggleWindow()}
            title={`${chipText(p)}. Opening it always asks Touch ID.`}
            className="flex h-7 cursor-pointer items-center gap-1.5 rounded-full bg-surface px-2.5 text-xs font-medium whitespace-nowrap text-soft ring-1 ring-line-strong hover:bg-page"
          >
            <Fingerprint className="size-3.5" aria-hidden />
            <span className="sr-only">{chipText(p)}</span>
          </button>
        ))}
      <Button v="ghost" size="icon" disabled={!ready} aria-label="Note a friction" title={ready ? 'Note a friction (F)' : 'Note a friction: turn the inbox on in the Inbox screen'} onClick={() => setCapture(true)}>
        <NotebookPen className="size-4" />
      </Button>
      {capture && <Capture onClose={() => setCapture(false)} />}
      <ResultsBell />
      <Avatar />
    </header>
  )
}

/** The bell: how many results are ready, a link to Needs you, and each new one spoken once (ST-224 RG-224-9). */
function ResultsBell() {
  const { real, rows, note } = useResults()
  const announce = useAnnounce()
  const known = useRef<Set<string> | null>(null)
  useEffect(() => {
    if (!rows) return
    const next = announceNew(rows, known.current)
    known.current = next.known
    if (next.text) announce(next.text)
  }, [rows])
  if (!real) return null
  const n = rows?.filter((r) => r.state === 'ready').length
  const count = n === undefined ? 'Results not read yet' : n === 0 ? 'No result ready' : `${n} result${n === 1 ? '' : 's'} ready`
  const name = note ? `${n === undefined ? '' : `${count}. `}${note}` : count
  return (
    <a className="relative grid size-11 shrink-0 place-items-center rounded-md hover:bg-hover md:size-8" href={href({ page: 'cockpit' })} aria-label={name} title={name}>
      <Bell className="size-4" aria-hidden />
      {(!!n || !!note) && <span aria-hidden className="absolute -top-0.5 -right-0.5 min-w-4 rounded-full bg-action px-1 text-center text-xs leading-4 font-medium text-on-action tabular-nums">{n || '!'}</span>}
    </a>
  )
}

/** The avatar menu: the same close action as the chip's X. */
function Avatar() {
  const s = useStore()
  const open = s.presence?.open === true
  const item = 'flex w-full items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-sm hover:bg-page disabled:cursor-not-allowed disabled:text-soft'
  return (
    <details className="relative">
      <summary aria-label="Your menu" className="grid size-8 cursor-pointer list-none place-items-center rounded-full bg-action text-on-action">
        <User className="size-4" aria-hidden />
      </summary>
      <div className="absolute right-0 z-20 mt-1 w-56 rounded-lg bg-surface p-1 shadow-pop ring-1 ring-line-strong">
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
      <div className="rounded-2xl bg-surface p-6 text-center shadow-window">
        <div className={cx('mx-auto grid size-16 place-items-center rounded-full', t.critical ? 'bg-error/10 text-error' : 'bg-action/10 text-action')}>
          <Fingerprint className="size-9" aria-hidden />
        </div>
        <p className="mt-3 text-lg font-medium">{t.title}</p>
        <p className="mt-1 text-sm text-soft">{t.why}</p>
        {t.critical && (
          <p className="mt-3 rounded-lg bg-error/10 px-3 py-2 text-left text-sm text-error ring-1 ring-error/40">
            “{t.critical}” is a critical target (Settings › Safety): Touch ID is asked for every go on it, even while the Touch ID window is open.
          </p>
        )}
        {err && <p role="alert" className="mt-3 text-left text-sm text-error">{err}</p>}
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
      <div className="rounded-2xl bg-surface p-6 shadow-window">
        <p className="text-lg font-medium">This is production</p>
        <label className="mt-2 block text-sm text-soft">
          Type <b className="font-mono">{c.text}</b> to confirm.
          <input data-autofocus value={typed} onChange={(e) => setTyped(e.target.value)} className="mt-2 h-9 w-full rounded-md border border-line-strong px-2.5 font-mono text-sm" />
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
  ['all', 'All', 'bg-action text-on-action ring-action'],
  ['employer', 'Employer', 'bg-action/15 text-action ring-action/40'],
  ['personal', 'Personal', 'bg-success/15 text-success ring-success/40'],
]

/** The global environment pills and the project chip (a click clears it). */
function ScopeFilter() {
  const [scope, dispatch] = useScope()
  const r = useRoute()
  const project = r.project
  const rows = useProjects().data?.projects
  const env = rows?.find((p) => p.name === project)?.environment
  // Opening a project page sets the project and its environment; leaving it clears the project.
  useEffect(() => {
    const a = followRoute(scope, project, env)
    if (a) dispatch(a)
  }, [project, env])
  // The selector sets the route's project and the scope with it (scope.ts keeps both in step).
  const pick = (name: string) => {
    const env = rows?.find((p) => p.name === name)?.environment
    dispatch(followRoute(scope, name || undefined, env) ?? { type: 'project', project: name || null })
    go({ ...r, project: name || undefined })
  }
  return (
    <div role="group" aria-label="Filter" className="flex shrink-0 items-center gap-1.5 whitespace-nowrap">
      {PILLS.map(([id, label, on]) => (
        <button key={id} aria-pressed={scope.env === id} onClick={() => dispatch({ type: 'env', env: id })} className={cx('h-7 cursor-pointer rounded-full px-2.5 text-xs font-medium ring-1', scope.env === id ? on : 'bg-surface text-soft ring-line-strong hover:bg-page')}>
          {label}
        </button>
      ))}
      <select aria-label="Project" value={scope.project ?? ''} onChange={(e) => pick(e.target.value)} className="h-7 rounded-full bg-surface px-2 text-xs font-medium ring-1 ring-line-strong">
        <option value="">All projects</option>
        {(rows ?? []).map((p) => <option key={p.name} value={p.name}>{p.name}</option>)}
      </select>
    </div>
  )
}

const MODE_TONE = { ok: 'text-soft ring-line-strong', warn: 'bg-attention/10 text-attention ring-attention/40', crit: 'bg-error/10 text-error ring-error/40' } as const
const ModeWord = ({ mode }: { mode: { label: string; tone: keyof typeof MODE_TONE; hint: string } }) => (
  <span title={`Quota mode (from the highest of the 5-hour and 7-day usage). ${mode.hint}`} className={cx('flex h-7 items-center rounded-full px-2.5 text-sm font-medium whitespace-nowrap ring-1', MODE_TONE[mode.tone])}>Quota: {mode.label.toLowerCase()}</span>
)

/** The Projects view: every project, and New project. */
function ProjectsList() {
  const pr = useProjects()
  const { conn } = useStore()
  const rows = pr.data?.projects ?? []
  return (
    <div className="space-y-4">
      <PageHead title="Projects" right={<a className="text-sm text-action hover:underline" href={href({ page: 'new-project' })}>New project</a>} />
      {!rows.length && (pr.data ? <Empty title="No project yet" sub="A project groups requests, sessions and knowledge. Create one with New project." /> : conn === 'down' && <p data-unoffered className="text-soft">The project list comes from the local service, which is not answering.</p>)}
      {rows.length > 0 && <ul className="divide-y divide-line rounded-xl border border-edge shadow-card bg-surface">
        {rows.map((p) => (
          <li key={p.name} className="flex items-center gap-3 px-4 py-3">
            <a className="flex-1 font-medium hover:underline" href={href({ page: 'project', project: p.name })}>{p.name}</a>
            <span className="text-xs text-soft">{p.environment} · {projectWaiting(p)} waiting · {p.live} running</span>
          </li>
        ))}
      </ul>}
    </div>
  )
}
