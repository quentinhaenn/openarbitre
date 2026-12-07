// What is real and what is greyed. A part is real when the server catalogue offers every action it needs;
// parts whose data the API does not carry at all are listed here with the story that makes them real.
import { list, str, type Obj } from './api.ts'

/** The action names of `GET /api/actions`. */
export const catalogueOf = (d: Obj): Set<string> => new Set(list(d, 'actions').flatMap((a) => (str(a, 'name') ? [str(a, 'name')!] : [])))

/** A module of the build and whether it is on (`arbitre.module.list`). */
export type Mod = { id: string; enabled: boolean }
export const modulesOf = (d: Obj): Mod[] => list(d, 'modules').flatMap((m) => (str(m, 'id') ? [{ id: str(m, 'id')!, enabled: m.enabled === true }] : []))

/** `moduleOff`: the module of the first missing action when it is in the build and off; else the action is not built. */
export type Availability = { real: true } | { real: false; missing: string[]; moduleOff?: string }

/** Real when the catalogue offers all of `needs`; an unread catalogue (`null`) greys everything (no reason). */
export function availability(catalogue: Set<string> | null, needs: string[], modules: Mod[] | null = null): Availability {
  const missing = needs.filter((n) => !catalogue?.has(n))
  if (!missing.length) return { real: true }
  const id = missing[0].split('.')[0]
  return catalogue && modules?.some((m) => m.id === id && !m.enabled) ? { real: false, missing, moduleOff: id } : { real: false, missing }
}

/** Actions behind each control of the week view (ST-12): a server lacking one greys only that control. */
export const WEEK_NEEDS = {
  view: ['plan.week'],
  apply: ['plan.week', 'plan.week.apply'],
  blockList: ['plan.block.list'],
  blockSet: ['plan.block.set'],
  blockRemove: ['plan.block.remove'],
} as const satisfies Record<string, string[]>

/** Actions behind each control of the day proposal (ST-13): a server lacking one greys only that control. */
export const DAY_NEEDS = {
  view: ['plan.arbitrate'],
  apply: ['plan.arbitrate', 'plan.arbitrate.apply'],
  answer: ['arbitre.item.answer'],
} as const satisfies Record<string, string[]>

/** Parts without an API yet: what the frame shows, and the story that makes it real. */
export type Greyed = { title: string; what: string; story: string }
export const GREYED = {
  projects: { title: 'Projects: cards, menu counts and project home', what: 'Requests and sessions grouped by project, with counts.', story: 'ST-49 (needs a server with arbitre.project.list)' },
  prsSummary: { title: 'What it decides, rules that must hold', what: 'Each decision of the pull request with its risk and files, and the rules that must hold; a violated rule blocks the merge.', story: 'no story yet (decision summary, epic 3: decision check not available yet)' },
  prsHand: { title: 'Hand to an agent', what: 'Deposit one merge request in Needs you instead of merging yourself.', story: 'ST-57' },
  messages: { title: 'Terminal of a session', what: 'Enter the terminal of a session.', story: 'ST-51' },
  knowledge: { title: 'What the project knows, in the request panel', what: 'Notes linked to a request.', story: 'ST-55 (needs a server with arbitre.memory.search)' },
  substeps: { title: 'Sub-steps on a request', what: 'A checklist ticked by you, seen by the session that asked.', story: 'ST-56' },
  sameObject: { title: 'Also requested on the same object', what: 'Another active request on the same pull request, branch or deploy.', story: 'ST-57' },
  why: { title: 'Why it asks', what: 'The agent’s own words on a request.', story: 'ST-60 (why it asks)' },
  remind: { title: 'Remind me', what: 'Move a request down your list for an hour, an afternoon or a day.', story: 'ST-58 (needs a server with agents.gesture.defer)' },
  answerText: { title: 'Answer with text', what: 'Reply to the agent in free text.', story: 'ST-50, ST-51 (chat with a session)' },
  calendar: { title: 'Calendar', what: 'Timeline of the day with your calendar events and planned blocks.', story: 'after the V1 (calendar source)' },
  agentSettings: { title: 'Agents: models, thinking, parallel sessions', what: 'Model and thinking per role, sessions at the same time.', story: 'no story yet (model and thinking per role)' },
  cycle: { title: 'Steps by kind of code', what: 'Which steps each kind of code goes through.', story: 'no story yet (zone profiles)' },
  notifications: { title: 'Notifications', what: 'The bell, the seven kinds, mute and browser notifications.', story: 'no story yet' },
  usage: { title: 'Usage gauges', what: 'The 5-hour and 7-day usage with reset time, and the 80 % alert.', story: 'ST-43 (needs a server with agents.limits.show)' },
  contradiction: { title: 'Settle a contradiction', what: 'Keep first, keep second or both, with the statements of each side.', story: 'ST-69 A-1 (needs the memory environment rule; answer from the CLI meanwhile)' },
  files: { title: 'Instructions and skills', what: 'Edit CLAUDE.md, AGENTS.md and skills for every session.', story: 'no story yet' },
} as const satisfies Record<string, Greyed>
export type GreyedId = keyof typeof GREYED
