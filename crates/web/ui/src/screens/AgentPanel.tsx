// The agent panel (ST-177): a floating chat window, opened from a bubble fixed bottom-right, to talk to the agent of the view in scope; logic in agentPanel.ts.
import { BookOpen, Bot, Globe, MessageCircle, X } from 'lucide-react'
import { useEffect, useState } from 'react'
import { list, str, type Obj } from '../api.ts'
import { DEFAULT_ROLE, composeMessage, launchInput, launchState, mergeThread, referenceLine, resolveTarget, type Launch } from '../agentPanel.ts'
import { outcomeLine } from '../card.ts'
import { toSession } from '../model.ts'
import { firstRepo, MY_AGENT, needsWindow, PASS, PUSHES, relayWords, RETIRE, SEND, splitCite, START, suggestions, THREAD, toPushes, toThread, type Relay, type ThreadRow } from '../orchestrator.ts'
import { useRoute } from '../route.ts'
import { useScope } from '../scope.ts'
import { useSelection } from '../selection.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { scopeLabel } from '../projects.ts'
import { Badge, Button, Card, cx } from '../ui.tsx'
import { Bubble, useOrchestrators } from './Orchestrator.tsx'

const CLOSED = 'Nothing was sent: the Touch ID window is closed.'

/** The round bubble on every screen; the chat window is mounted only while open. */
export function AgentBubble() {
  const [open, setOpen] = useState(false)
  return (
    <>
      {open && <AgentPanel onClose={() => setOpen(false)} />}
      <button type="button" aria-label="Agent chat" aria-expanded={open} title="Talk to the agent of this view" onClick={() => setOpen(!open)} className="fixed right-5 bottom-5 z-30 grid size-12 cursor-pointer place-items-center rounded-full bg-zinc-900 text-white shadow-lg hover:bg-zinc-700">
        {open ? <X className="size-5" aria-hidden /> : <MessageCircle className="size-5" aria-hidden />}
      </button>
    </>
  )
}

/** The chat window, mounted only while open, so nothing is read when it is closed. Esc closes. */
function AgentPanel({ onClose }: { onClose: () => void }) {
  const { can, presence, runInWindow, reopenWindow, setSay } = useStore()
  const route = useRoute()
  const [scope] = useScope()
  const sel = useSelection()
  const { byProject } = useOrchestrators()
  const projects = useProjects().data?.projects ?? []
  const sessionsRead = useRead('agents.session.list')
  const sessions = sessionsRead?.ok ? list(sessionsRead.data, 'sessions').flatMap((o) => toSession(o) ?? []) : []
  const storyId = route.page === 'roadmap' ? route.g : undefined
  const story = storyId ? (sel.story?.id === storyId ? { id: sel.story.id, project: sel.story.project } : { id: storyId, project: scope.project ?? '' }) : null
  const target = resolveTarget({ project: scope.project, story }, byProject ?? new Map(), sessions)
  const open = presence?.open === true
  const live = sessions.find((s) => s.id === target.session)
  const threadRead = useRead(THREAD, { project: target.kind === 'story' ? '' : target.thread }, open && target.kind !== 'story')
  const pushesRead = useRead(PUSHES, { session: target.session ?? '' }, open && target.kind === 'story' && can([PUSHES]).real)
  const rows: ThreadRow[] | null =
    target.kind === 'story' ? (pushesRead?.ok ? mergeThread(toPushes(pushesRead.data, live?.state ?? '')) : null) : threadRead?.ok ? mergeThread(toThread(threadRead.data)) : null
  const failed = target.kind === 'story' ? pushesRead : threadRead
  const [text, setText] = useState('')
  const [err, setErr] = useState('')
  const [sending, setSending] = useState(false)
  const [confirm, setConfirm] = useState(false)
  const [role, setRole] = useState<string>(DEFAULT_ROLE)
  const [launched, setLaunched] = useState<Launch | null>(null)
  useEffect(() => {
    const key = (e: KeyboardEvent) => e.key === 'Escape' && onClose()
    addEventListener('keydown', key)
    return () => removeEventListener('keydown', key)
  }, [onClose])

  const msg = composeMessage(referenceLine(route.page, sel), text)
  const over = !msg.ok && msg.reason === 'too_long' ? msg.over : undefined
  const send = async () => {
    if (!msg.ok || !target.session || sending) return
    setSending(true)
    setErr('')
    const r = await runInWindow(SEND, { id: target.session, text: msg.text }, 'Open the Touch ID window to message the agent.')
    setSending(false)
    if (r === null) return setErr(CLOSED)
    if (r.ok) setText('')
    else setErr(outcomeLine(r).text)
  }

  const own = target.kind === 'my-agent' || target.kind === 'orchestrator'
  const owner = target.kind === 'my-agent' ? MY_AGENT : target.kind === 'orchestrator' ? target.thread : ''
  const repos = (target.kind === 'my-agent' ? projects.flatMap((p) => p.repos) : projects.filter((p) => p.name === (target.kind === 'story-discuss' ? target.thread : owner)).flatMap((p) => p.repos)).filter((r) => r.startsWith('/'))
  const repo = firstRepo(repos)
  const act = async (action: string, input: Record<string, unknown>, why: string) => {
    const r = await runInWindow(action, input, why)
    if (r) setSay(outcomeLine(r))
    return r
  }
  const launch = async () => {
    if (target.kind !== 'story-discuss' || !repo) return
    setLaunched(launchState(await runInWindow('agents.session.launch', launchInput(target.story, repo, role.trim()), 'Open the Touch ID window to launch the story.')))
  }
  const withOrch = new Set([...(byProject?.keys() ?? [])].filter((k) => k !== MY_AGENT))
  const mine = byProject?.get(MY_AGENT)
  const startWhy = !can([START]).real ? `Not available on this server: it lacks ${START}.` : !repo ? 'No repository with an absolute path is declared.' : null
  const name = target.kind === 'my-agent' ? 'My agent' : target.kind === 'story' ? 'Agent' : 'Orchestrator'
  const who = target.kind === 'my-agent' ? 'my agent' : target.kind === 'story' ? 'the session' : undefined

  return (
    <aside role="dialog" aria-label="Agent chat" className="fixed right-5 bottom-20 z-30 flex h-[560px] max-h-[calc(100dvh-6rem)] w-[380px] max-w-[calc(100vw-2.5rem)] flex-col overflow-hidden rounded-2xl border border-zinc-200 bg-white shadow-2xl">
      <div className="flex h-12 shrink-0 items-center justify-between gap-2 border-b border-zinc-100 px-4">
        <span className="truncate rounded-full bg-zinc-100 px-2.5 py-1 text-xs font-medium text-zinc-800">{target.label}</span>
        <Button v="ghost" size="icon" aria-label="Close" onClick={onClose}><X className="size-4" /></Button>
      </div>
      <div className="flex-1 space-y-3 overflow-y-auto px-4 py-3">
        {target.kind === 'my-agent' && mine && <p className="text-xs text-zinc-600">{mine.state}{mine.doing && ` · ${mine.doing}`}</p>}
        {!open ? (
          <div className="space-y-2">
            <p className="text-[13px] text-zinc-600">Reading the thread needs the Touch ID window.</p>
            <Button v="primary" onClick={() => void reopenWindow('Open the Touch ID window to read the thread.')}>Open the Touch ID window</Button>
          </div>
        ) : (
          <>
            {failed && !failed.ok && <p role="alert" className="text-xs text-rose-800">{outcomeLine(failed).text}</p>}
            {!failed && <p className="text-xs text-zinc-600">Loading the thread…</p>}
            {rows && rows.length === 0 && <p className="text-[13px] text-zinc-600">Nothing said yet.</p>}
            {rows && rows.length > 0 && <ul aria-label={`Thread with ${target.label}`} className="space-y-2.5">{rows.map((m) => target.kind === 'my-agent' ? (
              <li key={m.id} className="space-y-1">
                <ul><Bubble r={m} who={who} name={name} /></ul>
                {m.cites && m.cites.length > 0 && <div className="flex flex-col items-start gap-1">{m.cites.map((c) => <Cite key={c} entry={c} />)}</div>}
                {m.relay && <div className="flex flex-col items-start"><RelayCard id={m.id} relay={m.relay} hasOrchestrator={withOrch.has(m.relay.project)} /></div>}
              </li>
            ) : <Bubble key={m.id} r={m} who={who} name={name} />)}</ul>}
          </>
        )}
        {target.kind === 'story-discuss' && (
          <Card className="space-y-2 px-3 py-3">
            <p className="font-medium">Launch the story</p>
            <p className="text-xs text-zinc-600">{target.story} has no live session. {repo ? `Repository: ${repo}` : 'No repository with an absolute path is declared.'}</p>
            <div className="flex items-center gap-2">
              <input aria-label="Role" value={role} onChange={(e) => setRole(e.target.value)} className="h-8 w-32 rounded-md border border-zinc-300 px-2 text-[13px]" />
              <Button v="primary" disabled={!repo || !role.trim()} onClick={() => void launch()}>Launch</Button>
            </div>
            {launched && <p role={launched.state === 'blocked' || launched.state === 'failed' ? 'alert' : 'status'} className={launched.state === 'launched' ? 'text-xs text-emerald-800' : 'text-xs text-rose-800'}>{launched.text}</p>}
          </Card>
        )}
      </div>
      <div className="shrink-0 space-y-2 border-t border-zinc-100 px-4 py-3">
        {!target.session ? (
          <div className="space-y-2">
            <p className="font-medium">No agent started</p>
            {own && <Button v="primary" disabled={!!startWhy} title={startWhy ?? undefined} onClick={() => void act(START, { project: owner, repo }, 'Open the Touch ID window to start it: it starts a session.')}>{target.kind === 'my-agent' ? 'Start my agent' : 'Start it'}</Button>}
            {own && startWhy && <p role="status" className="text-xs text-amber-900">{startWhy}</p>}
          </div>
        ) : (
          <>
            {target.kind === 'my-agent' && (
              <div className="flex flex-wrap gap-1.5">
                {suggestions([...(byProject?.keys() ?? [])].filter((k) => k !== MY_AGENT)).map((t) => <button key={t} type="button" onClick={() => setText(t)} className="cursor-pointer rounded-full border border-zinc-300 bg-white px-2.5 py-1 text-xs">{t}</button>)}
              </div>
            )}
            <div className="flex items-end gap-2">
              <textarea
                aria-label={`Message to ${target.label}`}
                placeholder={`Message to ${target.label}`}
                rows={3}
                value={text}
                onChange={(e) => setText(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
                    e.preventDefault()
                    void send()
                  }
                }}
                className="min-h-9 flex-1 resize-y rounded-md border border-zinc-300 bg-white px-2.5 py-1.5 text-[13px]"
              />
              <Button v="primary" disabled={!msg.ok || sending || !can([SEND]).real} onClick={() => void send()}><Bot className="size-3.5" aria-hidden />Send</Button>
            </div>
            {over !== undefined && <p role="alert" className="text-xs text-rose-800">too long (over {over})</p>}
            {err && <p role="alert" className="text-xs text-rose-800">{err}</p>}
          </>
        )}
        {own && target.session && can([RETIRE]).real && !confirm && <Button v="danger" size="sm" onClick={() => setConfirm(true)}>Retire</Button>}
        {confirm && (
          <div role="group" aria-label="Confirm retire" className="flex items-center gap-3 text-[13px] text-rose-900">
            <span className="flex-1">Retire {target.kind === 'my-agent' ? 'my agent' : 'this orchestrator'}? Its session stops; its thread stays.</span>
            <Button v="ghost" onClick={() => setConfirm(false)}>Cancel</Button>
            <Button v="risky" onClick={() => void act(RETIRE, { project: owner }, 'Open the Touch ID window to retire it.').then(() => setConfirm(false))}>Retire it</Button>
          </div>
        )}
      </div>
    </aside>
  )
}

const GONE = 'Note not available'

/** One cited note: read by the interface itself (the card shows memory's text, never the agent's). */
function Cite({ entry }: { entry: string }) {
  const [open, setOpen] = useState(false)
  const c = splitCite(entry)
  const r = useRead('arbitre.kg.read', { id: c?.id ?? '', hops: 0 }, !!c)
  const d = r?.ok ? (r.data as Obj) : null
  const gone = !c || (r && (!r.ok || d?.withdrawn === true))
  const statement = d ? (str(d, 'statement') ?? '') : ''
  const label = gone ? GONE : statement ? (statement.length > 60 ? `${statement.slice(0, 60)}…` : statement) : (c?.scope ?? '')
  const Icon = c?.scope.startsWith('global:') ? Globe : BookOpen
  return (
    <div className="max-w-[80%]">
      <button type="button" aria-expanded={open} onClick={() => setOpen(!open)} className="flex cursor-pointer items-center gap-1.5 rounded-md border border-zinc-200 bg-white px-2 py-1 text-xs text-zinc-700">
        <Icon className="size-3.5" aria-hidden />
        <span className="truncate">{label}</span>
        {c && <Badge>{scopeLabel(c.scope)}</Badge>}
      </button>
      {open && (
        <div className="mt-1 rounded-md border border-zinc-200 bg-zinc-50 px-3 py-2 text-[13px]">
          {gone ? GONE : <p className="whitespace-pre-wrap">{statement}</p>}
          {!gone && list(d ?? {}, 'attestations').map((a, i) => <p key={i} className="text-xs text-zinc-600">Last confirmed by {str(a, 'author') ?? '?'}</p>).slice(-1)}
        </div>
      )}
    </div>
  )
}

/** The proposed message and Pass it: the click is the pilot's, behind the Touch ID window (never prompts). */
function RelayCard({ id, relay, hasOrchestrator }: { id: string; relay: Relay; hasOrchestrator: boolean }) {
  const { can, presence, run } = useStore()
  const [err, setErr] = useState('')
  const wait = !can([PASS]).real ? `Not available on this server: it lacks ${PASS}.` : !hasOrchestrator ? `No orchestrator for ${relay.project} to pass it to.` : needsWindow(presence?.open)
  const words = relay.push ? relayWords(relay) : ''
  const pass = async () => {
    setErr('')
    const r = await run(PASS, { message: id })
    if (r === null) setErr('Nothing was sent: the window closed or another action is running.')
    else if (!r.ok) setErr(outcomeLine(r).text)
  }
  return (
    <div className="max-w-[80%] rounded-md border border-indigo-200 bg-indigo-50 px-3 py-2 text-[13px]">
      <p className="text-xs font-medium text-indigo-900">Proposed message for the {relay.project} orchestrator</p>
      <p className="mt-1 whitespace-pre-wrap">{relay.text}</p>
      <div className="mt-2 flex flex-wrap items-center gap-2">
        {relay.push ? <span className={cx('text-xs', relay.state === 'delivered' ? 'text-emerald-800' : 'text-amber-900')}>{words}</span> : <Button v="primary" disabled={!!wait} onClick={() => void pass()}>Pass it</Button>}
        {!relay.push && wait && <span role="status" className="text-xs text-amber-900">{wait}</span>}
        {err && <span role="alert" className="text-xs text-rose-800">{err}</span>}
      </div>
    </div>
  )
}
