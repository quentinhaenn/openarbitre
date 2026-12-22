// Settings > Environments (ST-84): one card per environment, GitHub, Google calendar and capacity.
import { useEffect, useState } from 'react'
import { useRead, useStore } from '../store.tsx'
import { Button, Card, ChipInput, Field, UNSERVED } from '../ui.tsx'
import { GetStarted } from './GetStarted.tsx'
import { hasSecret, isUnknown, post, pilot, num, sent } from '../api.ts'
import { clearIf, outcomeLine } from '../card.ts'
import { ENVIRONMENTS, toAccounts, toConnect, usableLogins, type Connect } from '../prs.ts'
import { canConnect, githubBinding, googleBinding, hoursToMinutes, minutesToHours, resumeEnv, shouldReport, shownCalendars, toEnvironments, toGoogle, totalText, type EnvRow, type Google } from '../environments.ts'

/** gh's web login per environment and its binding (`prs.account.*`, ST-79), moved here from the GitHub section. */
function useGitHub() {
  const s = useStore()
  const accounts = useRead('prs.account.list')
  const logins = accounts?.ok ? toAccounts(accounts.data) : {}
  const known = useRead('prs.account.logins')
  const available = known?.ok ? usableLogins(known.data, logins) : []
  const [env, setEnv] = useState<string | null>(null)
  const [c, setC] = useState<Connect | null>(null)
  const can = s.can(['prs.account.connect', 'prs.account.connection', 'prs.account.set']).real
  useEffect(() => {
    if (!env) return
    let alive = true
    const tick = async () => {
      const r = await pilot('prs.account.connection', { input: {} }).catch(() => null)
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
  const use = async (e: string, login: string) => {
    const b = await s.runInWindow('prs.account.set', { environment: e, login }, `Open the Touch ID window to set the ${e} GitHub account.`)
    if (!b) return
    s.setSay(b.ok ? { ok: true, text: `${e} is ${login}.` } : outcomeLine(b))
    if (b.ok) s.reload()
  }
  return { logins, available, env, c, can, connect, use }
}

/** Google consent per environment: `anvil.calendar.connect`, then the link while `running`. */
/** The `at` of the last Google result said in this session (sessionStorage), so a result is said once. */
const REPORTED = 'anvil.calendar.reported'
const lastReported = (): number | undefined => {
  const v = sessionStorage.getItem(REPORTED)
  return v ? Number(v) : undefined
}

function useGoogle() {
  const s = useStore()
  const [env, setEnv] = useState<string | null>(null)
  const [g, setG] = useState<Google | null>(null)
  const [missing, setMissing] = useState<{ env: string; text: string } | null>(null)
  const has = s.can(['anvil.calendar.connect', 'anvil.calendar.connection']).real
  const say = (x: Google, e: string) => {
    if (x.at !== undefined) sessionStorage.setItem(REPORTED, String(x.at))
    if (x.state === 'failed') return s.setSay({ ok: false, text: x.reason ?? x.refusal ?? 'The Google connection failed.' })
    s.setSay({ ok: true, text: `${x.environment ?? e} is ${x.account ?? 'connected'}.` })
    s.reload()
  }
  const ready = !!s.presence?.open && hasSecret() // a pilot call never fires without an open window
  useEffect(() => {
    if (!ready) return
    let alive = true
    void pilot('anvil.calendar.connection', { input: {} }).catch(() => null).then((r) => {
      const x = r?.ok ? toGoogle(r.data) : null
      if (!alive || !x) return
      setG(x)
      const e = resumeEnv(x)
      if (e) return setEnv(e)
      if (shouldReport(x, lastReported())) say(x, '')
    })
    return () => {
      alive = false
    }
  }, [ready])
  useEffect(() => {
    if (!env) return
    let alive = true
    const tick = async () => {
      const r = await pilot('anvil.calendar.connection', { input: {} }).catch(() => null)
      const x = r?.ok ? toGoogle(r.data) : null
      if (!alive || !x) return
      setG(x)
      if (x.state === 'running') return
      setEnv(null)
      if (shouldReport(x, lastReported(), true)) say(x, env)
    }
    const t = setInterval(() => void tick(), 1000)
    return () => {
      alive = false
      clearInterval(t)
    }
  }, [env])
  const connect = async (e: string) => {
    const r = await s.runInWindow('anvil.calendar.connect', { environment: e, return_to: location.origin }, `Open the Touch ID window to connect Google for ${e}.`)
    if (!r) return
    setMissing(null)
    if (r.ok) {
      setG(null)
      setEnv(e)
    } else if (r.id === 'calendar_client_missing') setMissing({ env: e, text: r.message })
    else s.setSay(outcomeLine(r))
  }
  return { env, g, can: has && canConnect(has, g), has, connect, missing }
}

function Capacity({ row, minutes, other }: { row: EnvRow; minutes: number | undefined; other: number | undefined }) {
  const s = useStore()
  const [v, setV] = useState('')
  const m = hoursToMinutes(v, row.environment)
  const can = s.can(['plan.capacity.set']).real
  const save = async () => {
    if (m === null) return
    const r = await sent(post('plan.capacity.set', { environment: row.environment, minutes: m }))
    s.setSay(r.ok ? { ok: true, text: `${row.environment} capacity is ${minutesToHours(m)} h a day.` } : outcomeLine(r))
    if (r.ok) setV(clearIf(v))
    if (r.ok || isUnknown(r)) s.reload()
  }
  return (
    <Field label="Capacity" effect={`Hours a day for arbitration, in quarter hours (${row.environment === 'personal' ? '0 to 24' : '0.25 to 24'}).${other === undefined || minutes === undefined ? '' : ` Both environments: ${totalText(minutes, other)} a day.`}`}>
      <div className="flex items-center gap-2">
        <input aria-label={`${row.environment} capacity in hours`} inputMode="decimal" placeholder={minutes === undefined ? '' : minutesToHours(minutes)} value={v} onChange={(e) => setV(e.target.value)} className="h-8 w-20 rounded-md border border-line-strong px-2 text-right tabular-nums" />
        <span className="text-xs text-soft">h / day</span>
        <Button size="sm" disabled={!can || m === null} onClick={() => void save()}>Save</Button>
      </div>
    </Field>
  )
}

function Calendars({ row }: { row: EnvRow }) {
  const s = useStore()
  const stored = shownCalendars(row)
  const key = stored.join('\n')
  const [ids, setIds] = useState(stored)
  useEffect(() => setIds(stored), [key])
  const can = s.can(['anvil.environment.calendars.set']).real
  const save = async () => {
    const r = await s.runInWindow('anvil.environment.calendars.set', { environment: row.environment, calendars: ids }, `Open the Touch ID window to set the ${row.environment} calendars.`)
    if (!r) return
    s.setSay(r.ok ? { ok: true, text: `${row.environment} reads ${ids.join(', ')}.` } : outcomeLine(r))
    if (r.ok) s.reload()
  }
  return (
    <div className="border-t border-line px-5 py-4">
      <p className="font-medium">Calendars read</p>
      <p className="text-xs text-soft">Type a calendar id and press Enter (your own is <code>primary</code>); the list of your calendars is not available with the access asked. A first Google connection is read from the next server start; later changes apply at once.</p>
      <ChipInput label={`${row.environment} calendars`} values={ids} onChange={setIds} disabled={!can || !row.account} placeholder="Add a calendar id" />
      <div className="mt-2">
        <Button size="sm" disabled={!can || !row.account || ids.length === 0} onClick={() => void save()}>Save</Button>
      </div>
    </div>
  )
}

function Card1({ row, gh, go, minutes, other }: { row: EnvRow; gh: ReturnType<typeof useGitHub>; go: ReturnType<typeof useGoogle>; minutes?: number; other?: number }) {
  const s = useStore()
  const e = row.environment
  const disconnect = async () => {
    const r = await s.runInWindow('anvil.calendar.disconnect', { environment: e }, `Open the Touch ID window to disconnect Google for ${e}.`)
    if (!r) return
    s.setSay(r.ok ? { ok: true, text: `${e} is no longer connected to Google.` } : outcomeLine(r))
    if (r.ok) s.reload()
  }
  const canDisconnect = s.can(['anvil.calendar.disconnect']).real
  const ghb = githubBinding(gh.logins[e], gh.env !== null)
  const gob = googleBinding(row, go.g?.state === 'running')
  return (
    <Card>
      <h2 className="px-5 pt-4 text-lg font-medium">{e[0].toUpperCase() + e.slice(1)}</h2>
      {!gh.can && <p className="px-5 py-3 text-[13px] text-soft">This server cannot connect GitHub from here: enable the prs module.</p>}
      <Field label="GitHub" effect={ghb.label}>
        <div className="text-right">
          <div className="flex flex-wrap justify-end gap-2">
            {gh.available.map((l) => (
              <Button key={l} size="sm" disabled={!gh.can || gh.env !== null} onClick={() => void gh.use(e, l)}>Use {l}</Button>
            ))}
            {ghb.connect && <Button size="sm" disabled={!gh.can} onClick={() => void gh.connect(e)}>Connect GitHub</Button>}
          </div>
          {gh.env === e && gh.c?.state === 'running' && (
            <p role="status" className="mt-2 text-[13px]">
              {gh.c.code ? <>Type <code className="font-mono text-base font-medium">{gh.c.code}</code> at {gh.c.url ? <a className="text-action underline" href={gh.c.url} target="_blank" rel="noreferrer">{gh.c.url}</a> : 'GitHub'}.</> : 'Waiting for the code from gh…'}
            </p>
          )}
        </div>
      </Field>
      <Field label="Google" effect={gob.label}>
        <div className="text-right">
          {!go.has && <p className="mb-1 text-xs text-soft" title="Needs anvil.calendar.connect">Google cannot be connected here. {UNSERVED}</p>}
          <div className="flex justify-end gap-2">
            {gob.connect && <Button size="sm" disabled={!go.can} onClick={() => void go.connect(e)}>Connect Google</Button>}
            {gob.disconnect && <Button size="sm" v="danger" disabled={!canDisconnect} onClick={() => void disconnect()}>Disconnect</Button>}
          </div>
          {go.missing?.env === e && <p role="alert" className="mt-2 text-left text-[13px] text-error">{go.missing.text}</p>}
          {go.env === e && go.g?.state === 'running' && (
            <p role="status" className="mt-2 text-[13px]">
              {go.g.url ? <>Consent at <a className="text-action underline" href={go.g.url} target="_blank" rel="noreferrer">the Google page</a>.</> : 'Waiting for the consent link…'}
            </p>
          )}
        </div>
      </Field>
      <Calendars row={row} />
      <Capacity row={row} minutes={minutes} other={other} />
    </Card>
  )
}

export function Environments() {
  const gh = useGitHub()
  const go = useGoogle()
  const shown = useRead('anvil.environment.show')
  const rows = toEnvironments(shown?.ok ? shown.data : {})
  const cap = ENVIRONMENTS.map((e) => useRead('plan.capacity.show', { environment: e }))
  const mins = cap.map((r) => (r?.ok ? num(r.data, 'minutes') : undefined))
  return (
    <>
      <GetStarted />
      {rows.map((r, i) => (
        <Card1 key={r.environment} row={r} gh={gh} go={go} minutes={mins[i]} other={mins[1 - i]} />
      ))}
    </>
  )
}
