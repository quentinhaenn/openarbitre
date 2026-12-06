import { Workflow, CheckCircle2, ChevronRight, Clock, Loader2, XCircle } from 'lucide-react'
import { sessionOf, type Gesture, type RunState } from '../data'
import { useStore } from '../store'
import { ago, Button, cx, ProjectTag, RISK, RiskBadge } from '../ui'

export const primaryLabel = (g: Gesture) => g.mine ? 'Mark done' : g.form === 'by_hand' ? 'I did it' : g.form === 'decision' ? 'Choose' : 'Authorize'
export const askedBy = (g: Gesture) => g.mine ? 'You' : g.tool === 'codex' ? 'Codex' : 'Claude'

export function RunLine({ r }: { r: RunState }) {
  const I = r.state === 'running' ? Loader2 : r.state === 'failed' ? XCircle : r.state === 'refused' || r.state === 'deferred' ? Clock : CheckCircle2
  return (
    <span className={cx('inline-flex items-center gap-1.5 text-xs font-medium',
      r.state === 'running' ? 'text-indigo-700' : r.state === 'failed' ? 'text-rose-700' : r.state === 'refused' || r.state === 'deferred' ? 'text-zinc-500' : 'text-emerald-700')}>
      <I className={cx('size-3.5', r.state === 'running' && 'animate-spin')} />{r.text}
    </span>
  )
}

export function GestureRow({ g, rank, compact }: { g: Gesture; rank?: number; compact?: boolean }) {
  const s = useStore()
  const r = s.runs[g.id]
  const ses = sessionOf(g)
  const quick = () => g.form === 'decision' ? s.openGesture(g.id) : s.act(g, g.mine || g.form === 'by_hand' ? 'done' : 'authorize')
  return (
    <div onClick={() => s.openGesture(g.id)} className="group relative flex cursor-pointer items-center gap-4 px-4 py-3 hover:bg-zinc-50">
      <span className={cx('absolute top-3 bottom-3 left-0 w-[3px] rounded-r', RISK[g.risk].bar)} />
      {rank !== undefined && <span className="w-4 text-right text-xs font-medium tabular-nums text-zinc-400">{rank}</span>}
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2"><p className="truncate font-medium text-zinc-900">{g.title}</p>{g.stale && <span className="text-[11px] text-amber-700">source changed</span>}</div>
        <div className="mt-0.5 flex items-center gap-2 text-xs whitespace-nowrap text-zinc-500">
          {!compact && <><ProjectTag p={g.project} /><span>·</span></>}
          {g.orch ? <span className="inline-flex items-center gap-1 font-medium text-indigo-700"><Workflow className="size-3" />Orchestrator ·<button onClick={(e) => { e.stopPropagation(); s.openStory(g.project!, g.orch!) }} className="underline-offset-2 hover:underline cursor-pointer" title={`Open story ${g.orch}`}>{g.orch}</button></span>
            : <span className="truncate">{askedBy(g)}{ses ? ` in “${ses.name}”` : ''}</span>}<span>·</span><span>{g.mine ? (g.due ? `due ${g.due}` : 'no due date') : ago(g.age)}</span>
        </div>
        {!compact && g.command && <code className="mt-1.5 block truncate font-mono text-xs text-zinc-600">{g.command}</code>}
      </div>
      <RiskBadge risk={g.risk} />
      <div className="flex w-[190px] items-center justify-end gap-1.5" onClick={(e) => e.stopPropagation()}>
        {r ? <RunLine r={r} /> : <>
          <Button size="sm" v="ghost" className="opacity-0 group-hover:opacity-100" onClick={() => s.openGesture(g.id)}>Details</Button>
          <Button size="sm" v={g.risk === 'high' ? 'outline' : 'primary'} onClick={g.risk === 'high' ? () => s.openGesture(g.id) : quick}>{g.risk === 'high' ? 'Review' : primaryLabel(g)}</Button>
        </>}
      </div>
      <ChevronRight className="size-4 text-zinc-300 group-hover:text-zinc-500" />
    </div>
  )
}
