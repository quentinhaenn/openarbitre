// Settings (frame set, Safety first): real where a pilot setting action exists; the rest greyed.
import { Bell, Bot, FileText, Fingerprint, Layers, Shield } from 'lucide-react'
import { useEffect, useState, type ReactNode } from 'react'
import { useStore } from '../store.tsx'
import { Button, Card, cx, NotYet } from '../ui.tsx'
import type { GreyedId } from '../greyed.ts'
import { pilot } from '../api.ts'
import { canSave, readTargets, toList, type TargetsRead } from '../settings.ts'

const SECTIONS = [
  ['safety', 'Safety', Shield],
  ['agents', 'Agents', Bot],
  ['cycle', 'Steps by kind of code', Layers],
  ['notifs', 'Notifications', Bell],
  ['files', 'Instructions and skills', FileText],
] as const
type Sec = (typeof SECTIONS)[number][0]
const GREY: Record<Exclude<Sec, 'safety'>, GreyedId> = { agents: 'agentSettings', cycle: 'cycle', notifs: 'notifications', files: 'files' }

const Field = ({ label, effect, children }: { label: string; effect: string; children: ReactNode }) => (
  <div className="flex items-center justify-between gap-8 border-t border-zinc-100 px-5 py-4 first:border-t-0">
    <div>
      <p className="font-medium">{label}</p>
      <p className="text-xs text-zinc-600">{effect}</p>
    </div>
    {children}
  </div>
)

function Number1({ label, unit, min, max, current, onSave }: { label: string; unit: string; min: number; max: number; current?: number; onSave: (n: number) => void }) {
  const [v, setV] = useState('')
  const n = Number(v)
  return (
    <div className="flex items-center gap-2">
      <input aria-label={label} type="number" min={min} max={max} placeholder={current === undefined ? 'unchanged' : String(current)} value={v} onChange={(e) => setV(e.target.value)} className="h-8 w-24 rounded-md border border-zinc-300 px-2 text-right tabular-nums" />
      <span className="text-xs text-zinc-600">{unit}</span>
      <Button size="sm" disabled={!Number.isInteger(n) || n < min || n > max} onClick={() => onSave(n)}>Save</Button>
    </div>
  )
}

function Safety() {
  const s = useStore()
  const [targets, setTargets] = useState('')
  const [read, setRead] = useState<TargetsRead>(null)
  const open = s.presence?.open
  const load = (r: Awaited<ReturnType<typeof s.readSetting>>) => {
    const t = readTargets(r)
    setRead(t)
    if (t) setTargets(t.text)
    else if (r) s.setSay({ ok: false, text: 'The critical targets could not be read, so Save stays off.' })
  }
  // The window is open: read the stored list without a new Touch ID.
  useEffect(() => {
    if (open && !read) void pilot('agents.settings.get', { input: {} }).then(load)
  }, [open])
  const auths = s.presence?.authenticators ?? []
  return (
    <>
      <Card>
        <Field label="Touch ID" effect="This device proves it is you with a platform authenticator. Opening a Touch ID window always asks it.">
          <Button size="sm" onClick={() => void s.enrolHere()}><Fingerprint className="size-3.5" aria-hidden />Enrol this device</Button>
        </Field>
        {auths.map((a) => (
          <Field key={a.id} label={a.label || 'Authenticator'} effect="Enrolled on this machine.">
            <Button size="sm" v="danger" onClick={() => void s.removeKey(a.id)}>Remove</Button>
          </Field>
        ))}
        {auths.length === 0 && <p className="border-t border-zinc-100 px-5 py-3 text-[13px] text-zinc-600">No authenticator enrolled yet.</p>}
      </Card>
      <Card>
        <Field label="Touch ID window" effect="After one Touch ID, merges and approvals need no touch for this long (1 to 480 minutes).">
          <Number1 label="Touch ID window minutes" unit="min" min={1} max={480} current={s.presence?.minutes} onSave={(n) => void s.setting('arbitre.settings.set', { key: 'arbitre.presence_minutes', value: String(n) })} />
        </Field>
        <Field label="Longest a run may take" effect="A run still going after this is stopped (1 to 86400 seconds). The current value cannot be read yet.">
          <Number1 label="Longest a run may take in seconds" unit="s" min={1} max={86400} onSave={(n) => void s.setting('agents.settings.exec-limit', { d_exec_secs: n })} />
        </Field>
        <div className="border-t border-zinc-100 px-5 py-4">
          <p className="font-medium">Critical targets</p>
          <p className="text-xs text-zinc-600">One per line. A request whose target or command mentions one asks Touch ID every time, even while the window is open. Saving replaces the whole list. Save is off until the current list has been read.</p>
          <textarea aria-label="Critical targets" rows={4} value={targets} disabled={!read} onChange={(e) => setTargets(e.target.value)} className="mt-3 w-full rounded-md border border-zinc-300 px-2.5 py-2 text-[13px]" />
          <div className="mt-2 flex gap-2">
            {!read && <Button size="sm" onClick={() => void s.readSetting('agents.settings.get').then(load)}>Read the current list</Button>}
            <Button size="sm" disabled={!canSave(read)} onClick={() => void s.setting('agents.settings.set', { critical_targets: toList(targets) })}>Save</Button>
          </div>
        </div>
      </Card>
    </>
  )
}

export function Settings() {
  const [sec, setSec] = useState<Sec>('safety')
  return (
    <div className="space-y-5">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Settings</h1>
        <p className="text-zinc-600">Apply to every project on this machine.</p>
      </div>
      <div className="grid grid-cols-12 gap-6">
        <nav aria-label="Settings sections" className="col-span-3 space-y-0.5 self-start">
          {SECTIONS.map(([id, label, I]) => (
            <button key={id} aria-current={sec === id ? 'true' : undefined} onClick={() => setSec(id)} className={cx('flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-md px-3 text-left', sec === id ? 'bg-white font-medium ring-1 ring-zinc-200' : 'text-zinc-700 hover:bg-zinc-100')}>
              <I className="size-4" aria-hidden />
              {label}
            </button>
          ))}
        </nav>
        <div className="col-span-9 space-y-6">{sec === 'safety' ? <Safety /> : <NotYet part={GREY[sec]} />}</div>
      </div>
    </div>
  )
}
