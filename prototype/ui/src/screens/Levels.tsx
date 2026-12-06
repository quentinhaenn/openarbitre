// Count badges by criticality: red "look up now" (critical + high) and grey (the rest); full breakdown on hover.
import { PR_DETAIL, type Gesture, type PR } from '../data'
import { useStore } from '../store'
import { ShieldAlert } from 'lucide-react'
import { Badge, cx, RiskBadge } from '../ui'

export type Level = 'critical' | 'high' | 'medium' | 'low' | 'trivial'
const ORDER: Level[] = ['critical', 'high', 'medium', 'low', 'trivial']

export function useLevels() {
  const s = useStore()
  const ofGesture = (g: Gesture): Level => s.criticalOf(g) ? 'critical' : g.risk === 'high' ? 'high' : g.risk === 'medium' ? 'medium' : g.risk === 'low' || g.risk === 'hands' ? 'low' : 'trivial'
  const ofPr = (p: PR): Level => {
    const d = PR_DETAIL[p.n]
    if (d?.invariants.some(([, ok]) => !ok)) return 'critical'
    const r = d?.decisions.map((x) => x.risk) ?? []
    return r.includes('high') ? 'high' : r.includes('medium') ? 'medium' : r.length ? 'low' : 'trivial'
  }
  return { ofGesture, ofPr }
}

export function LevelCount({ levels, className }: { levels: Level[]; className?: string }) {
  if (!levels.length) return null
  const n = (l: Level) => levels.filter((x) => x === l).length
  const urgent = n('critical') + n('high'), rest = levels.length - urgent
  const tip = ORDER.map((l) => `${l[0].toUpperCase()}${l.slice(1)}: ${n(l)}`).join('\n')
  const label = `${urgent ? `${urgent} to look at now (critical or high), ` : ''}${rest} other${rest === 1 ? '' : 's'}`
  return (
    <span title={tip} aria-label={label} className={cx('inline-flex items-center gap-1 text-[11px] font-semibold tabular-nums', className)}>
      {urgent > 0 && <span className="inline-flex items-center gap-1 rounded-full bg-rose-600 py-px pr-1.5 pl-1 text-white"><span className="size-1.5 rounded-full bg-white" />{urgent}</span>}
      {rest > 0 && <span className="rounded-full bg-zinc-100 px-1.5 py-px text-zinc-900 ring-1 ring-zinc-300">{rest}</span>}
    </span>
  )
}

// In lists each level keeps its colour, icon and word; critical (a critical target) gets its own badge.
export function GestureLevel({ g, full }: { g: Gesture; full?: boolean }) {
  const crit = useStore().criticalOf(g)
  return crit ? <span title={`Critical target “${crit}” (Settings › Safety): Touch ID is asked before every go`}><Badge className="bg-rose-600 text-white"><ShieldAlert className="size-3" />{full ? 'Critical · Touch ID on every go' : 'Critical · Touch ID'}</Badge></span> : <RiskBadge risk={g.risk} />
}

// Other active requests on the same object (PR, deploy target): the server must flag these; here derived from the object locator.
export function useAlso() {
  const s = useStore()
  return (g: Gesture) => g.stale || !g.object ? [] : s.open.filter((x) => x.id !== g.id && !x.stale && x.object?.locator === g.object!.locator)
}
