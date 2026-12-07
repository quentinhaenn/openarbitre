// Settings (frame set, Safety first): real where a pilot setting action exists; the rest greyed.
import { Bell, Boxes, Bot, FileText, Fingerprint, GitPullRequest, Layers, Palette, Shield } from 'lucide-react'
import { useEffect, useState, type ReactNode } from 'react'
import { useRead, useStore } from '../store.tsx'
import { useRoute } from '../route.ts'
import { describe, label, note } from '../modules.ts'
import { Button, Card, cx, NotYet } from '../ui.tsx'
import type { GreyedId } from '../greyed.ts'
import { pilot, read } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { ENVIRONMENTS, toAccounts, toConnect, type Connect } from '../prs.ts'
import { canSave, readTargets, toList, type TargetsRead } from '../settings.ts'
import { canDeclare, declareInput, EFFORTS, MODELS, rolesOf, type RoleRow } from '../agentSettings.ts'
import { FONTS, pref, setPref, THEMES } from '../theme.ts'

const SECTIONS = [
  ['modules', 'Modules', Boxes],
  ['safety', 'Safety', Shield],
  ['appearance', 'Appearance', Palette],
  ['github', 'GitHub', GitPullRequest],
  ['agents', 'Agents', Bot],
  ['cycle', 'Steps by kind of code', Layers],
  ['notifs', 'Notifications', Bell],
  ['files', 'Instructions and skills', FileText],
] as const
type Sec = (typeof SECTIONS)[number][0]
const GREY: Record<Exclude<Sec, 'safety' | 'modules' | 'appearance' | 'github' | 'agents'>, GreyedId> = { cycle: 'cycle', notifs: 'notifications', files: 'files' }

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

function Agents() {
  const s = useStore()
  const [rows, setRows] = useState<RoleRow[] | null>(null)
  const can = s.catalogue?.has('agents.role.set') === true
  const load = () => void read('agents.role.list').then((r) => setRows(rolesOf(r)))
  useEffect(load, [])
  const edit = (role: string, patch: Partial<RoleRow>) => setRows((rs) => rs && rs.map((r) => (r.role === role ? { ...r, ...patch } : r)))
  const sel = 'h-8 rounded-md border border-zinc-300 bg-transparent px-2 text-[13px]'
  return (
    <>
      <Card>
        <Field label="Sessions at the same time" effect="Above this, a new session in a chantier waits for a free slot (1 to 100). The current value cannot be read yet.">
          <Number1 label="Sessions at the same time" unit="max" min={1} max={100} onSave={(n) => void s.setting('agents.settings.session-limit', { n_sessions: n })} />
        </Field>
      </Card>
      <Card className="overflow-hidden">
        <div className="px-5 pt-4 pb-2">
          <p className="font-semibold">Model and thinking per role</p>
          <p className="text-xs text-zinc-600">Read at each launch. A role without a model runs on the tool&apos;s default; a saved model cannot be cleared here. More thinking: better answers on hard tasks, slower and costlier.</p>
        </div>
        {!can && <p className="px-5 py-3 text-[13px] text-zinc-600">This server cannot set roles: it lacks agents.role.set.</p>}
        {rows === null && <p className="border-t border-zinc-100 px-5 py-3 text-[13px] text-zinc-600">Reading the roles…</p>}
        {rows?.map((r) => (
          <div key={r.role} className="flex items-center gap-3 border-t border-zinc-100 px-5 py-3">
            <span className="flex-1 font-medium">{r.role}</span>
            <select aria-label={`${r.role} model`} className={sel} value={r.model} onChange={(e) => edit(r.role, { model: e.target.value })}>
              <option value="">tool default</option>
              {r.model && !(MODELS as readonly string[]).includes(r.model) && <option value={r.model}>{r.model}</option>}
              {MODELS.map((m) => <option key={m} value={m}>{m}</option>)}
            </select>
            <span className="text-xs text-zinc-600">thinking</span>
            <select aria-label={`${r.role} thinking`} className={sel} value={r.effort} onChange={(e) => edit(r.role, { effort: e.target.value })}>
              <option value="">tool default</option>
              {EFFORTS.map((m) => <option key={m} value={m}>{m}</option>)}
            </select>
            <Button size="sm" disabled={!can || !canDeclare(r)} onClick={() => void s.setting('agents.role.set', declareInput(r)).then(load)}>Save</Button>
          </div>
        ))}
      </Card>
    </>
  )
}

function Appearance() {
  const [theme, setTheme] = useState(() => pref(localStorage, 'theme'))
  const [font, setFont] = useState(() => pref(localStorage, 'font'))
  return (
    <Card>
      <Field label="Theme" effect="Kept on this browser.">
        <div role="group" aria-label="Theme" className="flex gap-2">
          {THEMES.map((t) => (
            <button key={t.id} aria-pressed={theme === t.id} onClick={() => (setPref('theme', t.id), setTheme(t.id))} className={cx('flex cursor-pointer flex-col items-center gap-1 rounded-md p-1 text-xs', theme === t.id ? 'ring-2 ring-indigo-600' : 'hover:bg-zinc-100')}>
              <span className="flex h-7 w-16 items-end gap-0.5 rounded border border-zinc-300 p-1" style={{ background: t.bg }}>
                <span className="h-2 w-2 rounded-sm" style={{ background: t.accent }} />
                <span className="h-1 flex-1 rounded-sm opacity-40" style={{ background: t.accent }} />
              </span>
              {t.label}
            </button>
          ))}
        </div>
      </Field>
      <Field label="Font" effect="Inter, JetBrains Mono and IBM Plex are used when installed on this machine, else the system font.">
        <div role="group" aria-label="Font" className="flex gap-1">
          {FONTS.map((f) => (
            <button key={f.id} aria-pressed={font === f.id} onClick={() => (setPref('font', f.id), setFont(f.id))} className={cx('cursor-pointer rounded-md px-2.5 py-1 text-[13px]', font === f.id ? 'bg-zinc-900 text-white' : 'text-zinc-700 hover:bg-zinc-100')}>{f.label}</button>
          ))}
        </div>
      </Field>
    </Card>
  )
}

/** One row per environment: the bound login, and gh's web login that finds it (ST-79). Binding is `prs.account.set`. */
function GitHub() {
  const s = useStore()
  const accounts = useRead('prs.account.list')
  const logins = accounts?.ok ? toAccounts(accounts.data) : {}
  const [env, setEnv] = useState<string | null>(null)
  const [c, setC] = useState<Connect | null>(null)
  const can = s.can(['prs.account.connect', 'prs.account.connection', 'prs.account.set']).real
  useEffect(() => {
    if (!env) return
    let alive = true
    const tick = async () => {
      const r = await read('prs.account.connection').catch(() => null)
      const x = r?.ok ? toConnect(r.data) : null
      if (!alive || !x) return
      setC(x)
      if (x.state === 'running') return
      setEnv(null)
      if (x.state === 'failed') return s.setSay({ ok: false, text: x.reason ?? 'The GitHub login failed.' })
      if (x.state !== 'done' || !x.login) return
      const b = await s.runInWindow('prs.account.set', { environment: x.environment, login: x.login }, `Open the Touch ID window to set the ${x.environment} GitHub account.`)
      if (!b) return s.setSay({ ok: false, text: `Signed in as ${x.login}, but not set for ${x.environment}: connect again.` })
      s.setSay(b.ok ? { ok: true, text: `${x.environment} is ${x.login}.` } : outcomeLine(b))
      if (b.ok) s.reload()
    }
    const t = setInterval(() => void tick(), 1000)
    return () => {
      alive = false
      clearInterval(t)
    }
  }, [env])
  const connect = async (e: string) => {
    const r = await s.runInWindow('prs.account.connect', { environment: e }, `Open the Touch ID window to connect GitHub for ${e}.`)
    if (!r) return
    if (r.ok) {
      setC(null)
      setEnv(e)
    } else s.setSay(outcomeLine(r))
  }
  return (
    <Card>
      {!can && <p className="px-5 py-3 text-[13px] text-zinc-600">This server cannot connect GitHub from here: enable the prs module.</p>}
      {ENVIRONMENTS.map((e) => (
        <Field key={e} label={e[0].toUpperCase() + e.slice(1)} effect={logins[e] ? `Signed in as ${logins[e]}.` : 'Not connected.'}>
          <div className="text-right">
            <Button size="sm" disabled={!can || env !== null} onClick={() => void connect(e)}>Connect GitHub</Button>
            {env === e && c?.state === 'running' && (
              <p role="status" className="mt-2 text-[13px]">
                {c.code ? <>Type <code className="font-mono text-base font-semibold">{c.code}</code> at {c.url ? <a className="text-indigo-800 underline" href={c.url} target="_blank" rel="noreferrer">{c.url}</a> : 'GitHub'}.</> : 'Waiting for the code from gh…'}
              </p>
            )}
          </div>
        </Field>
      ))}
    </Card>
  )
}

function Modules({ focus }: { focus?: string }) {
  const s = useStore()
  const [pending, setPending] = useState<string | null>(null)
  const [notes, setNotes] = useState<Record<string, string[]>>({})
  const can = s.catalogue?.has('arbitre.module.switch') === true
  useEffect(() => {
    if (focus && s.modules) document.getElementById(`module-${focus}`)?.focus()
  }, [focus, s.modules === null])
  if (!s.modules) return <p className="text-zinc-600">Reading the modules…</p>
  const flip = async (id: string, on: boolean) => {
    setPending(id)
    const r = await s.switchModule(id, on)
    setNotes((n) => ({ ...n, [id]: note(r) }))
    setPending(null)
  }
  return (
    <Card>
      {!can && <p className="px-5 py-3 text-[13px] text-zinc-600">This server cannot turn modules on or off from here: it lacks arbitre.module.switch.</p>}
      {s.modules.map((m) => (
        <Field key={m.id} label={label(m.id)} effect={describe(m.id)}>
          <div className="text-right">
            <label className="flex items-center gap-2 text-[13px]">
              {m.enabled ? 'On' : 'Off'}
              <button id={`module-${m.id}`} role="switch" aria-checked={m.enabled} aria-label={`${label(m.id)} module`} disabled={!can || pending !== null} onClick={() => void flip(m.id, !m.enabled)} className={cx('h-6 w-11 cursor-pointer rounded-full p-0.5 transition-colors disabled:cursor-not-allowed disabled:opacity-50', m.enabled ? 'bg-zinc-900' : 'bg-zinc-300')}>
                <span className={cx('block size-5 rounded-full bg-white transition-transform', m.enabled && 'translate-x-5')} />
              </button>
            </label>
            {(notes[m.id] ?? []).map((t) => <p key={t} className="mt-1 text-xs text-zinc-600">{t}</p>)}
          </div>
        </Field>
      ))}
    </Card>
  )
}

export function Settings() {
  const route = useRoute()
  const [sec, setSec] = useState<Sec>(route.m ? 'modules' : 'safety')
  useEffect(() => {
    if (route.m) setSec('modules')
  }, [route.m])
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
        <div className="col-span-9 space-y-6">{sec === 'safety' ? <Safety /> : sec === 'appearance' ? <Appearance /> : sec === 'github' ? <GitHub /> : sec === 'modules' ? <Modules focus={route.m} /> : sec === 'agents' ? <Agents /> : <NotYet part={GREY[sec]} />}</div>
      </div>
    </div>
  )
}
