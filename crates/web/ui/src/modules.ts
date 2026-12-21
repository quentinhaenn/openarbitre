// Settings › Modules: rows and what a switch answer says (ST-65). No I/O here.
import { list, str, type Result } from './api.ts'

const DESCRIPTION: Record<string, string> = {
  agents: 'Sessions, requests waiting for you and the story cycle.',
  plan: 'Your day and week: items, blocks and the order of your list.',
  diff: 'What a change decides, read from a diff.',
  calendar: 'Calendar events read into your plan.',
}
export const describe = (id: string) => DESCRIPTION[id] ?? 'No description'
export const label = (id: string) => id.charAt(0).toUpperCase() + id.slice(1)

/** What a row says after a switch: "Data is kept" on a turn-off, problems found on a turn-on, the refusal text otherwise. */
export function note(r: Result | null): string[] {
  if (!r) return []
  if (!r.ok) return [r.message || r.id]
  if (r.data.enabled === false) return ['Data is kept.']
  return list(r.data, 'problems').map((p) => `${str(p, 'problem') ?? '?'}: ${str(p, 'message') ?? ''}`)
}

/** The sentence of a screen greyed because its module is off. */
/** The tail of the line for a part the service does not serve; nothing is claimed while the answer is pending. */
export const unofferedTail = (conn: 'loading' | 'live' | 'down') => conn === 'loading' ? 'checking what the local service offers…' : conn === 'down' ? 'the local service is not answering.' : 'the local service does not offer this yet.'

export const offSentence = (id: string) => `This needs the ${label(id)} module, which is off.`
