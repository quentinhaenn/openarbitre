// Overview "Get started": the prerequisites, each read from the real state (ST-87).
import { useEffect, useState } from 'react'
import { read, num } from '../api.ts'
import { toEnvironments } from '../environments.ts'
import { HIDE_KEY, pending, rows, type Inputs } from '../onboarding.ts'
import { ENVIRONMENTS, toAccounts } from '../prs.ts'
import { SHOW, toSetup, type SetupRepo } from '../setup.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Button, Card } from '../ui.tsx'

const MARK = { done: 'Done', todo: 'To do', unknown: 'Unknown' } as const

export function GetStarted() {
  const { presence, gen } = useStore()
  const [hidden, setHidden] = useState(() => localStorage.getItem(HIDE_KEY) === '1')
  const acc = useRead('prs.account.list')
  const env = useRead('arbitre.environment.show')
  const cap = ENVIRONMENTS.map((e) => useRead('plan.capacity.show', { environment: e }))
  const pr = useProjects()
  const [setup, setSetup] = useState<Record<string, SetupRepo[]> | null>(null)
  const names = (pr.data?.projects ?? []).filter((p) => p.repos.length > 0).map((p) => p.name).join('\n')
  useEffect(() => {
    if (!names) return setSetup({})
    let alive = true
    void Promise.all(names.split('\n').map(async (p) => [p, await read(SHOW, { project: p })] as const)).then((rs) => {
      if (alive) setSetup(Object.fromEntries(rs.flatMap(([p, r]) => (r.ok ? [[p, toSetup(r.data)]] : []))))
    })
    return () => {
      alive = false
    }
  }, [names, gen])
  if (hidden) return null
  const i: Inputs = {
    authenticators: presence ? presence.authenticators.length : null,
    accounts: acc?.ok ? toAccounts(acc.data) : null,
    envs: env?.ok ? toEnvironments(env.data) : null,
    capacity: cap.every((r) => r?.ok) ? cap.map((r) => (r?.ok ? num(r.data, 'minutes') : undefined)) : null,
    projects: pr.data?.projects ?? null,
    setup,
  }
  const list = rows(i)
  if (!pending(list) && list.length) return null
  return (
    <Card className="space-y-2 px-4 py-3.5">
      <div className="flex items-center gap-2">
        <h2 className="text-[15px] font-semibold">Get started</h2>
        <span className="flex-1" />
        <Button size="sm" v="ghost" onClick={() => (localStorage.setItem(HIDE_KEY, '1'), setHidden(true))}>Hide</Button>
      </div>
      <ul className="space-y-1.5 text-[13px]">
        {list.map((r) => (
          <li key={r.id} className="flex flex-wrap items-baseline gap-x-2">
            <span className={r.state === 'done' ? 'text-emerald-800' : r.state === 'todo' ? 'text-amber-900' : 'text-zinc-600'}>{MARK[r.state]}</span>
            <span className="font-medium">{r.label}</span>
            {r.state !== 'done' && (
              <span className="text-zinc-600">
                {r.detail} {r.to ? <a className="underline" href={r.to}>{r.fix}</a> : r.fix}
              </span>
            )}
          </li>
        ))}
      </ul>
      <p className="text-xs text-zinc-600">Run <code>arbitre serve install</code> once so the interface starts at login. The Touch ID window closes on reload: open it again.</p>
    </Card>
  )
}
