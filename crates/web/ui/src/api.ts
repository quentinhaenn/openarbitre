// Client of `anvil serve`: result documents (ST-03 shape) and the three kinds of route. No rule here.


export type Obj = Record<string, unknown>
export type Result<T = Obj> = { ok: true; data: T } | { ok: false; id: string; message: string; data?: Obj }

export const UNEXPECTED = 'The server answered something this page does not understand.'

/** The result document of a response body; anything else is `unexpected`. */
export function parse(text: string): Result {
  try {
    const d: unknown = JSON.parse(text)
    if (d && typeof d === 'object') {
      const o = d as Obj
      if (o.ok === true && o.data && typeof o.data === 'object') return { ok: true, data: o.data as Obj }
      const e = o.error as Obj | undefined
      if (o.ok === false && e) {
        const data = e.data && typeof e.data === 'object' ? (e.data as Obj) : undefined
        return { ok: false, id: String(e.id ?? ''), message: String(e.message ?? ''), ...(data ? { data } : {}) }
      }
    }
  } catch {
    // falls through to the unexpected answer
  }
  return { ok: false, id: 'unexpected', message: UNEXPECTED }
}

/** The server does not answer (service down), as opposed to a refusal. */
export class Unreachable extends Error {}

export const UNKNOWN_OUTCOME = 'No readable answer came back: this may have been done, or may still be finishing. Read the state before trying again.'
const UNKNOWN: Result = { ok: false, id: 'unreachable', message: UNKNOWN_OUTCOME }
/** The result of a call that left and got no answer; anything else is thrown again. */
export const unknownOutcome = (e: unknown): Result => {
  if (e instanceof Unreachable) return UNKNOWN
  throw e
}
/** The answer of a write: a lost or unreadable one is an unknown outcome (ST-214). Never for a read. */
export const sent = <T extends Result | null>(answer: Promise<T>): Promise<T | Result> =>
  answer.then((r) => (r && !r.ok && r.id === 'unexpected' ? UNKNOWN : r), unknownOutcome)
/** The page cannot say whether the write happened. */
export const isUnknown = (r: Result | null): boolean => r?.ok === false && r.id === 'unreachable'
/** How long a request may wait for its answer, in ms (ST-214 RG-23). */
export const waitOf = (url: string): number => (/\/(law\.verify|anvil\.calendar\.connect|diff\.(summarize|report))$/.test(url.split('?')[0]) ? 600_000 : 120_000)

/** The limit of a request, joined with the page's own reason to stop it. */
const until = (limit: AbortSignal, stop?: AbortSignal | null) => (stop ? AbortSignal.any([stop, limit]) : limit)

/** The window's secret (ST-85, D-9): JS memory only, never stored; a reload loses it. */
let secret: string | null = null
export const setSecret = (s: string | null) => {
  secret = s
}
export const hasSecret = () => secret !== null

/** Refusals that mean "reopen the Touch ID window" (closed, or this page lost its secret). */
export const isPresenceLost = (id: string) => id === 'presence_required' || id === 'presence_secret'
let onLost: (() => void) | null = null
/** The one place a refused pilot call asks the page to reopen the window. */
export const setOnPresenceLost = (f: (() => void) | null) => {
  onLost = f
}

/** One action the page calls: its name, its input (null when not an object), and how it is sent. */
export type Call = { action: string; input: Obj | null; route: 'read' | 'post' | 'pilot' }
let observer: ((c: Call) => void) | null = null
/** Sees each call the page sends (the UI input dump); `null` stops it. */
export const observe = (f: ((c: Call) => void) | null) => {
  observer = f
}

const objOf = (text: string | null | undefined): Obj | null => {
  if (text == null) return null
  try {
    const d: unknown = JSON.parse(text)
    return d && typeof d === 'object' && !Array.isArray(d) ? (d as Obj) : null
  } catch {
    return null
  }
}

/** The action a `/api/` URL and its init call; null for a URL that is no action (presence, terminal, changes). */
export function callOf(url: string, init?: RequestInit): Call | null {
  if (!url.startsWith('/api/')) return null
  const q = url.indexOf('?')
  const path = url.slice(5, q < 0 ? undefined : q)
  const query = q < 0 ? '' : url.slice(q + 1)
  const isPost = (init?.method ?? 'GET').toUpperCase() === 'POST'
  const pilot = isPost && path.startsWith('pilot/')
  const action = pilot ? path.slice('pilot/'.length) : path
  if (!action.includes('.') || action.includes('/')) return null
  if (pilot) return { action, input: (objOf(init?.body as string | undefined)?.input as Obj | undefined) ?? null, route: 'pilot' }
  if (isPost) return { action, input: objOf(init?.body as string | undefined), route: 'post' }
  return { action, input: objOf(new URLSearchParams(query).get('input')), route: 'read' }
}

/** Reads sent at once. Chrome opens six connections: the wait for a change and one terminal hold two, the next action needs one (RG-24). */
const READS = 3
let reading = 0
const queue: (() => void)[] = []
/** Waits for a place among the reads, within the read's own limit. */
const place = (signal: AbortSignal) =>
  reading < READS
    ? void reading++
    : new Promise<void>((go, no) => {
        queue.push(go)
        signal.addEventListener('abort', () => {
          const i = queue.indexOf(go)
          if (i >= 0) no(queue.splice(i, 1))
        })
      })
/** Gives the place to the next read. */
const leave = () => {
  const next = queue.shift()
  if (next) next()
  else reading--
}

/** Sends a request, with the window's secret when one is held. */
async function send(url: string, init: RequestInit = {}): Promise<Result> {
  const c = callOf(url, init)
  if (c) observer?.(c)
  const headers = { ...(init.headers as Record<string, string> | undefined), ...(secret ? { 'X-Anvil-Presence': secret } : {}) }
  const signal = until(AbortSignal.timeout(waitOf(url)), init.signal)
  // no-store: Chrome holds a read behind an identical one still in flight
  const answer = async () => (await fetch(url, { cache: 'no-store', ...init, headers, signal })).text()
  let text: string
  try {
    if (init.method) text = await answer()
    else {
      const turn = place(signal)
      if (turn) await turn
      text = await answer().finally(leave)
    }
  } catch {
    throw new Unreachable()
  }
  return parse(text)
}

let pilotOnly: ReadonlySet<string> = new Set()
/** The `pilot_only` actions of the loaded catalogue, which `read`/`post` send through `pilot`; `null` clears. */
export const setPilotOnly = (names: Iterable<string> | null) => {
  pilotOnly = new Set(names ?? [])
}
/** Names flagged `pilot_only` in the `actions` answer. */
export const pilotOnlyOf = (d: Obj): string[] => list(d, 'actions').flatMap((a) => (a.pilot_only === true && str(a, 'name') ? [str(a, 'name')!] : []))

/** `GET /api/<action>`; a pilot-only action goes through `pilot` instead. */
export const read = (action: string, input: Obj = {}): Promise<Result> =>
  pilotOnly.has(action)
    ? pilot(action, { input })
    : send(`/api/${action}?input=${encodeURIComponent(JSON.stringify(input))}`)

/** `POST /api/<path>`: a presence verb; a pilot-only action goes through `pilot`. The window's secret is sent when held. */
export const post = (path: string, body: Obj = {}, _secured = false, init?: { signal?: AbortSignal; headers?: Record<string, string> }): Promise<Result> =>
  pilotOnly.has(path)
    ? pilot(path, { input: body })
    : send(`/api/${path}`, { method: 'POST', body: JSON.stringify(body), signal: init?.signal, headers: { 'Content-Type': 'application/json', ...init?.headers } })

/** `POST /api/pilot/<action>`: the one way a pilot action runs from this page. */
export const pilot = async (action: string, body: Obj): Promise<Result> => {
  const r = await post(`pilot/${action}`, body, true)
  if (!r.ok && isPresenceLost(r.id)) onLost?.()
  return r
}

/** Long poll: the next generation of the store, `null` to ask again (204, or nothing changed within the limit), throws when down. */
export async function changes(since: number, stop?: AbortSignal): Promise<number | null> {
  const url = `/api/changes?since=${since}`
  const limit = AbortSignal.timeout(waitOf(url))
  let r: Response
  let text: string
  try {
    r = await fetch(url, { cache: 'no-store', signal: until(limit, stop) })
    text = await r.text()
  } catch {
    if (limit.aborted && !stop?.aborted) return null // the server holds this request while nothing changes
    throw new Unreachable()
  }
  if (r.status === 204) return null
  if (r.status !== 200) throw new Unreachable()
  const g = (parse(text) as { data?: Obj }).data?.generation
  if (typeof g !== 'number') throw new Unreachable()
  return g
}

/** `x` when it is a plain object, else an empty one. */
export const obj = (x: unknown): Obj => (x && typeof x === 'object' && !Array.isArray(x) ? (x as Obj) : {})
export const str = (o: Obj, k: string): string | undefined => (typeof o[k] === 'string' ? (o[k] as string) : undefined)
export const num = (o: Obj, k: string): number | undefined => (typeof o[k] === 'number' ? (o[k] as number) : undefined)
export const list = (o: Obj, k: string): Obj[] => (Array.isArray(o[k]) ? (o[k] as unknown[]).filter((x): x is Obj => !!x && typeof x === 'object') : [])
export const strings = (o: Obj, k: string): string[] => (Array.isArray(o[k]) ? (o[k] as unknown[]).filter((x): x is string => typeof x === 'string') : [])
