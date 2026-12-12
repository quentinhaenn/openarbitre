// The agent panel (ST-177): a right-side drawer to talk to the agent of the view in scope; logic in agentPanel.ts.
import { Bot, X } from 'lucide-react'
import { useEffect, useState } from 'react'
import { list } from '../api.ts'
import { composeMessage, launchInput, launchState, mergeThread, referenceLine, resolveTarget, type Launch } from '../agentPanel.ts'
import { outcomeLine } from '../card.ts'
import { toSession } from '../model.ts'
import { firstRepo, MY_AGENT, PUSHES, RETIRE, SEND, START, suggestions, THREAD, toPushes, toThread, type ThreadRow } from '../orchestrator.ts'
import { useRoute } from '../route.ts'
import { useScope } from '../scope.ts'
import { useSelection } from '../selection.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Button, Card } from '../ui.tsx'
import { Bubble, useOrchestrators } from './Orchestrator.tsx'

const CLOSED = 'Nothing was sent: the Touch ID window is closed.'

/** The drawer; mounted only while open, so nothing is read when it is closed. Esc closes. */
export function AgentPanel({ onClose }: { onClose: () => void }) {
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
  const [role, setRole] = useState('coder')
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
  const startWhy = !can([START]).real ? `Not available on this server: it lacks ${START}.` : !repo ? 'No repository with an absolute path is declared.' : null
  const name = target.kind === 'my-agent' ? 'My agent' : target.kind === 'story' ? 'Agent' : 'Orchestrator'
  const who = target.kind === 'my-agent' ? 'my agent' : target.kind === 'story' ? 'the session' : undefined

  return (
    <aside role="dialog" aria-label="Agent panel" className="fixed inset-y-0 right-0 z-30 flex w-[440px] max-w-[92vw] flex-col border-l border-zinc-200 bg-white shadow-2xl">
      <div className="flex h-12 shrink-0 items-center justify-between gap-2 border-b border-zinc-100 px-4">
        <span className="truncate rounded-full bg-zinc-100 px-2.5 py-1 text-xs font-medium text-zinc-800">{target.label}</span>
        <Button v="ghost" size="icon" aria-label="Close" onClick={onClose}><X className="size-4" /></Button>
      </div>
      <div className="flex-1 space-y-3 overflow-y-auto px-4 py-3">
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
            {rows && rows.length > 0 && <ul aria-label={`Thread with ${target.label}`} className="space-y-2.5">{rows.map((m) => <Bubble key={m.id} r={m} who={who} name={name} />)}</ul>}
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
