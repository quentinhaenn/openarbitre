import { Plus, Workflow, AlertCircle, ArrowUpRight, Ban, Check, Circle, GitMerge, GitPullRequest, Loader2, Minus } from 'lucide-react'
import { useState } from 'react'
import * as Popover from '@radix-ui/react-popover'
import * as Dialog from '@radix-ui/react-dialog'
import { ZONE_LABEL, PHASES, guessZone, required, storyState, ZONES, type Step, type Story, type TaskState, type Zone } from '../data'
import { useStore } from '../store'
import { Badge, Button, Card, CardHead, cx } from '../ui'

const STEP: Record<Step, { label: string; cls: string }> = {
  done: { label: 'done', cls: 'bg-emerald-500 text-white' },
  progress: { label: 'in progress', cls: 'bg-indigo-500 text-white ring-2 ring-indigo-200' },
  waiting: { label: 'waiting for you', cls: 'bg-amber-400 text-amber-950 ring-2 ring-amber-200' },
  todo: { label: 'not started', cls: 'bg-white ring-1 ring-inset ring-zinc-200' },
  skipped: { label: 'skipped', cls: 'bg-zinc-100 text-zinc-500' },
  notreq: { label: 'not required for this kind of code', cls: 'border border-dashed border-zinc-300 bg-transparent' },
}
export const STATE_LABEL = { waiting: ['Waiting for you', 'bg-amber-50 text-amber-800 ring-1 ring-amber-200'], progress: ['In progress', 'bg-indigo-50 text-indigo-700 ring-1 ring-indigo-200'], todo: ['Not started', 'bg-zinc-100 text-zinc-600'], done: ['Done', 'bg-emerald-50 text-emerald-700 ring-1 ring-emerald-200'] } as const
const BAR = { done: 'bg-emerald-500', waiting: 'bg-amber-400', progress: 'bg-indigo-500', todo: 'bg-zinc-200' } as const

function StepIcon({ s }: { s: Step }) {
  return s === 'done' ? <Check className="size-3" strokeWidth={3} /> : s === 'waiting' ? <span className="text-[10px] font-bold">!</span> : s === 'progress' ? <Loader2 className="size-3 animate-spin" /> : s === 'skipped' ? <Minus className="size-3" /> : null
}
export const Steps = ({ x, big }: { x: Story; big?: boolean }) => (
  <div className={cx('flex items-center', big ? 'gap-0' : 'gap-1')}>
    {x.steps.map((s, i) => big ? (
      <div key={i} className="flex flex-1 flex-col items-center gap-1.5">
        <div className="flex w-full items-center">
          <span className={cx('h-0.5 flex-1', i === 0 ? 'bg-transparent' : x.steps[i - 1] === 'done' || x.steps[i - 1] === 'skipped' ? 'bg-emerald-300' : 'bg-zinc-200')} />
          <span className={cx('grid size-6 place-items-center rounded-full', STEP[s].cls)}><StepIcon s={s} /></span>
          <span className={cx('h-0.5 flex-1', i === 7 ? 'bg-transparent' : s === 'done' || s === 'skipped' ? 'bg-emerald-300' : 'bg-zinc-200')} />
        </div>
        <span className={cx('text-[11px]', s === 'notreq' && 'line-through decoration-zinc-300', s === 'waiting' ? 'font-medium text-amber-800' : s === 'progress' ? 'font-medium text-indigo-700' : 'text-zinc-500')}>{PHASES[i]}</span>
      </div>
    ) : <span key={i} title={`${i + 1}. ${PHASES[i]}: ${STEP[s].label}`} className={cx('grid size-[18px] place-items-center rounded', STEP[s].cls)}><StepIcon s={s} /></span>)}
  </div>
)

export function ProgressBar({ project, onClick }: { project: string; onClick?: () => void }) {
  const list = useStore().storiesOf(project)
  const n = { done: 0, waiting: 0, progress: 0, todo: 0 }
  list.forEach((x) => n[storyState(x)]++)
  return (
    <button onClick={onClick} className="group block w-full text-left cursor-pointer" title="Open the progress">
      <div className="flex h-1.5 gap-px overflow-hidden rounded-full">
        {(['done', 'waiting', 'progress', 'todo'] as const).map((k) => n[k] > 0 && <span key={k} className={BAR[k]} style={{ flex: n[k] }} />)}
      </div>
      <p className="mt-1.5 text-xs text-zinc-500 group-hover:text-zinc-800">
        <b className="font-medium text-zinc-800">{n.done}/{list.length}</b> stories done{n.waiting > 0 && <> · <span className="text-amber-700">{n.waiting} wait for you</span></>}{n.progress > 0 && <> · {n.progress} running</>}
      </p>
    </button>
  )
}

export const TASK: Record<TaskState, [typeof Check, string, string]> = {
  done: [Check, 'text-emerald-600', 'Done'], progress: [Loader2, 'text-indigo-600 animate-spin', 'In progress'], blocked: [Ban, 'text-amber-600', 'Blocked'], todo: [Circle, 'text-zinc-300', 'Not started'],
}
const prUrl = (project: string, n: number) => project === 'openarbitre' ? `https://github.com/quentinhaenn/openarbitre/pull/${n}` : `https://github.com/acme/${project}/pull/${n}`
export const PrBadge = ({ project, pr }: { project: string; pr: Story['pr'] }) => !pr ? <span className="text-xs text-zinc-500">no PR yet</span> : (
  <a href={prUrl(project, pr.n)} target="_blank" onClick={(e) => e.stopPropagation()}>
    <Badge className={pr.state === 'merged' ? 'bg-violet-50 text-violet-700 ring-1 ring-violet-200' : pr.state === 'open' ? 'bg-emerald-50 text-emerald-700 ring-1 ring-emerald-200' : 'bg-zinc-100 text-zinc-600'}>
      {pr.state === 'merged' ? <GitMerge className="size-3" /> : <GitPullRequest className="size-3" />}#{pr.n} {pr.state}</Badge></a>
)

export function Progress() {
  const s = useStore()
  const p = s.project!
  const list = s.storiesOf(p)
  const [tab, setTab] = useState<'open' | 'done' | 'all'>('open')
  const waiting = list.filter((x) => x.wait)
  const active = list.filter((x) => x.tasks.length ? storyState(x) !== 'done' : storyState(x) === 'progress')
  const shown = list.filter((x) => tab === 'all' || (tab === 'done') === (storyState(x) === 'done'))
    .sort((a, b) => ['waiting', 'progress', 'todo', 'done'].indexOf(storyState(a)) - ['waiting', 'progress', 'todo', 'done'].indexOf(storyState(b)))
  const follow = (x: Story) => {
    const g = s.open.find((g) => g.project === p && (g.orch === x.id || (x.wait && g.title.toLowerCase().includes(x.wait.toLowerCase().split(' ').slice(-2).join(' ')))))
    if (g) return s.openGesture(g.id)
    if (x.pr) window.open(prUrl(p, x.pr.n), '_blank')
  }
  return (
    <div className="space-y-6">
      <div className="flex items-end justify-between gap-8">
        <div><h1 className="text-2xl font-semibold tracking-tight">Progress</h1>
          <p className="text-zinc-500">{p === 'openarbitre' ? 'Real snapshot of this repository’s story files and pull requests (6 Dec).' : 'Stories of this project and their eight steps.'}</p></div>
        <div className="flex items-end gap-4"><div className="w-80"><ProgressBar project={p} /></div><Button v="primary" onClick={() => s.setNewTask({ project: p })}><Plus className="size-4" />New story</Button></div>
      </div>

      {waiting.length > 0 && (
        <Card data-ann="waiting" className="border-amber-200">
          <CardHead title={<span className="flex items-center gap-2"><AlertCircle className="size-4 text-amber-600" />{waiting.length} waiting for you</span>} sub="Nothing moves on these until you decide." />
          <ul className="divide-y divide-zinc-100 border-t border-zinc-100">{waiting.map((x) => (
            <li key={x.id} className="flex items-center gap-3 px-4 py-2.5">
              <span className="w-14 text-xs font-semibold tabular-nums text-zinc-600">{x.id}</span><button onClick={() => s.openStory(p, x.id)} className="flex-1 truncate text-left hover:text-indigo-700 hover:underline cursor-pointer">{x.title}</button>
              <span className="text-[13px] font-medium text-amber-800">{x.wait}</span>
              <button onClick={() => follow(x)} className="inline-flex items-center gap-1 text-xs font-medium text-indigo-600 hover:underline cursor-pointer">{s.open.some((g) => g.orch === x.id || (x.wait && g.title.toLowerCase().includes(x.wait.toLowerCase().split(' ').slice(-2).join(' ')))) ? 'Open the request' : x.pr ? `Open PR #${x.pr.n}` : 'Open'}<ArrowUpRight className="size-3" /></button>
            </li>))}</ul>
        </Card>
      )}

      {active.map((x) => (
        <Card key={x.id}>
          <div className="flex items-start justify-between gap-4 px-5 pt-4">
            <div><p className="flex items-center gap-2 text-xs text-zinc-500"><span className="font-semibold tabular-nums text-zinc-700">{x.id}</span> · {STATE_LABEL[storyState(x)][0].toLowerCase()} <ZoneBadge x={x} /></p><button onClick={() => s.openStory(p, x.id)} className="text-left text-base font-semibold hover:text-indigo-700 hover:underline cursor-pointer">{x.title}</button></div>
            <PrBadge project={p} pr={x.pr} />
          </div>
          <div className="px-3 pt-4 pb-2"><Steps x={x} big /></div>
          {x.tasks.length === 0 ? <p className="border-t border-zinc-100 px-5 py-3 text-xs text-zinc-500">No plan tasks yet: they come with step 4 (Plan).</p> : <div className="border-t border-zinc-100 px-5 py-3">
            <p className="mb-2 text-xs font-medium text-zinc-500">Plan tasks · {x.tasks.filter((t) => t.state === 'done').length} of {x.tasks.length} done</p>
            <ul className="grid grid-cols-2 gap-x-6 gap-y-1.5">{x.tasks.map((t) => {
              const [I, cls, label] = TASK[t.state]
              return <li key={t.id} className="flex items-center gap-2 text-[13px]" title={label}><I className={cx('size-3.5 shrink-0', cls)} /><span className="text-xs font-semibold tabular-nums text-zinc-500">{t.id}</span><span className={cx('truncate', t.state === 'done' && 'text-zinc-500')}>{t.title}</span>{t.state === 'blocked' && <Badge className="bg-amber-50 text-amber-800">needs you</Badge>}</li>
            })}</ul>
          </div>}
        </Card>
      ))}

      <Card className="overflow-hidden">
        <div className="flex items-center justify-between px-4 pt-3.5 pb-2">
          <h3 data-ann="stories" className="text-sm font-semibold">Stories</h3>
          <div className="flex rounded-lg bg-zinc-100 p-0.5 text-xs">{(['open', 'done', 'all'] as const).map((t) => (
            <button key={t} onClick={() => setTab(t)} className={cx('rounded-md px-2.5 py-1 capitalize cursor-pointer', tab === t ? 'bg-white font-medium shadow-xs' : 'text-zinc-600')}>{t === 'open' ? 'Not done' : t}</button>))}</div>
        </div>
        <table className="w-full text-left">
          <thead className="border-y border-zinc-100 bg-zinc-50/60 text-xs text-zinc-500"><tr><th className="py-2 pl-4 font-medium">Story</th><th className="px-3 font-medium"><span className="flex gap-1" title={PHASES.map((p, i) => `${i + 1} ${p}`).join(", ")}>{PHASES.map((p, i) => <span key={p} className="w-[18px] text-center tabular-nums" title={p}>{i + 1}</span>)}</span></th><th className="px-3 font-medium">State</th><th className="px-3 font-medium">Pull request</th></tr></thead>
          <tbody className="divide-y divide-zinc-100">{shown.map((x) => {
            const st = storyState(x)
            return (
              <tr key={x.id} className="hover:bg-zinc-50/70">
                <td className="py-2.5 pl-4"><span className="mr-2.5 text-xs font-semibold tabular-nums text-zinc-600">{x.id}</span><span className="mr-2"><ZoneBadge x={x} /></span><button onClick={() => s.openStory(p, x.id)} className="font-medium hover:text-indigo-700 hover:underline cursor-pointer">{x.title}</button>{x.wait && <span className="ml-2 text-xs text-amber-800">· {x.wait}</span>}</td>
                <td className="px-3"><Steps x={x} /></td>
                <td className="px-3"><Badge className={STATE_LABEL[st][1]}>{STATE_LABEL[st][0]}</Badge></td>
                <td className="px-3"><PrBadge project={p} pr={x.pr} /></td>
              </tr>)
          })}</tbody>
        </table>
        {shown.length === 0 && <p className="px-4 py-6 text-center text-zinc-500">No story here.</p>}
        <div className="flex flex-wrap gap-4 border-t border-zinc-100 px-4 py-2.5 text-xs text-zinc-500">
          {(Object.keys(STEP) as Step[]).map((k) => <span key={k} className="flex items-center gap-1.5"><span className={cx('grid size-3.5 place-items-center rounded', STEP[k].cls)} />{STEP[k].label}</span>)}
          <span className="ml-auto">Steps: {PHASES.map((x, i) => `${i + 1} ${x}`).join(' · ')}</span>
        </div>
      </Card>
    </div>
  )
}

const ZONE_CLS: Record<Zone, string> = { Full: 'bg-violet-50 text-violet-700 ring-1 ring-violet-200', Std: 'bg-sky-50 text-sky-700 ring-1 ring-sky-200', Gen: 'bg-zinc-100 text-zinc-600 ring-1 ring-zinc-200' }
const phaseDiff = (from: Zone, to: Zone, prof: ReturnType<typeof useStore>['profiles']) => {
  const add = PHASES.filter((_, i) => !required(prof[from], i) && required(prof[to], i))
  const drop = PHASES.filter((_, i) => required(prof[from], i) && !required(prof[to], i))
  return [add, drop] as const
}

// Zone badge; click to change the zone and see which steps come or go.
export function ZoneBadge({ x }: { x: Story }) {
  const s = useStore()
  const [to, setTo] = useState<Zone>(x.zone)
  const [add, drop] = phaseDiff(x.zone, to, s.profiles)
  return (
    <Popover.Root onOpenChange={() => setTo(x.zone)}>
      <Popover.Trigger asChild><button title="Change the kind of code (and the steps it runs)" className={cx('inline-flex rounded px-1.5 py-px text-[10px] font-semibold tracking-wide cursor-pointer hover:opacity-80', ZONE_CLS[x.zone])}>{ZONE_LABEL[x.zone]}</button></Popover.Trigger>
      <Popover.Portal><Popover.Content align="start" sideOffset={6} className="z-50 w-80 space-y-2 rounded-xl border border-zinc-200 bg-white p-3 text-[13px] shadow-xl anim-fade">
        <p className="font-semibold">Kind of code of {x.id}</p>
        {(Object.keys(ZONES) as Zone[]).map((z) => (
          <label key={z} className={cx('flex cursor-pointer gap-2 rounded-lg p-2 ring-1', to === z ? 'bg-indigo-50/60 ring-indigo-300' : 'ring-zinc-200 hover:bg-zinc-50')}>
            <input type="radio" checked={to === z} onChange={() => setTo(z)} className="mt-0.5 accent-indigo-600" />
            <span><b className="font-semibold">{ZONE_LABEL[z]}</b> <span className="text-xs text-zinc-500">{ZONES[z]}</span></span>
          </label>))}
        {to !== x.zone && <p className="text-xs text-zinc-600">{add.length > 0 && <>Adds: <b className="text-emerald-700">{add.join(', ')}</b>. </>}{drop.length > 0 && <>Drops: <b className="text-rose-700">{drop.join(', ')}</b> (if not started).</>}{!add.length && !drop.length && 'Same steps.'}</p>}
        <Popover.Close asChild><Button size="sm" v="primary" className="w-full" disabled={to === x.zone} onClick={() => { s.setZone(x.id, to); s.say(`${x.id} is now ${ZONE_LABEL[to].toLowerCase()} code`, 'ok') }}>Change to {ZONE_LABEL[to].toLowerCase()}</Button></Popover.Close>
      </Popover.Content></Popover.Portal>
    </Popover.Root>
  )
}

export function NewTaskDialog() {
  const t = useStore().newTask
  return t ? <NewTask key={t.project + (t.title ?? '')} t={t} /> : null
}
function NewTask({ t }: { t: { project: string; title?: string } }) {
  const s = useStore()
  const [title, setTitle] = useState(t.title ?? '')
  const [zone, setZone] = useState<Zone | null>(null)
  const proposed = guessZone(title)
  const z = zone ?? proposed
  const prof = s.profiles[z]
  const list = s.storiesOf(t.project)
  const prefix = list[0]?.id.split('-')[0] ?? 'ST'
  const close = () => { s.setNewTask(null); setTitle(''); setZone(null) }
  return (
    <Dialog.Root open onOpenChange={(o) => !o && close()}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-zinc-900/30 anim-fade" />
        <Dialog.Content aria-describedby={undefined} className="fixed top-1/2 left-1/2 z-50 w-[560px] -translate-x-1/2 -translate-y-1/2 rounded-2xl border border-zinc-200 bg-white p-6 shadow-2xl anim-fade">
          <Dialog.Title className="text-lg font-semibold">New story in {t.project}</Dialog.Title>
          <p className="text-xs text-zinc-500">The orchestrator runs the cycle; the kind of code decides how many steps it takes.</p>
          <input autoFocus value={title} onChange={(e) => setTitle(e.target.value)} placeholder="What should be done? e.g. “Export invoices as CSV”"
            className="mt-4 h-10 w-full rounded-lg border border-zinc-200 bg-white px-3 outline-none focus:border-indigo-400 focus:ring-2 focus:ring-indigo-100" />
          <p className="mt-4 mb-2 text-xs text-zinc-600"><Workflow className="mr-1 inline size-3.5 align-[-2px] text-indigo-600" />The orchestrator proposes <b>{ZONE_LABEL[proposed]}</b>{title ? ` from “${title}”` : ''}. Keep it or pick another.</p>
          <div className="grid grid-cols-3 gap-2">{(Object.keys(ZONES) as Zone[]).map((k) => (
            <button key={k} onClick={() => setZone(k)} className={cx('rounded-lg p-2.5 text-left ring-1 cursor-pointer', z === k ? 'bg-indigo-50/60 ring-2 ring-indigo-400' : 'ring-zinc-200 hover:bg-zinc-50')}>
              <span className="flex items-center gap-1.5 font-semibold">{ZONE_LABEL[k]}{k === proposed && <span className="text-[10px] font-medium text-indigo-600">proposed</span>}</span>
              <span className="mt-0.5 block text-[11px] leading-snug text-zinc-500">{ZONES[k]}</span>
            </button>))}</div>
          <p className="mt-4 mb-1.5 text-xs font-medium text-zinc-500">Steps it will run</p>
          <div className="flex flex-wrap gap-1.5">{PHASES.map((ph, i) => required(prof, i)
            ? <Badge key={ph} className="bg-emerald-50 text-emerald-800 ring-1 ring-emerald-200">{i + 1} {ph}{i === 4 && prof.da === 'optional' && ' (if needed)'}{i === 0 && z === 'Gen' && ': one line, the title'}</Badge>
            : <Badge key={ph} className="border border-dashed border-zinc-300 bg-transparent text-zinc-500 line-through">{i + 1} {ph}</Badge>)}</div>
          <div className="mt-6 flex justify-end gap-2">
            <Button v="ghost" onClick={close}>Cancel</Button>
            <Button v="primary" disabled={!title} onClick={() => { s.addStory(t.project, { id: `${prefix}-${list.length + 40}`, title, zone: z, steps: PHASES.map((_, i) => i === PHASES.findIndex((__, j) => required(prof, j)) ? 'progress' : 'todo'), wait: null, questions: 0, pr: null, tasks: [] }); setTitle(''); setZone(null) }}>Start as {ZONE_LABEL[z].toLowerCase()}</Button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
