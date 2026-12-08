// "My agent" (frame 01a.2): the cross-project chat, its cite chips and the relay card (ST-71). The thread and box are the orchestrator's.
import { BookOpen, Globe, Sparkles } from 'lucide-react'
import { scopeLabel } from '../projects.ts'
import { useState } from 'react'
import { list, str, type Obj } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { firstRepo, MY_AGENT, needsWindow, PASS, relayWords, RETIRE, splitCite, START, suggestions, THREAD, toThread, type Relay, type ThreadRow } from '../orchestrator.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, cx } from '../ui.tsx'
import { Bubble, MessageBox, useOrchestrators } from './Orchestrator.tsx'

const GONE = 'Note not available'

/** One cited note: read by the interface itself (the card shows memory's text, never the agent's). */
function Cite({ entry }: { entry: string }) {
  const [open, setOpen] = useState(false)
  const c = splitCite(entry)
  const r = useRead('arbitre.memory.read', { project: c?.scope ?? '', id: c?.id ?? '' }, !!c)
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

function Row({ m, orchestrators }: { m: ThreadRow; orchestrators: Set<string> }) {
  return (
    <div className="space-y-1">
      <Bubble r={m} who="my agent" name="My agent" />
      {m.cites && m.cites.length > 0 && <div className="flex flex-col items-start gap-1">{m.cites.map((c) => <Cite key={c} entry={c} />)}</div>}
      {m.relay && <div className="flex flex-col items-start"><RelayCard id={m.id} relay={m.relay} hasOrchestrator={orchestrators.has(m.relay.project)} /></div>}
    </div>
  )
}

export function MyAgent() {
  const { can, presence, run, setSay } = useStore()
  const { real, byProject } = useOrchestrators()
  const pr = useProjects()
  const o = byProject?.get(MY_AGENT)
  const thread = useRead(THREAD, { project: MY_AGENT }, !!o)
  const [confirm, setConfirm] = useState(false)
  const repos = (pr.data?.projects ?? []).flatMap((p) => p.repos).filter((r) => r.startsWith('/'))
  const [repo, setRepo] = useState('')
  const [fill, setFill] = useState('')
  const wait = needsWindow(presence?.open)
  const act = async (action: string, input: Record<string, unknown>) => {
    const r = await run(action, input)
    if (r) setSay(outcomeLine(r))
  }
  const withOrch = new Set([...(byProject?.keys() ?? [])].filter((k) => k !== MY_AGENT))
  const rows = thread?.ok ? toThread(thread.data) : null
  return (
    <Card className="space-y-3 px-4 py-3.5" aria-label="My agent">
      <div className="flex items-center gap-2">
        <Sparkles className="size-4 text-indigo-700" aria-hidden />
        <h2 className="text-sm font-semibold text-zinc-900">My agent</h2>
      </div>
      <p className="text-xs text-zinc-600">Above the project orchestrators. Reads every project’s knowledge and the global notes; can pass a message to an orchestrator.</p>
      {!real && <p className="text-[13px] text-zinc-600">Not available on this server.</p>}
      {real && byProject && !o && (
        <div className="space-y-2">
          <p className="font-medium">No agent started</p>
          <div className="flex flex-wrap items-center gap-2">
            <select aria-label="Repository" value={repo || firstRepo(repos) || ''} onChange={(e) => setRepo(e.target.value)} className="h-9 rounded-md border border-zinc-300 bg-white px-2 text-[13px]">
              {repos.map((r) => <option key={r}>{r}</option>)}
            </select>
            <Button v="primary" disabled={!can([START]).real || !(repo || firstRepo(repos)) || !!wait} title={wait ?? undefined} onClick={() => void act(START, { project: MY_AGENT, repo: repo || firstRepo(repos) })}>Start my agent</Button>
          </div>
          {wait && <p role="status" className="text-xs text-amber-900">{wait}</p>}
        </div>
      )}
      {o && (
        <>
          <p className="text-xs text-zinc-600">{o.state}{o.doing && ` · ${o.doing}`}</p>
          {rows && rows.length === 0 && <p className="text-[13px] text-zinc-600">Nothing said yet.</p>}
          {rows && rows.length > 0 && <ul aria-label="Thread with my agent" className="max-h-96 space-y-2.5 overflow-y-auto">{rows.map((m) => <li key={m.id}><Row m={m} orchestrators={withOrch} /></li>)}</ul>}
          <div className="flex flex-wrap gap-1.5">
            {suggestions([...withOrch]).map((t) => <button key={t} type="button" onClick={() => setFill(t)} className="cursor-pointer rounded-full border border-zinc-300 bg-white px-2.5 py-1 text-xs">{t}</button>)}
          </div>
          <MessageBox key={fill} session={o.session} label="Ask across all projects…" initial={fill} />
          {can([RETIRE]).real && !confirm && <Button v="danger" disabled={!!wait} title={wait ?? undefined} onClick={() => setConfirm(true)}>Retire</Button>}
          {confirm && (
            <div role="group" aria-label="Confirm retire" className="flex items-center gap-3 text-[13px] text-rose-900">
              <span className="flex-1">Retire my agent? Its session stops; the thread stays.</span>
              <Button v="ghost" onClick={() => setConfirm(false)}>Cancel</Button>
              <Button v="risky" disabled={!!wait} onClick={() => void act(RETIRE, { project: MY_AGENT }).then(() => setConfirm(false))}>Retire it</Button>
            </div>
          )}
        </>
      )}
    </Card>
  )
}
