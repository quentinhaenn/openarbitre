// The page's reading of the PR snapshot (ST-182; `.ctdd/stories/ST-182/`): only `open` and `refresh` fetch.
import { num, str, UNEXPECTED, type Obj, type Result } from './api.ts'
import { outcomeLine } from './card.ts'
import { toPrList, type PrList } from './prs.ts'
import { nextList } from './review.ts'

/** `snapshot.max_age` of the server, in ms. */
export const MAX_AGE_MS = 120_000
export const POLL_MS = 15_000

export type Meta = { fetchedAt: number; version: number; status: string }
export type Snapshot = {
  list: PrList | null
  meta: Meta | null
  /** The list is not the latest one: a read or the last fetch failed. */
  old: boolean
  /** Why it is old. */
  error: string
  /** Why the last `prs.refresh` was refused. */
  refreshError: string
  refreshing: boolean
}
export type Io = { read: (action: string, input: Obj) => Promise<Result>; post: (action: string, body: Obj) => Promise<Result>; now: () => number }
export type Controller = {
  state: () => Snapshot
  /** Read the stored snapshot. */
  load: () => Promise<void>
  /** Read the version; `load` only when it moved. */
  poll: () => Promise<void>
  /** `load`, then fetch when `shouldRefresh`. */
  open: () => Promise<void>
  /** Fetch whatever the age. */
  refresh: () => Promise<void>
}

/** What the server must offer for the PR lists to be read. */
export const PR_NEEDS = ['prs.list', 'prs.account.list']

export const EMPTY: Snapshot = { list: null, meta: null, old: false, error: '', refreshError: '', refreshing: false }

/** Nothing read yet and nothing failed. */
export const unread = (s: Snapshot): boolean => !s.list && !s.error

/** Why a list is not the latest, or was never read, as sentences. */
export const problemsOf = (s: Snapshot): string[] => [s.refreshError, s.old || !s.list ? s.error : ''].filter(Boolean).map((t) => (/[.!?]$/.test(t) ? t : `${t}.`))

export const listInput = (environment: string): Obj => ({ environment })

export const refreshInput = (environment: string, force = false): Obj => ({ environment, ...(force ? { force: 'yes' } : {}) })

/** `fetched_at`, `snapshot_version` and `status` of a `prs.list` or `prs.version` answer; `null` without them. */
export function toMeta(d: Obj): Meta | null {
  const fetchedAt = num(d, 'fetched_at')
  const version = num(d, 'snapshot_version')
  const status = str(d, 'status')
  return fetchedAt === undefined || version === undefined || status === undefined ? null : { fetchedAt, version, status }
}

/** The stored snapshot is not the one already read (a failed fetch moves only the status). */
export function moved(last: Meta | null, next: Meta): boolean {
  return !last || last.version !== next.version || last.fetchedAt !== next.fetchedAt || last.status !== next.status
}

export function shouldRefresh(m: Meta, now: number): boolean {
  return m.status !== 'ok' || now - m.fetchedAt >= MAX_AGE_MS
}

/** How old the rows are, in words (AC-5). */
export function snapshotLabel(m: Meta, now: number): string {
  if (m.fetchedAt === 0) return 'not fetched yet'
  const min = Math.floor((now - m.fetchedAt) / 60_000)
  if (min < 1) return 'updated just now'
  return `updated ${min < 60 ? `${min} min` : min < 1440 ? `${Math.floor(min / 60)} h` : `${Math.floor(min / 1440)} d`} ago`
}

const UNREACHABLE = 'The server cannot be reached.'
const FAILED = 'failed:'

/** One environment's reading; `onChange` gets every new state. Only the latest `load` applies. */
export function createSnapshot(environment: string, io: Io, onChange: (s: Snapshot) => void): Controller {
  let state = EMPTY
  let latest = 0
  let lost = false // the last applied read gave nothing
  const set = (patch: Partial<Snapshot>) => onChange((state = { ...state, ...patch }))

  /** The meta of this read's own answer, even when a later load superseded it (`open` needs it); `null` when it failed. */
  async function readList(): Promise<Meta | null> {
    const mine = ++latest
    let list: PrList | null = null
    let meta: Meta | null = null
    let error: string
    try {
      const r = await io.read('prs.list', listInput(environment))
      if (r.ok) {
        list = toPrList(r.data)
        meta = toMeta(r.data)
      }
      error = r.ok ? UNEXPECTED : outcomeLine(r).text
    } catch {
      error = UNREACHABLE
    }
    const good = list && meta ? meta : null
    if (mine !== latest) return good
    lost = !good
    if (good) {
      const failed = good.status.startsWith(FAILED)
      set({ list, meta: good, old: failed, error: failed ? good.status.slice(FAILED.length) : '' })
    } else set({ ...nextList(state.list, null), error })
    return good
  }

  const load = async () => void (await readList())

  async function fetchNow(force: boolean) {
    if (state.refreshing) return
    set({ refreshing: true, refreshError: '' })
    try {
      const r = await io.post('prs.refresh', refreshInput(environment, force))
      if (!r.ok) set({ refreshError: outcomeLine(r).text })
    } catch {
      set({ refreshError: UNREACHABLE })
    }
    await load()
    set({ refreshing: false })
  }

  return {
    state: () => state,
    load,
    poll: async () => {
      try {
        const r = await io.read('prs.version', listInput(environment))
        const m = r.ok ? toMeta(r.data) : null
        if (m && (lost || moved(state.meta, m))) await load()
      } catch {
        // the next tick asks again
      }
    },
    open: async () => {
      const m = await readList()
      if (m && shouldRefresh(m, io.now())) await fetchNow(false)
    },
    refresh: () => fetchNow(true),
  }
}

/** What the server must offer for the calendar snapshot to be fetched (ST-184). */
export const CALENDAR_NEEDS = ['plan.calendar.refresh', 'plan.calendar.version']

export type CalendarMeta = Meta & { agenda: string }
export type CalendarState = { meta: CalendarMeta | null; refreshError: string; refreshing: boolean }
export type CalendarController = {
  state: () => CalendarState
  /** Read the version and age; never calls the calendar. */
  load: () => Promise<void>
  /** `load`, then fetch when a calendar is connected and `shouldRefresh`. */
  open: () => Promise<void>
  /** Fetch whatever the age. */
  refresh: () => Promise<void>
}

export const NO_CALENDAR: CalendarState = { meta: null, refreshError: '', refreshing: false }

export const calendarRefreshInput = (force = false): Obj => (force ? { force: 'yes' } : {})

/** `revision`, `fetched_at`, `status` and `agenda` of `plan.calendar.version`; `null` without them. */
export function toCalendarMeta(d: Obj): CalendarMeta | null {
  const m = toMeta({ ...d, snapshot_version: d.revision })
  const agenda = str(d, 'agenda')
  return m && agenda !== undefined ? { ...m, agenda } : null
}

/** Why the calendar shown is not the latest one; empty when it is. */
export function calendarProblem({ meta, refreshError }: CalendarState): string {
  if (refreshError) return refreshError
  if (!meta?.status.startsWith(FAILED)) return ''
  const why = meta.status.slice(FAILED.length)
  return meta.fetchedAt === 0 ? `The calendar could not be fetched (${why}).` : `The last calendar refresh failed (${why}): these are the last events read.`
}

/** `onWrote` runs after a refresh that wrote the snapshot; only the latest `load` applies. */
export function createCalendar(io: Io, onChange: (s: CalendarState) => void, onWrote: () => void): CalendarController {
  let state = NO_CALENDAR
  let latest = 0
  const set = (patch: Partial<CalendarState>) => onChange((state = { ...state, ...patch }))

  /** The meta of this read's own answer, even when a later load superseded it; `null` when it failed. */
  async function readVersion(): Promise<CalendarMeta | null> {
    const mine = ++latest
    let meta: CalendarMeta | null = null
    try {
      const r = await io.read('plan.calendar.version', {})
      if (r.ok) meta = toCalendarMeta(r.data)
    } catch {
      // the last meta stays
    }
    if (meta && mine === latest) set({ meta })
    return meta
  }

  const load = async () => void (await readVersion())

  async function fetchNow(force: boolean) {
    if (state.refreshing) return
    set({ refreshing: true, refreshError: '' })
    try {
      const r = await io.post('plan.calendar.refresh', calendarRefreshInput(force))
      if (!r.ok) set({ refreshError: outcomeLine(r).text })
      else if (r.data.wrote === true) onWrote()
    } catch {
      set({ refreshError: UNREACHABLE })
    }
    await load()
    set({ refreshing: false })
  }

  return {
    state: () => state,
    load,
    open: async () => {
      const m = await readVersion()
      if (m && m.agenda !== 'none' && shouldRefresh(m, io.now())) await fetchNow(false)
    },
    refresh: () => fetchNow(true),
  }
}
