// Page state: everything shown comes from `anvil serve`, re-read on each change of the store.
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { ask, newTurn } from './turn.ts'
import { changes, hasSecret, list, num, pilot, pilotOnlyOf, post, read, setOnPresenceLost, sent, setPilotOnly, isUnknown, str, Unreachable, UNKNOWN_OUTCOME, type Obj, type Result } from './api.ts'
import { byDeferral, goPlan, lineMs, liveCheck, LIVE_SAID, noVersionSentence, outcomeLine, pilotCall, toCard, withExtras, type Action, type Card } from './card.ts'
import { lastOk, reviewCounts, type ReviewCounts } from './counters.ts'
import { availability, catalogueOf, modulesOf, type Availability, type Mod } from './greyed.ts'
import { ACTION, toProjects, type Projects } from './projects.ts'
import { decideInput, noteLine, staleLine } from './progress.ts'
import { toAccounts, type Environment, type PrList } from './prs.ts'
import { useScope } from './scope.ts'
import { closeWindow, enrol, needsFreshClick, openWindow, readPresence, removeAuthenticator, touchId, type Presence } from './presence.ts'
import { CALENDAR_NEEDS, createCalendar, createSnapshot, NO_CALENDAR, POLL_MS, PR_NEEDS, type CalendarState, type Controller, type Io, type Snapshot } from './snapshot.ts'

export type Conn = 'loading' | 'live' | 'down'
export type Say = { ok: boolean; text: string }
export type TouchAsk = { title: string; why: string; critical?: string; run: () => Promise<{ ok: true } | { ok: false; text: string }>; done: (ok: boolean) => void }
export type ConfirmAsk = { text: string; done: (typed: string | null) => void }

/** How long the page is held for the read that follows an answer (ST-214 RG-24). */
const HOLD_MS = 5000
const RETRY_MS = 2000
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

type Value = {
  conn: Conn
  /** Changes with every read of the store: screens re-read when it does. */
  gen: number
  catalogue: Set<string> | null
  /** Modules of the build and their state; `null` until read. */
  modules: Mod[] | null
  /** Turn a module on or off (Touch ID window first); the server's answer, `null` if nothing was sent. */
  switchModule: (module: string, enabled: boolean) => Promise<Result | null>
  can: (needs: string[]) => Availability
  /** Requests waiting for the pilot, in the server's order (`plan.list`). */
  cards: Card[]
  /** Requests that left the list during this visit (answered, done, sent back), newest first. */
  recent: Card[]
  loaded: boolean
  presence: Presence | null
  say: Say | null
  setSay: (s: Say | null) => void
  touchAsk: TouchAsk | null
  confirmAsk: ConfirmAsk | null
  /** True when the server accepted the gesture. */
  act: (c: Card, a: Action, note?: string) => Promise<boolean>
  recheck: () => Promise<void>
  /** "Check live state" on an unknown outcome: settle lost runs, re-read sources, re-read cards. */
  checkLive: () => Promise<void>
  /** A pilot action that is not about one request (settings): window first, then the pilot route. */
  setting: (action: string, input: Obj) => Promise<boolean>
  /** A read-only pilot action (settings): the window first, then the answer; `null` if no window. */
  readSetting: (action: string) => Promise<Result | null>
  /** Open the Touch ID window (prompt) unless this page already holds it; true when open. */
  reopenWindow: (why: string) => Promise<boolean>
  /** Answer the open phase decision of a story (`agents.chantier.decide`); the buttons wait for the open window. */
  decide: (chantier: string, option: string, note?: string, project?: string, extend?: boolean, rev?: number, digest?: string) => Promise<boolean>
  /** A pilot action whose result the caller shows (message box, start, retire): window open, else nothing is sent (A-7, no prompt); null when it did not run. */
  run: (action: string, input: Obj) => Promise<Result | null>
  /** Like `run`, but neither waits for another action nor holds one back (ST-238). */
  runAside: (action: string, input: Obj) => Promise<Result | null>
  /** Like `run`, but opens the Touch ID window first (merge, account): window first, then the pilot route; `null` when nothing was sent. */
  runInWindow: (action: string, input: Obj, why: string) => Promise<Result | null>
  enrolHere: () => Promise<void>
  removeKey: (id: string) => Promise<void>
  toggleWindow: () => Promise<void>
  reload: () => void
}

/** The words of an action that was not sent (ST-214 RG-22). */
const notSent = (why: string) => `Nothing was sent: ${why}`
const HELD = notSent('another action is running.')
const reason = (r: Result) => outcomeLine(r).text.replace(/^Refused: /, '')

type Step = TouchAsk['run']
/** A prompt's step before the send: any failure is "not sent", a dead server included (ST-214 RG-16). */
const beforeSend = (step: Step, failed: (text: string) => void): Step => async () => {
  let r: Awaited<ReturnType<Step>>
  try {
    r = await step()
  } catch (e) {
    if (!(e instanceof Unreachable)) throw e
    r = { ok: false, text: 'the server cannot be reached.' }
  }
  if (r.ok) return r
  const text = notSent(r.text)
  failed(text)
  return { ok: false, text }
}

const Ctx = createContext<Value | null>(null)
export const useStore = () => useContext(Ctx)!

/** Every request of the list in the server's order, with whether the list calls it active. */
async function loadCards(cat: Set<string>): Promise<{ card: Card; active: boolean }[]> {
  if (!cat.has('agents.gesture.list')) return []
  const l = await read('agents.gesture.list')
  if (!l.ok) return []
  const order = new Map<string, number>()
  if (cat.has('plan.list')) {
    const p = await read('plan.list')
    if (p.ok) list(p.data, 'items').forEach((i) => order.set(str(i, 'id') ?? '', num(i, 'position') ?? 0))
  }
  // ponytail: one show per request, in parallel; a batch read when lists pass ~200 requests
  const items = list(l.data, 'gestures')
  const shown = await Promise.all(items.map((g) => read('agents.gesture.show', { id: str(g, 'id') ?? '' })))
  const cards = shown.flatMap((r, i) => {
    const card = r.ok ? toCard(r.data) : null
    return card ? [{ card, active: str(items[i], 'status') === 'active' }] : []
  })
  return cards.sort((a, b) => (order.get(a.card.id) ?? Infinity) - (order.get(b.card.id) ?? Infinity))
}

export function StoreProvider({ children }: { children: ReactNode }) {
  const [conn, setConn] = useState<Conn>('loading')
  const [gen, setGen] = useState(0)
  const [catalogue, setCatalogue] = useState<Set<string> | null>(null)
  const [modules, setModules] = useState<Mod[] | null>(null)
  const [listed, setCards] = useState<Card[]>([])
  const [now, setNow] = useState(() => Date.now())
  const cards = useMemo(() => byDeferral(listed, now), [listed, now])
  // a deferral ends on its own: re-read the clock at the earliest end
  useEffect(() => {
    const ahead = listed.flatMap((c) => (c.deferredUntil !== undefined && c.deferredUntil > Date.now() ? [c.deferredUntil] : []))
    if (!ahead.length) return
    const t = setTimeout(() => setNow(Date.now()), Math.min(...ahead) - Date.now() + 250)
    return () => clearTimeout(t)
  }, [listed, now])
  const [recent, setRecent] = useState<Card[]>([])
  const seen = useRef(new Set<string>())
  const [loaded, setLoaded] = useState(false)
  const [presence, setPresence] = useState<Presence | null>(null)
  const [say, setSay] = useState<Say | null>(null)
  const [touchAsk, setTouchAsk] = useState<TouchAsk | null>(null)
  const [confirmAsk, setConfirmAsk] = useState<ConfirmAsk | null>(null)
  const [nudge, setNudge] = useState(0)
  const cat = useRef<Set<string> | null>(null)
  const busy = useRef(false)

  // Read when an action starts: a chain of actions keeps the functions of the click that began it.
  const windowOpen = useRef(false)
  const openings = useRef(0)
  /** The window's state; a read that an opening overtook says "closed" too late, so it is done again. */
  const readWindow = useCallback(async (): Promise<Presence | null> => {
    let n: number, p: Presence | null
    do {
      n = openings.current
      p = await readPresence()
    } while (n !== openings.current)
    if (p) windowOpen.current = p.open
    return p
  }, [])
  const looking = useRef(false)
  /** Shows the window's state; one read at a time, or hung ones would take all the browser's connections. */
  const showWindow = useCallback(async () => {
    if (looking.current) return
    looking.current = true
    try {
      const p = await readWindow()
      if (p) setPresence(p)
    } catch (e) {
      if (!(e instanceof Unreachable)) throw e
    } finally {
      looking.current = false
    }
  }, [readWindow])
  const started = useRef(0)
  const shown = useRef(0)
  const offer = (a: Result, m: Result) => {
    if (a.ok) {
      cat.current = catalogueOf(a.data)
      setPilotOnly(pilotOnlyOf(a.data))
      setCatalogue(cat.current)
    }
    if (m.ok) setModules(modulesOf(m.data))
  }
  /** Reads everything, then shows it at once; a read that ends after a newer one is dropped, its failure too (ST-214 RG-24). */
  const refresh = useCallback(async () => {
    const mine = ++started.current
    let a: Result, m: Result, all: Awaited<ReturnType<typeof loadCards>>, p: Presence | null
    try {
      a = await read('actions')
      m = await read('anvil.module.list')
      if (!shown.current) offer(a, m) // the first load does not wait for the requests
      all = await loadCards(a.ok ? catalogueOf(a.data) : (cat.current ?? new Set()))
      p = await readWindow()
    } catch (e) {
      if (mine < shown.current) return
      throw e
    }
    if (mine < shown.current) return
    shown.current = mine
    offer(a, m)
    const active = all.filter((x) => x.active).map((x) => x.card)
    active.forEach((c) => seen.current.add(c.id))
    const left = all.filter((x) => !x.active && seen.current.has(x.card.id)).map((x) => x.card)
    setCards(active)
    setNow(Date.now())
    setRecent(left.reverse())
    setPresence(p)
    setLoaded(true)
    setConn('live')
    setGen((g) => g + 1)
  }, [])

  // Read, then wait for the store to change (long poll); a failed request marks the service down and retries.
  useEffect(() => {
    const stop = new AbortController()
    ;(async () => {
      let seen = 0
      while (!stop.signal.aborted) {
        try {
          await refresh()
          while (!stop.signal.aborted) {
            const g = await changes(seen, stop.signal)
            if (g !== null) {
              seen = g
              break
            }
          }
        } catch (e) {
          if (!(e instanceof Unreachable)) throw e
          if (stop.signal.aborted) return
          setConn('down')
          await sleep(RETRY_MS)
        }
      }
    })()
    return () => stop.abort() // a poll left behind holds one of the browser's few connections
  }, [refresh, nudge])

  // While the window is open: count down each second, read it again every 5 s.
  useEffect(() => {
    if (!presence?.open) return
    const t = setInterval(() => setPresence((p) => (p ? { ...p, remainingS: Math.max(0, p.remainingS - 1) } : p)), 1000)
    const r = setInterval(() => void showWindow(), 5000)
    return () => {
      clearInterval(t)
      clearInterval(r)
    }
  }, [presence?.open])

  useEffect(() => {
    if (!say) return
    const t = setTimeout(() => setSay(null), lineMs(say.text))
    return () => clearTimeout(t)
  }, [say])

  const askTouch = useCallback((a: Omit<TouchAsk, 'done'>) => new Promise<boolean>((res) => setTouchAsk({ ...a, done: (ok) => (setTouchAsk(null), res(ok)) })), [])
  const askConfirm = useCallback((text: string) => new Promise<string | null>((res) => setConfirmAsk({ text, done: (v) => (setConfirmAsk(null), res(v)) })), [])
  const reload = useCallback(() => setNudge((n) => n + 1), [])
  // After a gesture: a failed read marks the service down and restarts the loop, which marks it live again.
  const refreshed = useCallback(() => refresh().catch(() => { setConn('down'); reload() }), [refresh, reload])
  // The read after an answer holds the page a few seconds, against a second click; after an unknown outcome, not at all (ST-214 RG-24).
  const reread = useCallback(async (r: Result) => {
    const read = refreshed()
    if (!isUnknown(r)) await Promise.race([read, sleep(HOLD_MS)])
  }, [refreshed])
  const finish = useCallback(async (r: Result, text?: string) => {
    const o = outcomeLine(r)
    setSay({ ok: o.ok, text: text ?? o.text })
    await reread(r)
  }, [reread])

  // One click: Touch ID is asked inside the click; the modal stays as the retry when the browser refuses it.
  const opening = useRef(false)
  const ensureWindow = useCallback(
    async (why: string) => {
      if (windowOpen.current && hasSecret()) return true // open without our secret (reload): reopen
      let failed = ''
      const run = beforeSend(async () => {
        const r = await openWindow(presence?.sandbox)
        if (r.ok) {
          windowOpen.current = true
          openings.current++
          void showWindow() // so that the page sees it close
        }
        return r.ok ? { ok: true } : { ok: false, text: reason(r) }
      }, (text) => (failed = text))
      if (opening.current) return (setSay({ ok: false, text: HELD }), false)
      opening.current = true
      setSay({ ok: true, text: why })
      try {
        const r = await run()
        if (r.ok) return (setSay(null), true)
        if (!needsFreshClick(r.text)) return (setSay({ ok: false, text: r.text }), false)
      } finally {
        opening.current = false
      }
      setSay(null)
      const ok = await askTouch({ title: 'Touch ID', why, run })
      if (!ok) setSay({ ok: false, text: failed })
      return ok
    },
    [presence?.sandbox, askTouch],
  )

  // A refused pilot call (window closed, or secret lost on reload): ask to reopen, once at a time.
  useEffect(() => {
    setOnPresenceLost(() => {
      windowOpen.current = false
      if (!touchAsk && !busy.current) void ensureWindow('The Touch ID window must be reopened on this page.')
    })
    return () => setOnPresenceLost(null)
  }, [touchAsk, ensureWindow])

  // One pilot action at a time: a second click while a prompt is open must not replace it.
  const alone = useCallback(async (f: () => Promise<void>) => {
    if (busy.current) return setSay({ ok: false, text: HELD })
    busy.current = true
    try {
      await f()
    } finally {
      busy.current = false
    }
  }, [])

  const act = useCallback(
    async (c: Card, a: Action, note = '') => {
      let ok = false
      await alone(async () => {
        const call = pilotCall(c, a, note)
        if (!call) return setSay({ ok: false, text: notSent(noVersionSentence) })
        if (!(await ensureWindow(`Open the Touch ID window to answer “${c.title}”.`))) return
        let confirm: string | undefined
        let proof: Obj | undefined
        if (a.t === 'go') {
          const plan = goPlan(c)
          if (plan.t === 'unnameable') return setSay({ ok: false, text: notSent(reason({ ok: false, id: 'nothing_to_name', message: '' })) })
          if (plan.t === 'confirm') {
            const typed = await askConfirm(plan.text)
            if (typed === null) return setSay({ ok: false, text: notSent('the production confirmation was cancelled.') })
            confirm = typed
          }
          if (c.critical) {
            let failed = notSent('Touch ID was cancelled.')
            const proven = await askTouch({
              title: 'Touch ID required again',
              why: `Authorize “${c.title}”.`,
              critical: c.target ?? c.confirmText ?? 'critical target',
              run: beforeSend(async () => {
                const p = await touchId({ purpose: 'go', id: c.id, fingerprint: c.fingerprint })
                if (!p.ok) return p
                proof = p.proof
                return { ok: true }
              }, (text) => (failed = text)),
            })
            if (!proven) return setSay({ ok: false, text: failed })
          }
        }
        const r = await sent(pilot(call.name, withExtras(call.body, confirm, proof)))
        ok = r.ok
        await finish(r)
      })
      return ok
    },
    [alone, ensureWindow, askConfirm, askTouch, finish],
  )

  /** True when the server accepted the change. */
  const setting = useCallback(
    async (action: string, input: Obj): Promise<boolean> => {
      let ok = false
      await alone(async () => {
        if (!(await ensureWindow('Open the Touch ID window to change a setting.'))) return
        const r = await sent(pilot(action, { input }))
        ok = r.ok
        await finish(r)
      })
      return ok
    },
    [alone, ensureWindow, finish],
  )
  const readSetting = useCallback(
    async (action: string) => ((await ensureWindow('Open the Touch ID window to read this setting.')) ? pilot(action, { input: {} }) : null),
    [ensureWindow],
  )
  const decide = useCallback(
    async (chantier: string, option: string, note = '', project = '', extend = false, rev?: number, digest?: string): Promise<boolean> => {
      let ok = false
      await alone(async () => {
        const r = await sent(pilot('agents.chantier.decide', { input: decideInput(chantier, option, note, project, extend, rev, digest) }))
        ok = r.ok
        const moved = !r.ok && (r.id === 'rev_stale' || r.id === 'gesture_changed')
        await finish(r, r.ok ? (noteLine(note, r.data) ?? undefined) : moved ? staleLine(r.data ?? {}) : undefined)
      })
      return ok
    },
    [alone, finish],
  )
  const runAside = useCallback(
    async (action: string, input: Obj): Promise<Result | null> => {
      if (!windowOpen.current) return (setSay({ ok: false, text: notSent('the Touch ID window is closed.') }), null)
      const r = await sent(post(action, { ...input }))
      await reread(r)
      return r
    },
    [reread],
  )
  const run = useCallback(
    async (action: string, input: Obj): Promise<Result | null> => {
      if (busy.current) return (setSay({ ok: false, text: HELD }), null)
      busy.current = true
      try {
        return await runAside(action, input)
      } finally {
        busy.current = false
      }
    },
    [runAside],
  )
  const switchModule = useCallback(
    async (module: string, enabled: boolean): Promise<Result | null> => {
      const out: { r: Result | null } = { r: null }
      await alone(async () => {
        if (!(await ensureWindow(`Open the Touch ID window to turn the ${module} module ${enabled ? 'on' : 'off'}.`))) return
        out.r = await sent(pilot('anvil.module.switch', { input: { module, enabled } }))
        await reread(out.r)
      })
      return out.r
    },
    [alone, ensureWindow, reread],
  )
  const runInWindow = useCallback(async (action: string, input: Obj, why: string): Promise<Result | null> => {
    if (busy.current) return (setSay({ ok: false, text: HELD }), null)
    busy.current = true
    try {
      if (!(await ensureWindow(why))) return null // null: no call left
      const r = await sent(post(action, { ...input }))
      if (isUnknown(r)) {
        setSay({ ok: false, text: UNKNOWN_OUTCOME })
        void reread(r)
      }
      return r
    } finally {
      busy.current = false
    }
  }, [ensureWindow, reread])
  const enrolHere = useCallback(async () => finish(await sent(enrol())), [finish])
  const removeKey = useCallback(async (id: string) => finish(await sent(removeAuthenticator(id))), [finish])
  const recheck = useCallback(async () => finish(await sent(post('anvil.source.refresh'))), [finish])
  const checkLive = useCallback(async () => {
    const r = await liveCheck((a) => sent(post(a)), (a) => availability(catalogue, [a]).real)
    setSay(r.ok ? { ok: true, text: LIVE_SAID } : outcomeLine(r))
    await reread(r)
  }, [catalogue, reread])
  const toggleWindow = useCallback(async () => {
    if (presence?.open) return finish(await sent(closeWindow()))
    if (await ensureWindow('Open the Touch ID window: merges and approvals then need no touch until it closes.')) await refreshed()
  }, [presence?.open, finish, ensureWindow, refresh])

  const value = useMemo<Value>(
    () => ({ conn, gen, catalogue, modules, switchModule, can: (n) => availability(catalogue, n, modules), cards, recent, loaded, presence, say, setSay, touchAsk, confirmAsk, act, recheck, checkLive, setting, readSetting, reopenWindow: ensureWindow, decide, run, runAside, runInWindow, enrolHere, removeKey, toggleWindow, reload }),
    [conn, gen, catalogue, modules, switchModule, cards, recent, loaded, presence, say, touchAsk, confirmAsk, act, recheck, checkLive, setting, readSetting, ensureWindow, decide, run, runAside, runInWindow, enrolHere, removeKey, toggleWindow, reload],
  )
  return (
    <Ctx.Provider value={value}>
      <PrSnapshots>
        <CalendarSnapshot>{children}</CalendarSnapshot>
      </PrSnapshots>
    </Ctx.Provider>
  )
}

const inFlight = new Map<string, Promise<Result>>()
/** One request for identical reads in flight; `gen` in the key, so none reuses one from before a write. */
function sharedRead(action: string, input: string, gen: number, conn: Conn): Promise<Result> {
  const k = JSON.stringify([action, input, gen, conn])
  let p = inFlight.get(k)
  if (!p) inFlight.set(k, (p = read(action, JSON.parse(input) as Obj).finally(() => inFlight.delete(k))))
  return p
}

/** `useReads` of one input; `null` until it has answered. */
export function useRead(action: string, input: Obj = {}, enabled = true) {
  return useReads(action, [input], enabled)?.[0] ?? null
}

/** Re-reads `action` for every input whenever the store changes, an answer the next change overtook included (else a busy store starves a slow read); keeps the last answers while the service is down; reads nothing when `enabled` is false (action not in the catalogue). */
export function useReads(action: string, inputs: Obj[], enabled = true) {
  const { gen, conn } = useStore()
  const [r, setR] = useState<Result[] | null>(null)
  const key = JSON.stringify(inputs.map((i) => JSON.stringify(i)))
  const turn = useRef(newTurn())
  useEffect(() => {
    // switched off, the question is forgotten: a late answer must not come back
    const show = ask(turn, enabled ? `${action} ${key}` : '')
    if (!enabled) return
    Promise.all((JSON.parse(key) as string[]).map((k) => sharedRead(action, k, gen, conn)))
      .then((x) => show() && setR(x))
      .catch(() => undefined)
  }, [action, key, gen, conn, enabled])
  return r
}

/** `useRead` for a count: a failed read keeps the last good answer (`lastOk`, counters.ts). */
export function useLastRead(action: string, input: Obj = {}, enabled = true) {
  const r = useRead(action, input, enabled)
  const last = useRef<Result | null>(null)
  last.current = lastOk(last.current, r)
  return last.current
}

/** The project reading when the server offers it (`real`), re-read with the store. `data` is null until the first answer (`pending`), `refused` says why it stays so. */
export function useProjects(): { real: boolean; pending: boolean; data: Projects | null; refused: string | null; answer: Result | null } {
  const { can } = useStore()
  const real = can([ACTION]).real
  const r = useLastRead(ACTION)
  return { real, pending: real && !r, data: real && r?.ok ? toProjects(r.data) : null, refused: r && !r.ok ? `${r.id}: ${r.message}` : null, answer: r }
}

type PrEnv = { environment: Environment; state: Snapshot; open: Controller['open']; refresh: Controller['refresh'] }
type PrValue = { envs: PrEnv[]; now: number; answered: boolean; refused: string }
const PrCtx = createContext<PrValue>({ envs: [], now: 0, answered: false, refused: '' })
const IO: Io = { read, post, now: () => Date.now() }

/** A new controller, hence an empty state, when the login changes. */
function useController(environment: Environment, login: string | undefined, onChange: () => void) {
  // eslint-disable-next-line react-hooks/exhaustive-deps
  return useMemo(() => (login ? { environment, ...createSnapshot(environment, IO, onChange) } : null), [environment, login])
}

/** The one reading of the PR snapshots (ST-182): loaded with the store, polled while the tab is visible. */
function PrSnapshots({ children }: { children: ReactNode }) {
  const { can, gen, conn } = useStore()
  const real = can(PR_NEEDS).real
  const acc = useLastRead('prs.account.list', {}, real)
  const logins = real && acc?.ok ? toAccounts(acc.data) : {}
  const [changed, setChanged] = useState(0)
  const onChange = useCallback(() => setChanged((n) => n + 1), [])
  const employer = useController('employer', logins.employer, onChange)
  const personal = useController('personal', logins.personal, onChange)
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => void employer?.load(), [employer, gen, conn])
  useEffect(() => void personal?.load(), [personal, gen, conn])
  useEffect(() => {
    const t = setInterval(() => {
      if (document.hidden) return
      void employer?.poll()
      void personal?.poll()
      setNow(Date.now())
    }, POLL_MS)
    return () => clearInterval(t)
  }, [employer, personal])
  const answered = acc !== null
  const refused = real && acc && !acc.ok ? outcomeLine(acc).text : '' // the accounts could not be read
  const value = useMemo<PrValue>(
    () => ({ envs: [employer, personal].flatMap((c) => (c ? [{ environment: c.environment, state: c.state(), open: c.open, refresh: c.refresh }] : [])), now, answered, refused }),
    // `changed`: a controller has a new state
    [employer, personal, changed, now, answered, refused],
  )
  return <PrCtx.Provider value={value}>{children}</PrCtx.Provider>
}

export const usePrSnapshots = () => useContext(PrCtx)

/** The PR lists of the environments with a GitHub login (empty when the prs module is off). */
export function usePrLists(): PrList[] {
  return usePrSnapshots().envs.flatMap((x) => x.state.list ?? [])
}

/** The Review counts of the global scope. */
export function useReviewCounts(): ReviewCounts {
  const rows = useProjects().data?.projects ?? []
  return reviewCounts(usePrLists(), useScope()[0], (project) => rows.find((p) => p.name === project)?.repos ?? [])
}

type CalendarValue = { state: CalendarState; now: number; open?: () => Promise<void>; refresh: () => Promise<void> }
const CalendarCtx = createContext<CalendarValue>({ state: NO_CALENDAR, now: 0, refresh: async () => undefined })

/** The one reading of the calendar snapshot (ST-184): loaded with the store, re-read while the tab is visible. */
function CalendarSnapshot({ children }: { children: ReactNode }) {
  const { can, gen, conn, reload } = useStore()
  const real = can(CALENDAR_NEEDS).real
  const [changed, setChanged] = useState(0)
  const calendar = useMemo(() => (real ? createCalendar(IO, () => setChanged((n) => n + 1), reload) : null), [real, reload])
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => void calendar?.load(), [calendar, gen, conn])
  useEffect(() => {
    const t = setInterval(() => {
      if (document.hidden) return
      void calendar?.load()
      setNow(Date.now())
    }, POLL_MS)
    return () => clearInterval(t)
  }, [calendar])
  const value = useMemo<CalendarValue>(
    () => ({ state: calendar?.state() ?? NO_CALENDAR, now, open: calendar?.open, refresh: calendar?.refresh ?? (async () => undefined) }),
    [calendar, changed, now],
  )
  return <CalendarCtx.Provider value={value}>{children}</CalendarCtx.Provider>
}

/** The calendar snapshot; a screen that calls this fetches it when it is old. */
export function useCalendar() {
  const { state, now, open, refresh } = useContext(CalendarCtx)
  useEffect(() => void open?.(), [open])
  return { state, now, refresh }
}
