// Settings > Environments: the rows and numbers of the page (ST-84). No I/O here.
import { list, num, str, strings, type Obj } from './api.ts'
import { ENVIRONMENTS } from './prs.ts'

export type EnvRow = { environment: string; account?: string; calendars: string[]; connected: boolean; implicit?: true }

/** `arbitre.environment.show`: always one row per environment, an absent one reading as not connected. */
export const toEnvironments = (d: Obj): EnvRow[] =>
  ENVIRONMENTS.map((environment) => {
    const o = list(d, 'environments').find((r) => str(r, 'environment') === environment)
    const account = o && str(o, 'account')
    return { environment, ...(account ? { account } : {}), calendars: o ? strings(o, 'calendars') : [], connected: o?.connected === true, ...(o?.implicit === true ? { implicit: true as const } : {}) }
  })

export type Google = { state: 'none' | 'running' | 'done' | 'failed'; environment?: string; url?: string; account?: string; refusal?: string; reason?: string; at?: number }

/** `arbitre.calendar.connection`. The link is kept only if it is a Google page. */
export function toGoogle(d: Obj): Google | null {
  const state = str(d, 'state')
  if (!(state === 'none' || state === 'running' || state === 'done' || state === 'failed')) return null
  const url = str(d, 'url')
  return { state, environment: str(d, 'environment'), url: url?.startsWith('https://accounts.google.com/') ? url : undefined, account: str(d, 'account'), refusal: str(d, 'refusal'), reason: str(d, 'reason'), at: num(d, 'at') }
}

/** The environment of a connect still running, to poll again (on a page load too). */
export const resumeEnv = (g: Google | null): string | null => (g?.state === 'running' && g.environment ? g.environment : null)

/** A result is said once: `at` newer than the last one said; without `at`, only on the poll that saw it. */
export function shouldReport(g: Google, lastAt?: number, onPoll = false): boolean {
  if (g.state !== 'done' && g.state !== 'failed') return false
  if (g.at === undefined) return onPoll
  return lastAt === undefined || g.at > lastAt
}

/** Connect Google is off without the action, and while one connect runs. */
export const canConnect = (hasAction: boolean, g: Google | null) => hasAction && g?.state !== 'running'

/** The calendar ids to show: the stored ones, else `primary` once an account is bound. */
export const shownCalendars = (r: EnvRow) => (r.calendars.length ? r.calendars : r.account ? ['primary'] : [])

/** Hours typed (0.25 steps, up to 24) to minutes; `null` when invalid. 0 is for `personal` only: `employer` needs a day. */
export function hoursToMinutes(text: string, environment: string): number | null {
  const t = text.trim().replace(',', '.')
  if (!/^\d+(\.\d+)?$/.test(t)) return null
  const q = Number(t) * 4
  if (!Number.isInteger(q) || q > 96 || (q === 0 && environment !== 'personal')) return null
  return q * 15
}

export const minutesToHours = (m: number) => String(m / 60)

/** "12 h" for the day total of both environments. */
export const totalText = (a: number, b: number) => `${minutesToHours(a + b)} h`

// ---- ST-176 skeleton ----
export type Binding = { state: 'unbound' | 'bound' | 'stale'; label: string; connect: boolean; disconnect: boolean }
/** GitHub of one environment: `connect` only while unbound and no connect runs. */
export const githubBinding = (login: string | undefined, running: boolean): Binding =>
  login ? { state: 'bound', label: `Signed in as ${login}.`, connect: false, disconnect: false } : { state: 'unbound', label: 'Not connected.', connect: !running, disconnect: false }
/** Google of one environment: bound = an account connected on this device; an account without a token here is `stale`. */
export const googleBinding = (row: EnvRow, running: boolean): Binding => {
  if (!row.account) return { state: 'unbound', label: 'Not connected.', connect: !running, disconnect: false }
  if (row.connected) return { state: 'bound', label: `${row.account}.`, connect: false, disconnect: true }
  const label = row.implicit ? `${row.account}, bound to ${row.environment} by default, not connected on this device.` : `${row.account}, not connected on this device.`
  return { state: 'stale', label, connect: !running, disconnect: true }
}
