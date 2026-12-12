// The orchestrator of a project (frames 01a.3, 01b.1): its line, start and retire; the chat is the agent panel.
import { Workflow } from 'lucide-react'
import { useState } from 'react'
import { outcomeLine } from '../card.ts'
import { STATE } from '../model.ts'
import { deliveryWords, firstRepo, LIST, lineOf, needsWindow, RETIRE, START, toOrchestrators, type Orchestrator, type ThreadRow } from '../orchestrator.ts'
import { useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, cx, ago } from '../ui.tsx'

/** The orchestrators by project from one read; `real` is false when the server does not offer the list. */
export function useOrchestrators(): { real: boolean; byProject: Map<string, Orchestrator> | null } {
  const { can } = useStore()
  const real = can([LIST]).real
  const r = useRead(LIST, {}, real)
  return { real, byProject: real && r?.ok ? toOrchestrators(r.data) : null }
}

/** The line's words as one run of text, for a card and the home. */
function Words({ o }: { o: Orchestrator }) {
  const l = lineOf(o)
  return (
    <>
      {l.doing && <span>{l.doing}{l.age && <span className="text-zinc-500"> ({l.age})</span>}</span>}
      {l.pending && <span className="text-amber-900">{l.pending}</span>}
      {l.alert && <span className="text-amber-900">{l.alert}</span>}
      {l.warn && <span className="text-amber-900">{l.warn}</span>}
    </>
  )
}

/** Frame 01a.3: the line under the project name on an overview card. */
export function OrchestratorCardLine({ o }: { o: Orchestrator }) {
  return (
    <p className="flex flex-wrap items-center gap-x-2 text-xs text-zinc-600">
      <Workflow className="size-3.5 text-indigo-700" aria-hidden />
      <span>Orchestrator · {lineOf(o).label.toLowerCase()}</span>
      <Words o={o} />
    </p>
  )
}

/** One row of a thread: the pilot's on the right with its delivery in words, the other's on the left. */
export function Bubble({ r, who, name = 'Orchestrator' }: { r: ThreadRow; who?: string; name?: string }) {
  const mine = r.from === 'pilot'
  const words = deliveryWords(r, who)
  const bad = r.state === 'failed' || r.state === 'skipped'
  return (
    <li className={cx('flex flex-col gap-0.5', mine ? 'items-end' : 'items-start')}>
      <p className={cx('max-w-[80%] rounded-lg px-3 py-2 text-[13px] whitespace-pre-wrap', mine ? 'bg-zinc-900 text-white' : 'bg-zinc-100 text-zinc-900')}>{r.text}</p>
      <p className="text-[11px] text-zinc-600">
        {mine ? 'You' : name} · <time title={new Date(r.at).toISOString()}>{ago(r.at)}</time>
        {words && <span className={cx('ml-1.5', bad ? 'font-medium text-rose-800' : r.state === 'delivered' ? 'text-emerald-800' : 'text-amber-900')}>{words}</span>}
      </p>
    </li>
  )
}

/** Frame 01b.1: the orchestrator in one line, Retire; or Start it when there is none. */
export function OrchestratorLine({ project, repos }: { project: string; repos: string[] }) {
  const { can, presence, run, setSay } = useStore()
  const { real, byProject } = useOrchestrators()
  const [confirm, setConfirm] = useState(false)
  if (!real) return <Card className="border-dashed bg-zinc-50 px-4 py-3 text-[13px] text-zinc-600" aria-disabled="true">Orchestrator: not available on this server (it lacks {LIST}).</Card>
  if (!byProject) return <Card className="px-4 py-3 text-[13px] text-zinc-600" aria-busy="true">Orchestrator…</Card>
  const o = byProject.get(project)
  const wait = needsWindow(presence?.open)
  const act = async (action: string, input: Record<string, unknown>) => {
    const r = await run(action, input)
    if (r) setSay(outcomeLine(r))
    return r
  }
  if (!o) {
    const repo = firstRepo(repos)
    const why = !can([START]).real ? `Not available on this server: it lacks ${START}.` : !repo ? 'This project has no repository with an absolute path: declare one first.' : wait ? 'Open the Touch ID window to start it: it starts a session.' : null
    return (
      <Card className="flex items-center gap-3 px-4 py-3">
        <Workflow className="size-5 text-zinc-500" aria-hidden />
        <div className="min-w-0 flex-1">
          <p className="font-medium">No orchestrator for this project</p>
          {why && <p role="status" className="text-xs text-amber-900">{why}</p>}
        </div>
        <Button v="primary" disabled={!!why} onClick={() => void act(START, { project, repo })}>Start it</Button>
      </Card>
    )
  }
  const l = lineOf(o)
  const st = STATE[o.state] ?? STATE.unknown
  const retire = can([RETIRE]).real
  return (
    <Card className="overflow-hidden">
      <div className="flex flex-wrap items-center gap-3 px-4 py-3">
        <Workflow className="size-5 text-indigo-700" aria-hidden />
        <p className="flex min-w-0 flex-1 flex-wrap items-center gap-x-2 text-[13px] text-zinc-700">
          <span className="font-semibold text-zinc-900">Orchestrator</span>
          <Words o={o} />
        </p>
        <Badge><span className={cx('size-1.5 rounded-full', st.dot)} aria-hidden />{l.label}</Badge>
        {retire && !confirm && <Button v="danger" disabled={!!wait} title={wait ?? undefined} onClick={() => setConfirm(true)}>Retire</Button>}
      </div>
      {confirm && (
        <div role="group" aria-label="Confirm retire" className="flex flex-wrap items-center gap-3 border-t border-zinc-100 bg-rose-50 px-4 py-2.5 text-[13px] text-rose-900">
          <span className="min-w-0 flex-1">Retire this orchestrator? Its session stops and is released; its thread and working copy stay. You can start a new one.</span>
          <Button v="ghost" onClick={() => setConfirm(false)}>Cancel</Button>
          <Button v="risky" disabled={!!wait} onClick={() => void act(RETIRE, { project }).then(() => setConfirm(false))}>Retire it</Button>
        </div>
      )}
      {wait && confirm && <p role="status" className="px-4 pb-2 text-xs text-amber-900">{wait}</p>}
    </Card>
  )
}
