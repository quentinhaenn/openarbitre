// Request rows shared by the project page: a request, the pinned ones and a plan awaiting review.
import { ChevronRight } from 'lucide-react'
import { deferredLine, folder, isDeferred, isPinned, rowVerb, subsCount, type Card as RequestCard } from '../card.ts'
import { go } from '../route.ts'
import { DECLARED_NOTE, type Basis } from '../projects.ts'
import { type PlanEntry } from '../progress.ts'
import { useStore } from '../store.tsx'
import { ago, Badge, Button, Card, CardHead, cx, LevelBadge } from '../ui.tsx'
import { openStory } from './Story.tsx'

/** `project` names where the request sits when the list mixes projects; `basis` says how the server placed it. */
export function Row({ c, rank, project, basis }: { c: RequestCard; rank: number; project?: string; basis?: Basis }) {
  const s = useStore()
  const stale = c.state === 'stale'
  const open = () => go({ page: 'cockpit', g: c.id })
  const verb = rowVerb(c)
  return (
    <div
      role="button"
      tabIndex={0}
      aria-label={`${c.title}${stale ? ', source changed' : ''}. Open details`}
      onClick={open}
      onKeyDown={(e) => {
        if (e.target === e.currentTarget && (e.key === 'Enter' || e.key === ' ')) {
          e.preventDefault()
          open()
        }
      }}
      className={cx('group flex cursor-pointer items-center gap-4 px-4 py-3 hover:bg-zinc-50 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-indigo-600', stale && 'bg-zinc-50')}
    >
      <span className="w-4 text-right text-xs font-medium text-zinc-600 tabular-nums">{rank}</span>
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <p className={cx('truncate font-medium', stale ? 'text-zinc-600 line-through' : 'text-zinc-900')}>{c.title}</p>
          {stale && <span className="shrink-0 rounded-md bg-amber-100 px-1.5 py-0.5 text-[11px] font-medium text-amber-900">Source changed: not to do as is</span>}
        </div>
        <div className="mt-0.5 flex items-center gap-2 text-xs whitespace-nowrap text-zinc-600">
          {folder(c.copy) && <span title={c.copy}>{folder(c.copy)}</span>}
          <span>· asked {ago(c.modifiedAt)}</span>
          {isDeferred(c, Date.now()) && <span>· {deferredLine(c).toLowerCase()}</span>}
          {project && <span>· {project}</span>}
          {basis === 'declared' && <span>· {DECLARED_NOTE}</span>}
          {!c.verified && <span>· unverified depositor</span>}
        </div>
        {c.run === 'unknown' ? (
          <p className="mt-1 text-xs font-medium text-amber-900">{c.unknownLine}</p>
        ) : c.run === 'failed' ? (
          <p className="mt-1 text-xs font-medium text-rose-800">{c.status}</p>
        ) : (
          c.state === 'executing' && <p className="mt-1 text-xs font-medium text-indigo-800">{c.status}</p>
        )}
        {c.kind === 'authorize' && c.command && <code className={cx('mt-1.5 block truncate font-mono text-xs', stale ? 'text-zinc-600 line-through' : 'text-zinc-700')}>{c.command}</code>}
      </div>
      <LevelBadge c={c} />
      <div className="flex w-[130px] items-center justify-end" onClick={(e) => e.stopPropagation()}>
        <Button
          size="sm"
          v={verb === 'Authorize' ? 'primary' : 'outline'}
          onClick={() => (verb === 'Authorize' ? void s.act(c, { t: 'go' }) : verb === 'Re-check' ? void s.recheck() : verb === 'Check live state' ? void s.checkLive() : open())}
        >
          {verb}
        </Button>
      </div>
      <ChevronRight className="size-4 text-zinc-500" aria-hidden />
    </div>
  )
}

/** "In progress for you" (frame 10a): requests with sub-steps still open, above the ranked list. */
export function Pinned({ cards }: { cards: RequestCard[] }) {
  const pinned = cards.filter(isPinned)
  if (pinned.length === 0) return null
  return (
    <Card className="overflow-hidden">
      <CardHead title="In progress for you" sub="Requests with sub-steps you have not ticked all." />
      <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
        {pinned.map((c) => {
          const { done, total } = subsCount(c)
          return (
            <li key={c.id}>
              <button className="flex w-full cursor-pointer items-center gap-4 px-4 py-3 text-left hover:bg-zinc-50" onClick={() => go({ page: 'cockpit', g: c.id })}>
                <span className="min-w-0 flex-1 truncate font-medium">{c.title}</span>
                <span className="h-1.5 w-24 overflow-hidden rounded-full bg-zinc-100" aria-hidden><span className="block h-full bg-indigo-600" style={{ width: `${(done / total) * 100}%` }} /></span>
                <span className="w-10 text-right text-xs text-zinc-700 tabular-nums">{done}/{total}</span>
              </button>
            </li>
          )
        })}
      </ul>
    </Card>
  )
}

/** A story whose plan waits for the pilot, listed with the requests (one count with the project page). */
export function PlanRow({ e }: { e: PlanEntry }) {
  return (
    <div role="button" tabIndex={0} onClick={() => openStory(e.story)} onKeyDown={(k) => k.key === 'Enter' && openStory(e.story)} className="flex cursor-pointer items-center gap-4 px-4 py-3 hover:bg-zinc-50">
      <span className="min-w-0 flex-1 truncate font-medium">{e.title}</span>
      <Badge className="bg-amber-50 text-amber-900 ring-1 ring-amber-300">Plan review</Badge>
      <Button size="sm" onClick={(ev) => { ev.stopPropagation(); openStory(e.story) }}>Review</Button>
    </div>
  )
}
