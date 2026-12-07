// "Ask the session to check" on an unknown outcome (ST-61, frame 02b): who gets the message, which text, or why the button is grey.
import { shownOf, type Session } from './model.ts'

export type AskCheck = { t: 'send'; session: string; text: string } | { t: 'grey'; why: string }

const ENDED = ['finished', 'not_found']

/** The session that deposited the request gets a fixed text; an unverified, unknown or ended session leaves the button grey. */
export function askCheck(c: { id: string; title: string; session: string; verified: boolean }, sessions: Session[]): AskCheck {
  if (!c.session || !c.verified) return { t: 'grey', why: 'No session is known to have run it.' }
  const s = sessions.find((x) => x.id === c.session)
  if (!s) return { t: 'grey', why: 'The session that ran it is gone.' }
  if (ENDED.includes(shownOf(s))) return { t: 'grey', why: 'The session that ran it has ended.' }
  return { t: 'send', session: s.id, text: `Your last run of ${c.title} (${c.id}) ended with an unknown outcome; check its live state and report.` }
}
