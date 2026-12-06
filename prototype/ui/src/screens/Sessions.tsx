import { Bot, Eraser, Workflow, CornerDownRight, Plus, Square, TerminalSquare } from 'lucide-react'
import { useEffect, useState } from 'react'
import { PROJECTS, type SessionState } from '../data'
import { useStore } from '../store'
import { Button, cx, Empty, ProjectTag, SESSION_STATE, Sheet, StateBadge } from '../ui'

const FILTERS: [string, SessionState[]][] = [['All', ['permission', 'waiting', 'working', 'silent', 'idle', 'finished']], ['Waiting for you', ['permission', 'waiting']], ['Working', ['working']], ['Silent', ['silent']], ['Idle or finished', ['idle', 'finished']]]

export function SessionsSheet() {
  const s = useStore()
  const [f, setF] = useState(0)
  const [open, setOpen] = useState<string | null>(null)
  useEffect(() => { setOpen(s.sessionsOpen?.focus ?? null); setF(0) }, [s.sessionsOpen])
  const pool = s.sessions.filter((x) => !s.project || x.project === s.project)
  const list = pool.filter((x) => FILTERS[f][1].includes(x.state))
  const cleanable = pool.filter((x) => x.state === 'idle' || x.state === 'finished')
  const running = s.sessions.filter((x) => !x.orchestrator && x.state !== 'idle' && x.state !== 'finished').length
  const orchs = s.sessions.filter((x) => x.orchestrator).length
  const remove = (ids: string[], verb: string) => { s.setSessions((all) => all.filter((x) => !ids.includes(x.id))); s.say(verb, 'ok') }

  return (
    <Sheet open={!!s.sessionsOpen} onClose={s.closeSessions} title={s.project ? `Sessions in ${s.project}` : 'All sessions'} width="w-[640px]">
      <div className="flex items-center justify-between px-6 pt-5">
        <div><p className="text-xl font-semibold tracking-tight">{running} of 12 running</p><p className="text-xs text-zinc-500">Plus {orchs} orchestrators, one per project, outside the limit set in Settings.</p></div>
        <div className="flex gap-2">
          {cleanable.length > 0 && <Button size="sm" onClick={() => remove(cleanable.map((x) => x.id), `${cleanable.length} sessions cleaned up`)}><Eraser className="size-3.5" />Clean up {cleanable.length} idle</Button>}
          <Button size="sm" v="primary" onClick={() => s.say('Start a session: to come (needs the session launcher)')}><Plus className="size-3.5" />Start a session</Button>
        </div>
      </div>
      <div data-ann="tabs" className="mt-4 flex gap-1 border-b border-zinc-100 px-6">
        {FILTERS.map(([l, st], i) => {
          const n = pool.filter((x) => st.includes(x.state)).length
          return <button key={l} onClick={() => setF(i)} className={cx('-mb-px border-b-2 px-2.5 pb-2 text-[13px] cursor-pointer', f === i ? 'border-zinc-900 font-medium text-zinc-900' : 'border-transparent text-zinc-500 hover:text-zinc-800')}>{l} <span className="text-zinc-500 tabular-nums">{n}</span></button>
        })}
      </div>
      {list.length === 0 && <Empty icon={Bot} title="No session here" sub="Sessions appear as soon as an agent starts working." />}
      {PROJECTS.filter((p) => list.some((x) => x.project === p.id)).map((p) => (
        <div key={p.id} className="px-6 pt-4">
          {!s.project && <p className="mb-1.5"><ProjectTag p={p.id} /></p>}
          <ul className="divide-y divide-zinc-100 rounded-lg border border-zinc-200">
            {list.filter((x) => x.project === p.id).sort((a, b) => (a.orchestrator ? 0 : a.parent ? 1 : 2) - (b.orchestrator ? 0 : b.parent ? 1 : 2)).map((x) => (
              <li key={x.id} className={cx(open === x.id && 'bg-zinc-50/60')}>
                <div className="flex cursor-pointer items-center gap-3 px-3 py-2.5" onClick={() => setOpen(open === x.id ? null : x.id)}>
                  {x.parent && <CornerDownRight className="ml-1 size-3.5 text-zinc-300" />}
                  {x.orchestrator ? <Workflow className="size-4 text-indigo-600" /> : <span className={cx('size-2 rounded-full', SESSION_STATE[x.state].dot)} />}
                  <div className="min-w-0 flex-1"><p className="font-medium">{x.name}{x.orchestrator && <span className="ml-2 text-xs font-normal text-zinc-500">runs the stories{x.story && ` · ${x.story}`}</span>}{!x.orchestrator && !x.parent && <span className="ml-2 text-xs font-normal text-zinc-500">started by hand</span>}</p><p className="truncate text-xs text-zinc-500">{x.note} · {x.tool} · {x.since}</p></div>
                  <span data-ann={open === x.id ? 'state' : undefined}><StateBadge s={x.state} /></span>
                  <div className="flex gap-1" onClick={(e) => e.stopPropagation()}>
                    {x.state === 'idle' || x.state === 'finished'
                      ? <Button size="sm" v="ghost" onClick={() => remove([x.id], `“${x.name}” cleaned up`)}><Eraser className="size-3.5" />Clean</Button>
                      : <Button size="sm" v="ghost" className="text-rose-700 hover:bg-rose-50" onClick={() => { s.setSessions((all) => all.map((y) => y.id === x.id ? { ...y, state: 'idle', note: 'Stopped by you' } : y)); s.say(`“${x.name}” stopped`) }}><Square className="size-3.5" />Stop</Button>}
                  </div>
                </div>
                {open === x.id && (
                  <div className="px-3 pb-3">
                    <div data-ann="log" className="rounded-lg bg-[#18181b] p-3 font-mono text-[12px] leading-relaxed text-[#d4d4d8]">
                      {x.log.map((l) => <p key={l}><span className="text-zinc-500">›</span> {l}</p>)}
                      {x.state === 'working' && <p className="text-emerald-400">▍</p>}
                    </div>
                    <div className="mt-2 flex items-center gap-2">
                      <input placeholder={`Message ${x.name}…`} className="h-8 flex-1 rounded-md border border-zinc-200 bg-white px-2.5 text-[13px] outline-none focus:border-indigo-400" onKeyDown={(e) => { if (e.key === 'Enter') { s.say('Chat with a session: to come (stub)'); (e.target as HTMLInputElement).value = '' } }} />
                      <Button size="sm" onClick={() => s.openTerminal({ title: x.name, cwd: `~/work/${x.project}/.worktrees/${x.id}`, project: x.project, intro: [`Working copy of the session “${x.name}”`] })}><TerminalSquare className="size-3.5" />Terminal</Button>
                    </div>
                  </div>
                )}
              </li>
            ))}
          </ul>
        </div>
      ))}
      <div className="h-6" />
    </Sheet>
  )
}
