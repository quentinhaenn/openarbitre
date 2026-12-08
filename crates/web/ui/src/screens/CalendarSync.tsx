// "Sync to calendar": the preview of what would be written, grouped by environment, then the apply behind Touch ID (ST-15b).
import { CalendarSync as Icon } from 'lucide-react'
import { useState } from 'react'
import { read, type Result } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { byEnvironment, countsLine, opLine, SYNC_INPUT, SYNC_NEEDS, toSync, unresolvedLine, type Sync } from '../calendarSync.ts'
import { KIND } from '../timeline.ts'
import { useStore } from '../store.tsx'
import { Button, cx } from '../ui.tsx'

export function CalendarSync() {
  const s = useStore()
  const [sync, setSync] = useState<Sync | null>(null)
  const previewReal = s.can([...SYNC_NEEDS.preview]).real
  const applyReal = s.can([...SYNC_NEEDS.apply]).real
  const show = (x: Result) => {
    const v = x.ok ? toSync(x.data) : null
    if (v) setSync(v)
    else s.setSay(outcomeLine(x))
  }
  const preview = async () => {
    try {
      show(await read('plan.blocks.preview', SYNC_INPUT))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
  }
  const apply = async () => {
    const x = await s.runInWindow('plan.blocks.apply', { ...SYNC_INPUT }, 'Open the Touch ID window to write the planned blocks to your calendar.')
    if (!x) return
    show(x)
    if (x.ok) s.reload()
  }
  const groups = sync ? byEnvironment(sync.ops) : []
  const pending = sync ? !sync.written && sync.ops.length > 0 : false
  return (
    <div className="space-y-2">
      <div className="flex items-center gap-2">
        <Button size="sm" disabled={!previewReal} title={previewReal ? undefined : 'This server cannot write planned blocks to a calendar yet.'} onClick={() => void preview()}><Icon className="size-3.5" aria-hidden />Sync to calendar</Button>
        {sync && <Button size="sm" v="ghost" onClick={() => setSync(null)}>Close</Button>}
        <span className="text-xs text-zinc-600">Shows a preview first; a task needs a project to reach the calendar.</span>
      </div>
      {sync && (
        <div role="region" aria-label="Calendar changes" className="space-y-2 rounded-md border border-zinc-200 p-3 text-[13px]">
          <p role="status">{countsLine(sync)}</p>
          {groups.map((g) => (
            <div key={g.environment}>
              <h3 className="text-xs font-semibold text-zinc-700 capitalize">{g.environment || 'No environment'}</h3>
              <ul className="space-y-1">
                {g.ops.map((o) => (
                  <li key={`${o.op}-${o.key}`} className={cx('rounded-md border px-2 py-1', KIND.block.tone)}>{opLine(o)}</li>
                ))}
              </ul>
            </div>
          ))}
          {sync.unresolved.length > 0 && (
            <ul aria-label="Blocks left alone" className="space-y-0.5 text-amber-900">
              {sync.unresolved.map((u) => <li key={u.key}>{unresolvedLine(u)}</li>)}
            </ul>
          )}
          {pending && (
            <Button v="primary" size="sm" disabled={!applyReal} title={applyReal ? undefined : 'This server cannot write planned blocks to a calendar yet.'} onClick={() => void apply()}>Apply</Button>
          )}
        </div>
      )}
    </div>
  )
}
