// The page's reading of the PR snapshot (ST-182; `.ctdd/stories/ST-182/`): only `open` and `refresh` fetch.
import type { Obj, Result } from './api.ts'
import type { PrList } from './prs.ts'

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

export const EMPTY: Snapshot = { list: null, meta: null, old: false, error: '', refreshError: '', refreshing: false }

export const listInput = (environment: string): Obj => ({ environment })

export const refreshInput = (environment: string, force = false): Obj => ({ environment, ...(force ? { force: 'yes' } : {}) })

/** `fetched_at`, `snapshot_version` and `status` of a `prs.list` or `prs.version` answer; `null` without them. */
export function toMeta(_d: Obj): Meta | null {
  throw new Error('ST-182')
}

/** The stored snapshot is not the one already read (a failed fetch moves only the status). */
export function moved(_last: Meta | null, _next: Meta): boolean {
  throw new Error('ST-182')
}

export function shouldRefresh(_m: Meta, _now: number): boolean {
  throw new Error('ST-182')
}

/** How old the rows are, in words (AC-5). */
export function snapshotLabel(_m: Meta, _now: number): string {
  throw new Error('ST-182')
}

/** One environment's reading; `onChange` gets every new state. Only the latest `load` applies. */
export function createSnapshot(_environment: string, _io: Io, _onChange: (s: Snapshot) => void): Controller {
  throw new Error('ST-182')
}
