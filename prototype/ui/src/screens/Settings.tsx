import { Bell, Bot, FileText, Layers, Minus, Plus, Shield, Sparkles, X } from 'lucide-react'
import { useState, type ReactNode } from 'react'
import { ZONE_LABEL, FILES, NOTIF_KINDS, PHASES, ZONES, type Zone } from '../data'
import { useStore } from '../store'
import { Button, Card, cx } from '../ui'

const SECTIONS = [['agents', 'Agents', Bot], ['cycle', 'Steps by kind of code', Layers], ['safety', 'Safety', Shield], ['notifs', 'Notifications', Bell], ['files', 'Instructions and skills', FileText]] as const
type Sec = (typeof SECTIONS)[number][0]

const Field = ({ label, effect, children }: { label: string; effect: string; children: ReactNode }) => (
  <div className="flex items-center justify-between gap-8 border-t border-zinc-100 px-5 py-4 first:border-t-0">
    <div><p className="font-medium">{label}</p><p className="text-xs text-zinc-500">{effect}</p></div>{children}
  </div>
)
function Segmented<T extends string>({ value, options, onChange }: { value: T; options: readonly T[]; onChange: (v: T) => void }) {
  return <div className="flex rounded-lg bg-zinc-100 p-0.5 text-xs">{options.map((o) => (
    <button key={o} onClick={() => onChange(o)} className={cx('rounded-md px-2.5 py-1 cursor-pointer', value === o ? 'bg-white font-medium text-zinc-900 shadow-xs' : 'text-zinc-500 hover:text-zinc-800')}>{o}</button>))}</div>
}
function Stepper({ value, set, unit, min, max, step = 1 }: { value: number; set: (n: number) => void; unit: string; min: number; max: number; step?: number }) {
  return <div className="flex items-center gap-1">
    <Button size="icon" v="outline" aria-label="Less" onClick={() => set(Math.max(min, value - step))}><Minus className="size-3.5" /></Button>
    <span className="w-20 text-center font-semibold tabular-nums">{value} <span className="font-normal text-zinc-500">{unit}</span></span>
    <Button size="icon" v="outline" aria-label="More" onClick={() => set(Math.min(max, value + step))}><Plus className="size-3.5" /></Button></div>
}

const MODELS = ['Opus', 'Sonnet', 'Haiku'] as const
const THINK = ['Off', 'Low', 'Medium', 'High'] as const
const ROLES = [['Planning and specs', 'Opus', 'High'], ['Writing code', 'Sonnet', 'Medium'], ['Reviewing', 'Opus', 'Medium'], ['Mechanical tasks', 'Haiku', 'Off'], ['My agent (big picture)', 'Opus', 'Low']] as const

export function Settings() {
  const s = useStore()
  const [sec, setSec] = useState<Sec>('agents')
  const [par, setPar] = useState(12)
  const [roles, setRoles] = useState<Record<string, [string, string]>>(Object.fromEntries(ROLES.map(([r, m, t]) => [r, [m, t]])))
  const targets = s.criticalTargets, setTargets = s.setCriticalTargets
  const [browser, setBrowser] = useState(true)
  const [newT, setNewT] = useState('')
  const [maxRun, setMaxRun] = useState(10)
  const [win, setWin] = useState(15)
  const [file, setFile] = useState('AGENTS.md')
  const [saved, setSaved] = useState<Record<string, string>>(Object.fromEntries(Object.entries(FILES).map(([k, v]) => [k, v.text])))
  const [draft, setDraft] = useState(saved)
  const dirty = draft[file] !== saved[file]

  return (
    <div className="space-y-5">
      <div><h1 className="text-2xl font-semibold tracking-tight">Settings</h1><p className="text-zinc-500">Apply to every project on this machine.</p></div>
      <div className="grid grid-cols-12 gap-6">
        <nav className="col-span-3 space-y-0.5 self-start">
          {SECTIONS.map(([id, label, I]) => (
            <button key={id} onClick={() => setSec(id)} className={cx('flex h-9 w-full items-center gap-2.5 rounded-md px-3 text-left cursor-pointer', sec === id ? 'bg-white font-medium shadow-xs ring-1 ring-zinc-200' : 'text-zinc-600 hover:bg-zinc-100')}>
              <I className="size-4 text-zinc-500" />{label}</button>))}
        </nav>
        <div className="col-span-9 space-y-6">
          {sec === 'agents' && <>
            <Card><Field label="Sessions at the same time" effect="Above this, a new session waits for a free slot. Orchestrators (one per project) are not counted."><Stepper value={par} set={setPar} unit="max" min={1} max={20} /></Field></Card>
            <Card className="overflow-hidden">
              <div className="px-5 pt-4 pb-2"><p className="font-semibold">Model and thinking per role</p><p className="text-xs text-zinc-500">More thinking: better answers on hard tasks, slower and costlier.</p></div>
              {ROLES.map(([r]) => (
                <div key={r} className="flex items-center gap-4 border-t border-zinc-100 px-5 py-3">
                  <span className="flex-1 font-medium">{r}</span>
                  <Segmented value={roles[r][0] as (typeof MODELS)[number]} options={MODELS} onChange={(v) => setRoles({ ...roles, [r]: [v, roles[r][1]] })} />
                  <span className="text-xs text-zinc-500">thinking</span>
                  <Segmented value={roles[r][1] as (typeof THINK)[number]} options={THINK} onChange={(v) => setRoles({ ...roles, [r]: [roles[r][0], v] })} />
                </div>))}
            </Card>
          </>}
          {sec === 'cycle' && <Card className="overflow-hidden">
            <div className="px-5 pt-4 pb-3"><p className="font-semibold">Steps each kind of code goes through</p><p className="text-xs text-zinc-500">A story runs only the steps its kind of code requires; the others show as “not required”. Changing a profile applies to steps not started yet.</p></div>
            <table className="w-full text-left text-[13px]">
              <thead className="border-y border-zinc-100 bg-zinc-50/60 text-xs text-zinc-500"><tr><th className="py-2 pl-5 font-medium">Step</th>{(Object.keys(ZONES) as Zone[]).map((z) => <th key={z} className="px-3 font-medium" title={ZONES[z]}>{ZONE_LABEL[z]}<span className="block font-normal text-zinc-500">{z === 'Full' ? 'critical' : z === 'Std' ? 'normal' : 'generic, CRUD'}</span></th>)}</tr></thead>
              <tbody className="divide-y divide-zinc-100">{PHASES.map((ph, i) => (
                <tr key={ph}><td className="py-2.5 pl-5">{i + 1}. {ph}</td>
                  {(Object.keys(ZONES) as Zone[]).map((z) => <td key={z} className="px-3">{i === 4
                    ? <select value={s.profiles[z].da} onChange={(e) => s.setProfiles({ ...s.profiles, [z]: { ...s.profiles[z], da: e.target.value as 'always' } })} className="h-7 rounded-md border border-zinc-200 bg-white px-1.5 text-xs">
                        <option value="always">always</option><option value="optional">optional</option><option value="never">never</option></select>
                    : <input type="checkbox" aria-label={`${ph} in ${z}`} checked={s.profiles[z].phases[i]} onChange={(e) => s.setProfiles({ ...s.profiles, [z]: { ...s.profiles[z], phases: s.profiles[z].phases.map((v, j) => j === i ? e.target.checked : v) } })} className="size-4 accent-indigo-600" />}</td>)}
                </tr>))}</tbody>
            </table>
          </Card>}
          {sec === 'safety' && <Card>
            <div className="px-5 py-4">
              <p className="font-medium">Critical targets</p><p className="text-xs text-zinc-500">A request whose target, command or pull request mentions one of these asks Touch ID every time, even while the Touch ID window is open.</p>
              <div className="mt-3 flex flex-wrap items-center gap-2">
                {targets.map((t) => <span key={t} className="inline-flex items-center gap-1 rounded-md bg-rose-50 py-1 pr-1 pl-2.5 text-xs font-medium text-rose-800 ring-1 ring-rose-200">{t}<button aria-label={`Remove ${t}`} onClick={() => setTargets(targets.filter((x) => x !== t))} className="rounded p-0.5 hover:bg-rose-100 cursor-pointer"><X className="size-3" /></button></span>)}
                <input value={newT} onChange={(e) => setNewT(e.target.value)} onKeyDown={(e) => { if (e.key === 'Enter' && newT) { setTargets([...targets, newT]); setNewT('') } }} placeholder="Add a target, Enter" className="h-7 w-44 rounded-md border border-zinc-200 px-2 text-xs outline-none focus:border-indigo-400" />
              </div>
            </div>
            <Field label="Longest a run may take" effect="A run still going after this is stopped and reported as failed."><Stepper value={maxRun} set={setMaxRun} unit="min" min={1} max={120} /></Field>
            <Field label="Touch ID window" effect="After one Touch ID, merges and approvals need no touch for this long."><Stepper value={win} set={setWin} unit="min" min={5} max={60} step={5} /></Field>
          </Card>}
          {sec === 'notifs' && <Card>
            <Field label="Also as browser notifications" effect="While this page is open in a tab, even in the background. Push to a closed page is a later story."><Switch on={browser} set={() => setBrowser(!browser)} label="Browser notifications" /></Field>
            {NOTIF_KINDS.map(([k, what]) => { const on = !s.mutedKinds.includes(k); return (
              <Field key={k} label={k} effect={what}><Switch on={on} label={k} set={() => s.setMuted(on ? [...s.mutedKinds, k] : s.mutedKinds.filter((x) => x !== k))} /></Field>) })}
          </Card>}
          {sec === 'files' && <Card className="grid grid-cols-[220px_1fr] overflow-hidden">
            <div className="border-r border-zinc-100 bg-zinc-50/60 py-2">
              <p className="px-4 pt-1 pb-1 text-[11px] font-medium uppercase tracking-wider text-zinc-500">Instructions</p>
              {['CLAUDE.md', 'AGENTS.md'].map((f) => <FileBtn key={f} f={f} cur={file} set={setFile} dirty={draft[f] !== saved[f]} />)}
              <p className="px-4 pt-3 pb-1 text-[11px] font-medium uppercase tracking-wider text-zinc-500">Skills</p>
              {Object.keys(FILES).filter((f) => !f.endsWith('.md')).map((f) => <FileBtn key={f} f={f} cur={file} set={setFile} dirty={draft[f] !== saved[f]} />)}
              <button onClick={() => s.say('New skill: to come')} className="mx-2 mt-1 flex w-[calc(100%-1rem)] items-center gap-2 rounded-md px-2 py-1.5 text-xs text-zinc-500 hover:bg-zinc-100 cursor-pointer"><Plus className="size-3.5" />New skill</button>
            </div>
            <div className="flex flex-col">
              <div className="flex items-center justify-between border-b border-zinc-100 px-4 py-2.5">
                <div><p className="font-mono text-[13px] font-medium">{file}</p><p className="text-xs text-zinc-500">{FILES[file].what} Affects: {FILES[file].affects}.</p></div>
                <div className="flex gap-2"><Button size="sm" v="ghost" disabled={!dirty} onClick={() => setDraft({ ...draft, [file]: saved[file] })}>Discard</Button>
                  <Button size="sm" v="primary" disabled={!dirty} onClick={() => { setSaved({ ...saved, [file]: draft[file] }); s.say(`${file} saved. Sessions read it at their next start.`, 'ok') }}>Save</Button></div>
              </div>
              <textarea spellCheck={false} value={draft[file]} onChange={(e) => setDraft({ ...draft, [file]: e.target.value })} className="min-h-[420px] flex-1 resize-none bg-white p-4 font-mono text-[12.5px] leading-relaxed outline-none" />
            </div>
          </Card>}
        </div>
      </div>
    </div>
  )
}

const FileBtn = ({ f, cur, set, dirty }: { f: string; cur: string; set: (f: string) => void; dirty: boolean }) => (
  <button onClick={() => set(f)} className={cx('mx-2 flex w-[calc(100%-1rem)] items-center gap-2 rounded-md px-2 py-1.5 text-left font-mono text-xs cursor-pointer', cur === f ? 'bg-white shadow-xs ring-1 ring-zinc-200' : 'text-zinc-600 hover:bg-zinc-100')}>
    {f.endsWith('.md') ? <FileText className="size-3.5 text-zinc-500" /> : <Sparkles className="size-3.5 text-zinc-500" />}<span className="flex-1">{f}</span>{dirty && <span className="size-1.5 rounded-full bg-amber-500" title="Not saved" />}
  </button>
)

const Switch = ({ on, set, label }: { on: boolean; set: () => void; label: string }) => (
  <button role="switch" aria-checked={on} aria-label={label} onClick={set} className={cx('relative h-5 w-9 shrink-0 rounded-full transition-colors cursor-pointer', on ? 'bg-indigo-600' : 'bg-zinc-300')}>
    <span className={cx('absolute top-0.5 size-4 rounded-full bg-white shadow transition-all', on ? 'left-[18px]' : 'left-0.5')} /></button>
)
