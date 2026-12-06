import { AlertTriangle, HelpCircle, Workflow, CheckCircle2, ChevronRight, Clock, Loader2, XCircle } from 'lucide-react'
import { sessionOf, type Gesture, type RunState } from '../data'
import { useStore } from '../store'
import { GestureLevel, useAlso } from './Levels'
import { ago, Button, cx, ProjectTag, RISK } from '../ui'

export const primaryLabel = (g: Gesture) => g.mine ? 'Done' : g.form === 'by_hand' || g.form === 'checklist' ? 'Open' : g.form === 'decision' ? 'Answer' : 'Authorize'
export const askedBy = (g: Gesture) => g.mine ? 'You' : g.tool === 'codex' ? 'Codex' : 'Claude'

export function RunLine({ r }: { r: RunState }) {
  const I = r.state === 'running' ? Loader2 : r.state === 'failed' ? XCircle : r.state === 'unknown' ? HelpCircle : r.state === 'refused' || r.state === 'deferred' ? Clock : CheckCircle2
  return (
    <span className={cx('inline-flex items-center gap-1.5 text-xs font-medium',
      r.state === 'running' ? 'text-indigo-700' : r.state === 'failed' ? 'text-rose-700' : r.state === 'unknown' ? 'text-amber-800' : r.state === 'refused' || r.state === 'deferred' || r.state === 'dismissed' ? 'text-zinc-500' : 'text-emerald-700')}>
      <I className={cx('size-3.5', r.state === 'running' && 'animate-spin')} />{r.text}{r.state !== 'running' && <span title="Prototype: nothing ran. The real product shows pending, applied or error from the server." className="ml-1 rounded bg-zinc-100 px-1 text-[10px] font-medium text-zinc-600 uppercase">simulated</span>}
    </span>
  )
}

export function GestureRow({ g, rank, compact }: { g: Gesture; rank?: number; compact?: boolean }) {
  const s = useStore()
  const r = s.runs[g.id]
  const ses = sessionOf(g)
  const cl = s.checklistOf(g)
  const unknown = r?.state === 'unknown'
  const also = useAlso()(g)
  const review = g.risk === 'high' || g.scope === 'merge' || !!s.criticalOf(g)
  // by-hand, checklist and decision requests always open the panel (one behaviour)
  const quick = () => g.form === 'decision' || g.form === 'checklist' || g.form === 'by_hand' ? s.openGesture(g.id) : s.act(g, g.mine ? 'done' : 'authorize')
  return (
    <div data-ann={rank === 1 ? 'row1' : undefined} role="button" tabIndex={0} aria-label={`${g.title}, ${RISK[g.risk].label}${g.stale ? ', source changed' : ''}. Open details`} onClick={() => s.openGesture(g.id)}
      onKeyDown={(e) => { if (e.target === e.currentTarget && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); s.openGesture(g.id) } }}
      className={cx('group relative flex cursor-pointer items-center gap-4 px-4 py-3 hover:bg-zinc-50 focus-visible:bg-indigo-50/40 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-indigo-500', g.stale && 'bg-zinc-50/80', unknown && 'bg-amber-50/70')}>
      <span className={cx('absolute top-3 bottom-3 left-0 w-[3px] rounded-r', RISK[g.risk].bar)} />
      {rank !== undefined && <span className="w-4 text-right text-xs font-medium tabular-nums text-zinc-500">{rank}</span>}
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2"><p className={cx('truncate font-medium', g.stale ? 'text-zinc-500 line-through decoration-zinc-400' : 'text-zinc-900')}>{g.title}</p>{g.stale && <span className="shrink-0 rounded-md bg-amber-100 px-1.5 py-0.5 text-[11px] font-medium text-amber-900">Source changed: not to do as is</span>}</div>
        <div className="mt-0.5 flex items-center gap-2 text-xs whitespace-nowrap text-zinc-500">
          {!compact && <><ProjectTag p={g.project} /><span>·</span></>}
          {g.orch ? <span className="inline-flex items-center gap-1 font-medium text-indigo-700"><Workflow className="size-3" />Orchestrator ·<button onClick={(e) => { e.stopPropagation(); s.openStory(g.project!, g.orch!) }} className="underline-offset-2 hover:underline cursor-pointer" title={`Open story ${g.orch}`}>{g.orch}</button></span>
            : <span className="truncate">{askedBy(g)}{ses ? ` in “${ses.name}”` : ''}</span>}<span>·</span><span>{g.mine ? (g.due ? `due ${g.due}` : 'no due date') : ago(g.age)}</span>
        </div>
        {cl && <Progress items={cl} />}
        {also.length > 0 && <p className="mt-1 flex items-center gap-1.5 text-xs font-medium text-amber-800"><AlertTriangle className="size-3.5" />Also requested: “{also[0].title}” by {askedBy(also[0])}{also.length > 1 && ` +${also.length - 1}`}</p>}
        {unknown && <p className="mt-1.5 flex items-center gap-1.5 text-xs font-medium text-amber-900"><HelpCircle className="size-3.5" />Outcome unknown, do not retry · executor lost contact · since {new Date(r!.at ?? Date.now()).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })}</p>}
        {!compact && !cl && !unknown && g.command && <code className={cx('mt-1.5 block truncate font-mono text-xs', g.stale ? 'text-zinc-500 line-through' : 'text-zinc-600')}>{g.command}</code>}
      </div>
      <GestureLevel g={g} />
      <div className="flex w-[190px] items-center justify-end gap-1.5" onClick={(e) => e.stopPropagation()}>
        {unknown ? <Button size="sm" v="primary" onClick={() => s.checkLive(g)}>Check live state</Button> : r ? <span aria-live="polite"><RunLine r={r} /></span> : g.stale ? <Button size="sm" onClick={() => s.openGesture(g.id)}>Re-check</Button> : <>
          <Button size="sm" v="ghost" className="opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 focus-visible:opacity-100" onClick={() => s.openGesture(g.id)}>Details</Button>
          {/* high risk and merges always go through the panel, which shows what and into what */}
          {review ? <Button size="sm" onClick={() => s.openGesture(g.id)}>Review</Button> : <Button size="sm" v="primary" onClick={quick}>{primaryLabel(g)}</Button>}
        </>}
      </div>
      <ChevronRight className="size-4 text-zinc-300 group-hover:text-zinc-500" />
    </div>
  )
}

export function Progress({ items }: { items: { done: boolean }[] }) {
  const n = items.filter((c) => c.done).length
  return (
    <span className="mt-1.5 flex items-center gap-2 text-xs font-medium text-zinc-600">
      <span className="h-1.5 w-28 overflow-hidden rounded-full bg-zinc-100"><span className={cx('block h-full rounded-full', n === items.length ? 'bg-emerald-500' : 'bg-violet-500')} style={{ width: `${(n / items.length) * 100}%` }} /></span>
      <span className="tabular-nums">{n}/{items.length}</span> sub-steps done
    </span>
  )
}
