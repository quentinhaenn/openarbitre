// Settings (frame set, Safety first): real where a pilot setting action exists; the rest greyed.
import { Bell, Boxes, Bot, FileText, Fingerprint, Globe, Layers, Palette, Shield, Info } from 'lucide-react'
import { useEffect, useState } from 'react'
import { useProjects, useStore } from '../store.tsx'
import { useRoute } from '../route.ts'
import { describe, label, note, offSentence } from '../modules.ts'
import { acceptInput, acceptTargets, allAccepted, cardless, cardsOf, CEILING, type CardRow } from '../cards.ts'
import { Button, Card, ChipInput, ConfirmButton, cx, Field, NotYet, PageHead, Unoffered } from '../ui.tsx'
import { Environments } from './Environments.tsx'
import { availability, type GreyedId } from '../greyed.ts'
import { hasSecret, pilot, read, type Result } from '../api.ts'
import { canSave, presenceMinutesInput, readTargets, toneOf, type TargetsRead } from '../settings.ts'
import { canDeclare, declareInput, EFFORTS, limitsInput, limitsOf, MODELS, pinsOf, PRESSURES, rolesOf, runLimitsInput, tierInput, tiersOf, unsetInput, type Limits, type Pin, type RoleRow, type TierRow } from '../agentSettings.ts'
import { pref, setPref, THEMES } from '../theme.ts'

const SECTIONS = [
  ['modules', 'Modules', Boxes],
  ['safety', 'Safety', Shield],
  ['appearance', 'Appearance', Palette],
  ['about', 'About', Info],
  ['environments', 'Environments', Globe],
  ['agents', 'Agents', Bot],
  ['cycle', 'Steps by kind of code', Layers],
  ['notifs', 'Notifications', Bell],
  ['files', 'Instructions and skills', FileText],
] as const
type Sec = (typeof SECTIONS)[number][0]
const GREY: Record<Exclude<Sec, 'safety' | 'modules' | 'appearance' | 'about' | 'environments' | 'agents'>, GreyedId> = { cycle: 'cycle', notifs: 'notifications', files: 'files' }

function Number1({ label, unit, min, max, current, onSave }: { label: string; unit: string; min: number; max: number; current?: number; onSave: (n: number) => void }) {
  const [v, setV] = useState('')
  const n = Number(v)
  return (
    <div className="flex items-center gap-2 whitespace-nowrap">
      <input aria-label={label} type="number" min={min} max={max} placeholder={current === undefined ? 'unchanged' : String(current)} value={v} onChange={(e) => setV(e.target.value)} className="h-8 w-32 rounded-md border border-line-strong px-2 text-right tabular-nums" />
      <span className="shrink-0 text-xs whitespace-nowrap text-soft">{unit}</span>
      <Button size="sm" disabled={!Number.isInteger(n) || n < min || n > max} onClick={() => onSave(n)}>Save</Button>
    </div>
  )
}

function Safety() {
  const s = useStore()
  const [targets, setTargets] = useState<string[]>([])
  const [read, setRead] = useState<TargetsRead>(null)
  const open = s.presence?.open
  const load = (r: Awaited<ReturnType<typeof s.readSetting>>) => {
    const t = readTargets(r)
    setRead(t)
    if (t) setTargets(t.targets)
    else if (r) s.setSay({ ok: false, text: 'The critical targets could not be read, so Save stays off.' })
  }
  // The window is open: read the stored list without a new Touch ID.
  useEffect(() => {
    if (open && hasSecret() && !read) void pilot('agents.settings.get', { input: {} }).then(load)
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
            <ConfirmButton label="Remove" question={`Really remove ${a.label || 'this authenticator'}?`} onConfirm={() => void s.removeKey(a.id)} />
          </Field>
        ))}
        {auths.length === 0 && <p className="border-t border-line px-5 py-3 text-sm text-soft">No authenticator enrolled yet.</p>}
      </Card>
      <Card>
        <Field label="Touch ID window" effect="After one Touch ID, merges and approvals need no touch for this long (1 to 480 minutes).">
          <Number1 label="Touch ID window minutes" unit="min" min={1} max={480} current={s.presence?.minutes} onSave={(n) => void s.setting('anvil.settings.set', presenceMinutesInput(n))} />
        </Field>
        <Field label="Longest a run may take" effect="A run still going after this is stopped (1 to 86400 seconds). The current value cannot be read yet.">
          <Number1 label="Longest a run may take in seconds" unit="s" min={1} max={86400} onSave={(n) => void s.setting('agents.settings.exec-limit', { d_exec_secs: n })} />
        </Field>
        <div className="border-t border-line px-5 py-4">
          <p className="font-medium">Critical targets</p>
          <p className="text-xs text-soft">Press Enter to add one, × to remove. A request whose target or command mentions one asks Touch ID every time, even while the window is open. Saving replaces the whole list. Save is off until the current list has been read.</p>
          <ChipInput label="Critical targets" values={targets} onChange={setTargets} tone={toneOf} disabled={!read} placeholder="Add a target" />
          <div className="mt-2 flex gap-2">
            {!read && <Button size="sm" onClick={() => void s.readSetting('agents.settings.get').then(load)}>Read the current list</Button>}
            <Button size="sm" disabled={!canSave(read)} onClick={() => void s.setting('agents.settings.set', { critical_targets: targets })}>Save</Button>
          </div>
        </div>
      </Card>
    </>
  )
}

const SEL = 'h-8 rounded-md border border-line-strong bg-transparent px-2 text-sm'

/** Model and thinking of each difficulty tier (`agents.settings.get` is pilot-only: read with the window open). */
function Tiers() {
  const s = useStore()
  const [tiers, setTiers] = useState<TierRow[] | null>(null)
  const open = s.presence?.open
  const can = s.catalogue?.has('agents.settings.tier') === true
  const load = (r: Result | null) => {
    const t = tiersOf(r)
    setTiers(t)
    if (!t && r) s.setSay({ ok: false, text: 'The difficulty tiers could not be read.' })
  }
  useEffect(() => {
    if (open && hasSecret() && !tiers) void pilot('agents.settings.get', { input: {} }).then(load)
  }, [open])
  const edit = (tier: number, patch: Partial<TierRow>) => setTiers((ts) => ts && ts.map((t) => (t.tier === tier ? { ...t, ...patch } : t)))
  return (
    <Card className="overflow-hidden">
      <div className="px-5 pt-4 pb-2">
        <p className="font-medium">Difficulty tiers</p>
        <p className="text-xs text-soft">A task's tier (1 easiest to 3 hardest) picks the model and thinking of its session when no role is pinned. Reading and saving need the Touch ID window.</p>
      </div>
      {!can && <Unoffered what="Tiers cannot be set here" action="agents.settings.tier" className="px-5 py-3 text-sm text-soft" />}
      {!tiers && <div className="border-t border-line px-5 py-3"><Button size="sm" onClick={() => void s.readSetting('agents.settings.get').then(load)}>Read the tiers</Button></div>}
      {tiers?.length === 0 && <p className="border-t border-line px-5 py-3 text-sm text-soft">The server reports no tier.</p>}
      {tiers?.map((t) => {
        const input = tierInput(t)
        return (
          <div key={t.tier} className="flex items-center gap-3 border-t border-line px-5 py-3">
            <span className="flex-1 font-medium">Tier {t.tier}</span>
            <input aria-label={`Tier ${t.tier} model`} list="tier-models" value={t.model} onChange={(e) => edit(t.tier, { model: e.target.value })} className={`${SEL} w-44`} />
            <span className="text-xs text-soft">thinking</span>
            <select aria-label={`Tier ${t.tier} thinking`} className={SEL} value={t.effort} onChange={(e) => edit(t.tier, { effort: e.target.value })}>
              {t.effort && !(EFFORTS as readonly string[]).includes(t.effort) && <option value={t.effort}>{t.effort}</option>}
              {EFFORTS.map((m) => <option key={m} value={m}>{m}</option>)}
            </select>
            <Button size="sm" disabled={!can || !input} onClick={() => input && void s.setting('agents.settings.tier', input)}>Save</Button>
          </div>
        )
      })}
      <datalist id="tier-models">{MODELS.map((m) => <option key={m} value={m} />)}</datalist>
    </Card>
  )
}

function RunLimits() {
  const s = useStore()
  const [tokens, setTokens] = useState('')
  const [minutes, setMinutes] = useState('')
  const input = runLimitsInput(tokens, minutes)
  const box = 'h-8 w-32 rounded-md border border-line-strong px-2 text-right tabular-nums'
  return (
    <div className="flex items-center gap-2 whitespace-nowrap">
      <input aria-label="Longest run of an agent in tokens" type="number" min={1} placeholder="unchanged" value={tokens} onChange={(e) => setTokens(e.target.value)} className={box} />
      <span className="shrink-0 text-xs text-soft">tokens</span>
      <input aria-label="Longest run of an agent in minutes" type="number" min={1} placeholder="unchanged" value={minutes} onChange={(e) => setMinutes(e.target.value)} className={box} />
      <span className="shrink-0 text-xs text-soft">min</span>
      <Button size="sm" disabled={!input} onClick={() => input && void s.setting('agents.settings.run-limits', input)}>Save</Button>
    </div>
  )
}

const ROOM_FIELDS = [
  ['memoryShare', 'Memory the sessions may take together', '%'],
  ['sessionGb', 'Memory counted for one session', 'GB'],
  ['diskGb', 'Free disk to keep', 'GB'],
  ['load', 'Processor load per core', 'max'],
] as const

/** The limits of the machine (`agents.machine.show`, a plain read). */
function Room() {
  const s = useStore()
  const [limits, setLimits] = useState<Limits | null | undefined>()
  const can = s.catalogue?.has('agents.settings.machine-limits') === true
  const load = () => void read('agents.machine.show').then((r) => setLimits(limitsOf(r)))
  useEffect(load, [])
  const edit = (patch: Partial<Limits>) => setLimits((l) => l && { ...l, ...patch })
  const input = limits ? limitsInput(limits) : null
  return (
    <Card className="overflow-hidden">
      <div className="px-5 pt-4 pb-2">
        <p className="font-medium">Room on the machine</p>
        <p className="text-xs text-soft">Anvil starts no session beyond these limits; a work item then waits and starts by itself once there is room.</p>
      </div>
      {!can && <Unoffered what="Limits cannot be set here" action="agents.settings.machine-limits" className="px-5 py-3 text-sm text-soft" />}
      {limits === undefined && <p className="border-t border-line px-5 py-3 text-sm text-soft">Reading the limits…</p>}
      {limits === null && <p className="border-t border-line px-5 py-3 text-sm text-soft">The limits could not be read.</p>}
      {limits && (
        <>
          {ROOM_FIELDS.map(([k, label, unit]) => (
            <label key={k} className="flex items-center gap-3 border-t border-line px-5 py-3">
              <span className="flex-1 font-medium">{label}</span>
              <input inputMode="decimal" value={limits[k]} onChange={(e) => edit({ [k]: e.target.value })} className={`${SEL} w-32 text-right tabular-nums`} />
              <span className="w-8 text-xs text-soft">{unit}</span>
            </label>
          ))}
          <label className="flex items-center gap-3 border-t border-line px-5 py-3">
            <span className="flex-1 font-medium">Worst memory pressure</span>
            <select className={SEL} value={limits.pressure} onChange={(e) => edit({ pressure: e.target.value })}>
              {PRESSURES.map((p) => <option key={p} value={p}>{p}</option>)}
            </select>
          </label>
          <div className="border-t border-line px-5 py-3">
            <Button size="sm" disabled={!can || !input} onClick={() => input && void s.setting('agents.settings.machine-limits', input).then((ok) => ok && load())}>Save</Button>
          </div>
        </>
      )}
    </Card>
  )
}

function Agents() {
  const s = useStore()
  const [rows, setRows] = useState<RoleRow[] | null>(null)
  const [pins, setPins] = useState<Pin[] | null>(null)
  const can = s.catalogue?.has('agents.role.set') === true
  const canUnset = s.catalogue?.has('agents.role.unset') === true
  const load = () => void read('agents.role.list').then((r) => (setRows(rolesOf(r)), setPins(pinsOf(r))))
  useEffect(load, [])
  const edit = (role: string, patch: Partial<RoleRow>) => setRows((rs) => rs && rs.map((r) => (r.role === role ? { ...r, ...patch } : r)))
  const sel = SEL
  const pinOf = (role: string) => pins?.find((p) => p.role === role)
  return (
    <>
      <Card>
        <Field label="Sessions at the same time" effect="Above this, a new session in a chantier waits for a free slot (1 to 100). The current value cannot be read yet.">
          <Number1 label="Sessions at the same time" unit="max" min={1} max={100} onSave={(n) => void s.setting('agents.settings.session-limit', { n_sessions: n })} />
        </Field>
        <Field label="Longest run of an agent" effect="A run is stopped at the first of the two and continued by Anvil at most twice on a delegated work item. Cached tokens count. The current values cannot be read yet.">
          <RunLimits />
        </Field>
      </Card>
      <Tiers />
      <Room />
      <Card className="overflow-hidden">
        <div className="px-5 pt-4 pb-2">
          <p className="font-medium">Pinned model and thinking per role</p>
          <p className="text-xs text-soft">A pin overrides the task's tier at each launch; Unset gives the role back to its tier. A role without a pin runs on its tier. More thinking: better answers on hard tasks, slower and costlier.</p>
        </div>
        {!can && <Unoffered what="Roles cannot be set here" action="agents.role.set" className="px-5 py-3 text-sm text-soft" />}
        {rows === null && <p className="border-t border-line px-5 py-3 text-sm text-soft">Reading the roles…</p>}
        {rows?.map((r) => (
          <div key={r.role} className="flex items-center gap-3 border-t border-line px-5 py-3">
            <span className="flex-1 font-medium">{r.role}{pinOf(r.role)?.unreadable && <span className="ml-2 text-sm font-normal text-error">pin unreadable: save a new one or unset it</span>}</span>
            <select aria-label={`${r.role} model`} className={sel} value={r.model} onChange={(e) => edit(r.role, { model: e.target.value })}>
              <option value="">tool default</option>
              {r.model && !(MODELS as readonly string[]).includes(r.model) && <option value={r.model}>{r.model}</option>}
              {MODELS.map((m) => <option key={m} value={m}>{m}</option>)}
            </select>
            <span className="text-xs text-soft">thinking</span>
            <select aria-label={`${r.role} thinking`} className={sel} value={r.effort} onChange={(e) => edit(r.role, { effort: e.target.value })}>
              <option value="">tool default</option>
              {EFFORTS.map((m) => <option key={m} value={m}>{m}</option>)}
            </select>
            <Button size="sm" disabled={!can || !canDeclare(r)} onClick={() => void s.setting('agents.role.set', declareInput(r)).then(load)}>Save</Button>
            <Button size="sm" v="danger" disabled={!canUnset || !pinOf(r.role)} title={pinOf(r.role) ? undefined : 'No pin on this role.'} onClick={() => void s.setting('agents.role.unset', unsetInput(r.role)).then(load)}>Unset</Button>
          </div>
        ))}
      </Card>
      <RoleCards declared={pins?.map((p) => p.role) ?? null} />
    </>
  )
}

/** Role cards per project (`agents.card.list`) with Accept (`agents.card.accept`); declared roles without a card are listed under each. */
function RoleCards({ declared }: { declared: string[] | null }) {
  const s = useStore()
  const { data: projects } = useProjects()
  const [byProject, setByProject] = useState<Record<string, CardRow[] | null>>({})
  const readable = availability(s.catalogue, ['agents.card.list'], s.modules).real
  const canAccept = availability(s.catalogue, ['agents.card.accept'], s.modules).real
  const targets = acceptTargets(projects?.projects.map((p) => p.name) ?? [])
  const key = targets.map((t) => t.project).join('\n')
  const load = (project: string) => void read('agents.card.list', { project }).then((r) => setByProject((m) => ({ ...m, [project]: cardsOf(r, s.modules) })))
  useEffect(() => {
    if (readable) targets.forEach((t) => load(t.project))
  }, [key, readable])
  const accept = (project: string) => {
    const input = acceptInput(project)
    if (input) void s.setting('agents.card.accept', input).then(() => load(project))
  }
  if (!readable) return <Card><Unoffered what="Role cards cannot be shown" action="agents.card.list" className="px-5 py-3 text-sm text-soft" /></Card>
  return (
    <>
      {targets.map((t) => {
        const rows = byProject[t.project]
        const missing = rows && declared ? cardless(declared, rows) : []
        return (
          <Card key={t.project} className="overflow-hidden">
            <div className="flex items-center gap-3 px-5 pt-4 pb-2">
              <p className="flex-1 font-medium">{t.label}</p>
              {rows && !allAccepted(rows) && <Button size="sm" disabled={!canAccept} onClick={() => accept(t.project)}>Accept</Button>}
            </div>
            <p className="px-5 pb-2 text-xs text-soft">{CEILING}</p>
            {rows === undefined && <p className="border-t border-line px-5 py-3 text-sm text-soft">Reading the cards…</p>}
            {rows === null && <p className="border-t border-line px-5 py-3 text-sm text-soft">The cards could not be read.</p>}
            {rows?.length === 0 && <p className="border-t border-line px-5 py-3 text-sm text-soft">No card for this project.</p>}
            {rows?.map((c) => (
              <div key={c.role} className="space-y-1 border-t border-line px-5 py-3 text-sm">
                <p className="font-medium">{c.role} <span className="text-xs font-normal text-soft">{c.mode}</span></p>
                <p className="text-xs text-soft">Tools: {c.tools || 'none'}</p>
                <ul className="space-y-0.5">
                  {c.actions.map((a) => (
                    <li key={a.name}>{a.name}{a.offModule && <span className="ml-2 text-sm text-error">{offSentence(a.offModule)}</span>}</li>
                  ))}
                </ul>
                <p className="text-xs text-soft">Output: {c.output}</p>
                <p className="text-xs text-soft">Question: {c.question}</p>
                <p className="text-xs text-soft">Digest {c.digest}</p>
              </div>
            ))}
            {missing.length > 0 && <p className="border-t border-line px-5 py-3 text-xs text-soft">Declared roles without a card: {missing.join(', ')}</p>}
          </Card>
        )
      })}
    </>
  )
}

function About() {
  return (
    <Card className="overflow-hidden">
      <div role="img" aria-label="Anvil: software arbitration and invariant engine" className="banner aspect-video w-full" />
    </Card>
  )
}

function Appearance() {
  const [theme, setTheme] = useState(() => pref(localStorage, 'theme'))
  return (
    <Card>
      <Field label="Theme" effect="Kept on this browser.">
        <div role="group" aria-label="Theme" className="flex flex-wrap gap-2">
          {THEMES.map((t) => (
            <button key={t.id} aria-pressed={theme === t.id} onClick={() => (setPref('theme', t.id), setTheme(t.id))} className={cx('flex cursor-pointer flex-col items-center gap-1 rounded-md p-1 text-xs', theme === t.id ? 'ring-2 ring-action' : 'hover:bg-hover')}>
              <span className="flex h-7 w-16 items-end gap-0.5 rounded border border-line-strong p-1" style={{ background: t.bg }}>
                <span className="h-2 w-2 rounded-sm" style={{ background: t.accent }} />
                <span className="h-1 flex-1 rounded-sm opacity-40" style={{ background: t.accent }} />
              </span>
              {t.label}
            </button>
          ))}
        </div>
      </Field>
    </Card>
  )
}

function Modules({ focus }: { focus?: string }) {
  const s = useStore()
  const [pending, setPending] = useState<string | null>(null)
  const [notes, setNotes] = useState<Record<string, string[]>>({})
  const can = s.catalogue?.has('anvil.module.switch') === true
  useEffect(() => {
    if (focus && s.modules) document.getElementById(`module-${focus}`)?.focus()
  }, [focus, s.modules === null])
  if (!s.modules) return <p className="text-soft">Reading the modules…</p>
  const flip = async (id: string, on: boolean) => {
    setPending(id)
    const r = await s.switchModule(id, on)
    setNotes((n) => ({ ...n, [id]: note(r) }))
    setPending(null)
  }
  return (
    <Card>
      {!can && <Unoffered what="Modules cannot be turned on or off here" action="anvil.module.switch" className="px-5 py-3 text-sm text-soft" />}
      {s.modules.map((m) => (
        <Field key={m.id} label={label(m.id)} effect={describe(m.id)}>
          <div className="text-right">
            <label className="flex items-center gap-2 text-sm">
              {m.enabled ? 'On' : 'Off'}
              <button id={`module-${m.id}`} role="switch" aria-checked={m.enabled} aria-label={`${label(m.id)} module`} disabled={!can || pending !== null} onClick={() => void flip(m.id, !m.enabled)} className={cx('h-6 w-11 cursor-pointer rounded-full p-0.5 transition-colors disabled:cursor-not-allowed disabled:opacity-50', m.enabled ? 'bg-action' : 'bg-line-strong')}>
                <span className={cx('block size-5 rounded-full bg-surface transition-transform', m.enabled && 'translate-x-5')} />
              </button>
            </label>
            {(notes[m.id] ?? []).map((t) => <p key={t} className="mt-1 text-xs text-soft">{t}</p>)}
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
      <PageHead title="Settings" sub="Apply to every project on this machine." />
      <div className="grid grid-cols-12 gap-6">
        <nav aria-label="Settings sections" className="col-span-3 space-y-0.5 self-start">
          {SECTIONS.filter(([id]) => !(id in GREY)).map(([id, label, I]) => (
            <button key={id} aria-current={sec === id ? 'true' : undefined} onClick={() => setSec(id)} className={cx('flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-md px-3 text-left', sec === id ? 'bg-surface font-medium ring-1 ring-line-strong' : 'text-soft hover:bg-hover')}>
              <I className="size-4" aria-hidden />
              {label}
            </button>
          ))}
        </nav>
        <div className="col-span-9 space-y-6">{sec === 'safety' ? <Safety /> : sec === 'appearance' ? <Appearance /> : sec === 'about' ? <About /> : sec === 'environments' ? <Environments /> : sec === 'modules' ? <Modules focus={route.m} /> : sec === 'agents' ? <Agents /> : <NotYet part={GREY[sec]} />}</div>
      </div>
    </div>
  )
}
