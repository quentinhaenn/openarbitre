// The usage gauges of the top bar (ST-43) and the hook the shell uses for them and for the 80 % banners.
import { Gauge, Lock } from 'lucide-react'
import { useEffect, useState } from 'react'
import { GREYED } from './greyed.ts'
import { useRead, useStore } from './store.tsx'
import { cx } from './ui.tsx'
import { ACTION, usageView, windowHint, type UsageView, type WindowView } from './usage.ts'

export type Usage = { greyed: true } | { greyed: false; view: UsageView | null; failed: boolean }

/** Re-read with the store, recomputed every 30 s so ages and resets stay true. */
export function useUsage(): Usage {
  const { can } = useStore()
  const r = useRead(ACTION)
  const [now, setNow] = useState(Date.now())
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 30_000)
    return () => clearInterval(t)
  }, [])
  if (!can([ACTION]).real) return { greyed: true }
  return { greyed: false, view: r?.ok ? usageView(r.data, now) : null, failed: r?.ok === false }
}

function Chip({ label, which, v }: { label: string; which: 'five_hour' | 'seven_day'; v: WindowView }) {
  const high = v.level === 'high'
  return (
    <span title={`${label} usage: ${v.text}. ${windowHint(which, v)}`} className={cx('flex h-7 items-center gap-1.5 rounded-full px-2.5 text-sm font-medium whitespace-nowrap ring-1', high ? 'bg-error/10 text-error ring-error/40' : 'bg-surface text-soft ring-line-strong')}>
      <span className="sr-only">{`${label} usage: ${v.text}`}</span>
      <span aria-hidden className="flex items-center gap-1.5">
        <span>{label}</span> {/* its own flex item: the gap holds without the meter */}
        {v.pct !== undefined && (
          <span className="h-1 w-8 overflow-hidden max-md:hidden rounded-full bg-track">
            <span className={cx('block h-full', high ? 'bg-error' : 'bg-soft')} style={{ width: `${v.pct}%` }} />
          </span>
        )}
        {v.short}
      </span>
    </span>
  )
}

export function UsageChips({ usage }: { usage: Usage }) {
  if (usage.greyed) {
    const g = GREYED.usage
    return (
      <span aria-disabled="true" title={`${g.title}: not implemented yet. Made real by ${g.story}.`} className="flex h-7 items-center gap-1.5 rounded-full border border-dashed border-line-strong bg-page px-2.5 text-xs whitespace-nowrap text-soft">
        <Lock className="size-3" aria-hidden />
        Usage unavailable
      </span>
    )
  }
  if (usage.failed)
    return (
      <span title="cannot read the usage" className="flex h-7 items-center gap-1.5 rounded-full bg-surface px-2.5 text-xs whitespace-nowrap text-soft ring-1 ring-line-strong">
        <Gauge className="size-3.5" aria-hidden />
        Usage: cannot read the usage
      </span>
    )
  if (!usage.view) return null
  return (
    <div role="group" aria-label="Usage" className="flex items-center gap-1.5">
      <Chip label="5 h" which="five_hour" v={usage.view.five_hour} />
      <Chip label="7 d" which="seven_day" v={usage.view.seven_day} />
    </div>
  )
}
