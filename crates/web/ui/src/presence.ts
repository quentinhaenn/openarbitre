// The Touch ID window: reading `GET /api/presence`, the chip text, and the WebAuthn glue.
// The proof is checked by the server (ST-36); this file only asks the browser for it.
import { list, num, post, read, setSecret, str, type Obj, type Result } from './api.ts'

export type Presence = {
  open: boolean
  remainingS: number
  reason?: string
  minutes: number
  authenticators: { id: string; label: string }[]
  /** The served store is a sandbox: the window opens without Touch ID (ST-167). */
  sandbox: boolean
  /** The served store is a copy: it only reads; what taking it over would do (.ctdd/stories/ST-243/step-0.md R-4). */
  copy?: { path: string; sessions: number; approvals: number }
}

export function toPresence(d: Obj): Presence | null {
  if (!Array.isArray(d.authenticators)) return null
  const adopt = (d.adopt ?? {}) as Obj
  return {
    copy: d.copy === true ? { path: str(adopt, 'path') ?? '', sessions: num(adopt, 'sessions') ?? 0, approvals: num(adopt, 'approvals') ?? 0 } : undefined,
    open: d.open === true,
    remainingS: Math.max(0, num(d, 'remaining_s') ?? 0),
    reason: str(d, 'reason_closed') || undefined,
    minutes: num(d, 'minutes') ?? 15,
    sandbox: d.sandbox === true,
    authenticators: list(d, 'authenticators').flatMap((a) => (str(a, 'id') ? [{ id: str(a, 'id')!, label: str(a, 'label') ?? '' }] : [])),
  }
}

const WHY: Record<string, string> = {
  expired: 'its time ran out',
  screen_locked: 'the screen was locked',
  lock_unreadable: 'the lock state cannot be read',
  closed: 'you closed it',
}

/** The chip text: time left when open, why it closed otherwise. */
/** What is left of an open window: "42 s", "14 min". */
export const timeLeft = (p: Presence): string => (p.remainingS < 60 ? `${p.remainingS} s` : `${Math.ceil(p.remainingS / 60)} min`)

export function chipText(p: Presence): string {
  if (p.open) return `Touch ID window · ${timeLeft(p)}`
  const why = p.reason && WHY[p.reason]
  return why ? `Touch ID window closed: ${why}` : 'Touch ID window closed'
}

/** Proofs only work at http://localhost:<port> (the WebAuthn origin); the sentence otherwise. */
export function originNote(origin: string): string | null {
  if (origin.startsWith('http://localhost:')) return null
  const port = origin.split(':').pop() ?? ''
  return `Proofs only work at http://localhost:${/^\d+$/.test(port) ? port : '8406'}: open the interface there.`
}

const b64 = (buf: ArrayBuffer) => btoa(String.fromCharCode(...new Uint8Array(buf))).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
const unb64 = (t: string) => {
  const s = t.replace(/-/g, '+').replace(/_/g, '/')
  return Uint8Array.from(atob(s + '='.repeat((4 - (s.length % 4)) % 4)), (c) => c.charCodeAt(0))
}

/** A challenge for `purpose`, then the browser's assertion over it; the proof object or a sentence. */
export async function touchId(ask: Obj): Promise<{ ok: true; proof: Obj } | { ok: false; text: string }> {
  const ch = await post('presence/challenge', ask)
  if (!ch.ok) return { ok: false, text: ch.message }
  const challenge = str(ch.data, 'challenge')
  if (!challenge) return { ok: false, text: 'The server sent no challenge.' }
  try {
    const allow = (Array.isArray(ch.data.credentials) ? (ch.data.credentials as string[]) : []).map((id) => ({ type: 'public-key' as const, id: unb64(id) }))
    const c = (await navigator.credentials.get({
      signal: AbortSignal.timeout(65_000), // `timeout` below is only a hint to the browser (ST-214 RG-23)
      publicKey: { challenge: unb64(challenge), rpId: 'localhost', userVerification: 'required', allowCredentials: allow, timeout: 60000 },
    })) as PublicKeyCredential
    const r = c.response as AuthenticatorAssertionResponse
    return {
      ok: true,
      proof: { credential_id: b64(c.rawId), client_data_json: b64(r.clientDataJSON), authenticator_data: b64(r.authenticatorData), signature: b64(r.signature) },
    }
  } catch (e) {
    return { ok: false, text: `Touch ID did not complete: ${e instanceof Error ? e.message : 'the browser refused'}` }
  }
}

/** A refusal a fresh click can fix: the browser wants user activation, or the touch was cancelled or timed out. */
export const needsFreshClick = (text: string): boolean => /NotAllowed|user activation|not allowed/i.test(text)

export async function openWindow(sandbox = false): Promise<Result> {
  if (sandbox) {
    const r = await post('presence/open-simulated')
    if (r.ok) setSecret(str(r.data, 'secret') ?? null)
    return r
  }
  const p = await touchId({ purpose: 'open' })
  if (!p.ok) return { ok: false, id: 'touch_id', message: p.text }
  const r = await post('presence/open', { proof: p.proof })
  if (r.ok) setSecret(str(r.data, 'secret') ?? null)
  return r
}

export async function closeWindow(): Promise<Result> {
  setSecret(null)
  return post('presence/close')
}

export async function enrol(): Promise<Result> {
  const ch = await post('presence/challenge', { purpose: 'enrol' }, true)
  if (!ch.ok) return ch
  try {
    const c = (await navigator.credentials.create({
      signal: AbortSignal.timeout(65_000),
      publicKey: {
        challenge: unb64(str(ch.data, 'challenge') ?? ''),
        rp: { name: 'anvil', id: 'localhost' },
        user: { id: crypto.getRandomValues(new Uint8Array(16)), name: 'pilot', displayName: 'pilot' },
        pubKeyCredParams: [{ type: 'public-key', alg: -7 }],
        authenticatorSelection: { authenticatorAttachment: 'platform', userVerification: 'required' },
        attestation: 'none',
        timeout: 60000,
      },
    })) as PublicKeyCredential
    const r = c.response as AuthenticatorAttestationResponse
    return post('presence/enrol', {
      credential_id: b64(c.rawId),
      client_data_json: b64(r.clientDataJSON),
      authenticator_data: b64(r.getAuthenticatorData()),
      spki: b64(r.getPublicKey()!),
      alg: r.getPublicKeyAlgorithm(),
      label: '',
    }, true)
  } catch (e) {
    return { ok: false, id: 'enrol', message: `Enrolment did not complete: ${e instanceof Error ? e.message : 'the browser refused'}` }
  }
}

export const removeAuthenticator = (id: string) => post('presence/remove', { id }, true)
export const readPresence = () => read('presence').then((r) => (r.ok ? toPresence(r.data) : null))
