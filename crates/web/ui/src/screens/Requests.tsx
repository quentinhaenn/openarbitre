// Request rows shared by the project page: a request, the pinned ones and a plan awaiting review.
import { ChevronRight } from 'lucide-react'
import { deferredLine, folder, goAgain, isDeferred, isPinned, rowVerb, subsCount, type Card as RequestCard } from '../card.ts'
import { go } from '../route.ts'
import { DECLARED_NOTE, type Basis } from '../projects.ts'
import { type PlanEntry } from '../progress.ts'
import { useStore } from '../store.tsx'
import { ago, Badge, Button, Card, CardHead, cx, LevelBadge } from '../ui.tsx'
import { openStory } from './Story.tsx'

/** `project` names where the request sits when the list mixes projects; `basis` says how the server placed it. */
export function Row({ c, rank, project, basis }: { c: RequestCard; rank: number; project?: string; basis?: Basis }) {
  const s = useStore()
  const again = goAgain(c)
  const stale = c.state === 'stale' && !again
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
      className={cx('group flex cursor-pointer items-center gap-4 px-4 py-3 hover:bg-page focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-action', stale && 'bg-page')}
    >
      <span className="w-4 text-right text-xs font-medium text-soft tabular-nums">{rank}</span>
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <p className={cx('truncate font-medium', stale ? 'text-soft line-through' : 'text-ink')}>{c.title}</p>
          {stale && <span className="shrink-0 rounded-md bg-attention/15 px-1.5 py-0.5 text-sm font-medium text-attention">Source changed: not to do as is</span>}
          {again && <span className="shrink-0 rounded-md bg-attention/15 px-1.5 py-0.5 text-sm font-medium text-attention">Pull request moved: authorize again</span>}
        </div>
        <div className="mt-0.5 flex items-center gap-2 text-xs whitespace-nowrap text-soft">
          {folder(c.copy) && <span title={c.copy}>{folder(c.copy)}</span>}
          <span>· asked {ago(c.modifiedAt)}</span>
          {isDeferred(c, Date.now()) && <span>· {deferredLine(c).toLowerCase()}</span>}
          {project && <span>· {project}</span>}
          {basis === 'declared' && <span>· {DECLARED_NOTE}</span>}
          {!c.verified && <span>· unverified depositor</span>}
        </div>
        {c.run === 'unknown' ? (
          <p className="mt-1 text-sm font-medium text-attention">{c.unknownLine}</p>
        ) : c.run === 'failed' ? (
          <p className="mt-1 text-sm font-medium text-error">{c.status}</p>
        ) : (
          c.state === 'executing' && <p className="mt-1 text-xs font-medium text-action">{c.status}</p>
        )}
        {c.kind === 'authorize' && c.command && <code className={cx('mt-1.5 block truncate font-mono text-xs', stale ? 'text-soft line-through' : 'text-soft')}>{c.command}</code>}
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
      <ChevronRight className="size-4 text-soft" aria-hidden />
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
      <ul className="divide-y divide-line border-t border-line">
        {pinned.map((c) => {
          const { done, total } = subsCount(c)
          return (
            <li key={c.id}>
              <button className="flex w-full cursor-pointer items-center gap-4 px-4 py-3 text-left hover:bg-page" onClick={() => go({ page: 'cockpit', g: c.id })}>
                <span className="min-w-0 flex-1 truncate font-medium">{c.title}</span>
                <span className="h-1.5 w-24 overflow-hidden rounded-full bg-hover" aria-hidden><span className="block h-full bg-action" style={{ width: `${(done / total) * 100}%` }} /></span>
                <span className="w-10 text-right text-xs text-soft tabular-nums">{done}/{total}</span>
              </button>
            </li>
          )
        })}
      </ul>
    </Card>
  )
}

/** A story whose plan waits for the pilot, listed with the requests (one count with the project page). */
export function PlanRow({ e, project }: { e: PlanEntry; project?: string }) {
  return (
    <div role="button" tabIndex={0} onClick={() => openStory(e.story, project)} onKeyDown={(k) => k.key === 'Enter' && openStory(e.story, project)} className="flex cursor-pointer items-center gap-4 px-4 py-3 hover:bg-page">
      <span className="min-w-0 flex-1 truncate font-medium">{e.title}</span>
      <Badge className="bg-attention/10 text-attention ring-1 ring-attention/40">Plan review</Badge>
      <Button size="sm" onClick={(ev) => { ev.stopPropagation(); openStory(e.story, project) }}>Review</Button>
    </div>
  )
}
