// Client of `arbitre serve`: result documents (ST-03 shape) and the three kinds of route. No rule here.

export type Obj = Record<string, unknown>
export type Result<T = Obj> = { ok: true; data: T } | { ok: false; id: string; message: string }

export const UNEXPECTED = 'The server answered something this page does not understand.'

/** The result document of a response body; anything else is `unexpected`. */
export function parse(text: string): Result {
  try {
    const d: unknown = JSON.parse(text)
    if (d && typeof d === 'object') {
      const o = d as Obj
      if (o.ok === true && o.data && typeof o.data === 'object') return { ok: true, data: o.data as Obj }
      const e = o.error as Obj | undefined
      if (o.ok === false && e) return { ok: false, id: String(e.id ?? ''), message: String(e.message ?? '') }
    }
  } catch {
    // falls through to the unexpected answer
  }
  return { ok: false, id: 'unexpected', message: UNEXPECTED }
}

/** The server does not answer (service down), as opposed to a refusal. */
export class Unreachable extends Error {}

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

async function send(url: string, init?: RequestInit): Promise<Result> {
  let text: string
  try {
    text = await (await fetch(url, init)).text()
  } catch {
    throw new Unreachable()
  }
  return parse(text)
}

export const read = (action: string, input: Obj = {}) =>
  send(`/api/${action}?input=${encodeURIComponent(JSON.stringify(input))}`)

/** `POST /api/<path>`: a presence verb; `secured` sends the window's secret (pilot, enrol, remove). */
export const post = (path: string, body: Obj = {}, secured = false) =>
  send(`/api/${path}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', ...(secured && secret ? { 'X-Arbitre-Presence': secret } : {}) },
    body: JSON.stringify(body),
  })

/** `POST /api/pilot/<action>`: the one way a pilot action runs from this page. */
export const pilot = async (action: string, body: Obj) => {
  const r = await post(`pilot/${action}`, body, true)
  if (!r.ok && isPresenceLost(r.id)) onLost?.()
  return r
}

/** Long poll: the next generation of the store, `null` on 204 (ask again), throws when down. */
export async function changes(since: number): Promise<number | null> {
  let r: Response
  try {
    r = await fetch(`/api/changes?since=${since}`)
  } catch {
    throw new Unreachable()
  }
  if (r.status === 204) return null
  if (r.status !== 200) throw new Unreachable()
  const g = (parse(await r.text()) as { data?: Obj }).data?.generation
  if (typeof g !== 'number') throw new Unreachable()
  return g
}

export const str = (o: Obj, k: string): string | undefined => (typeof o[k] === 'string' ? (o[k] as string) : undefined)
export const num = (o: Obj, k: string): number | undefined => (typeof o[k] === 'number' ? (o[k] as number) : undefined)
export const list = (o: Obj, k: string): Obj[] => (Array.isArray(o[k]) ? (o[k] as unknown[]).filter((x): x is Obj => !!x && typeof x === 'object') : [])
export const strings = (o: Obj, k: string): string[] => (Array.isArray(o[k]) ? (o[k] as unknown[]).filter((x): x is string => typeof x === 'string') : [])
