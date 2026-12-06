// What is real and what is greyed. A part is real when the server catalogue offers every action it needs;
// parts whose data the API does not carry at all are listed here with the story that makes them real.
import { list, str, type Obj } from './api.ts'

/** The action names of `GET /api/actions`. */
export const catalogueOf = (d: Obj): Set<string> => new Set(list(d, 'actions').flatMap((a) => (str(a, 'name') ? [str(a, 'name')!] : [])))

export type Availability = { real: true } | { real: false; missing: string[] }

/** Real when the catalogue offers all of `needs`; an unread catalogue (`null`) greys everything. */
export function availability(catalogue: Set<string> | null, needs: string[]): Availability {
  const missing = needs.filter((n) => !catalogue?.has(n))
  return missing.length ? { real: false, missing } : { real: true }
}

/** Parts without an API yet: what the frame shows, and the story that makes it real. */
export type Greyed = { title: string; what: string; story: string }
export const GREYED = {
  overview: { title: 'My agent and ranking by risk', what: 'The “My agent” chat, the story progress on each project card, and the projects ranked by high risk (today a project needs you now when a critical request waits).', story: 'ST-55 (my agent), ST-52 (progress), no story yet (ranking by high risk)' },
  projects: { title: 'Projects: cards, menu counts and project home', what: 'Requests and sessions grouped by project, with counts.', story: 'ST-49 (needs a server with arbitre.project.list)' },
  orchestrator: { title: 'Orchestrator of the project', what: 'What it does now, its state, and a chat to talk to it.', story: 'ST-50' },
  messages: { title: 'Message box and terminal of a session', what: 'Talk to a session, enter its terminal.', story: 'ST-50, ST-51' },
  progress: { title: 'Progress of the stories', what: 'Every story with its eight steps, what waits for you, task status and plan review.', story: 'ST-52' },
  prs: { title: 'Pull requests', what: 'Pull requests for you, what each decides, rules that must hold, checks, Merge now and Hand to an agent.', story: 'ST-53' },
  inbox: { title: 'Inbox of frictions and needs', what: 'Note a friction in one line from any screen, triage it later.', story: 'ST-54' },
  knowledge: { title: 'What the project knows, in the request panel', what: 'Notes linked to a request.', story: 'ST-55 (after ST-42)' },
  substeps: { title: 'Sub-steps on a request', what: 'A checklist ticked by you, seen by the session that asked.', story: 'ST-56' },
  sameObject: { title: 'Also requested on the same object', what: 'Another active request on the same pull request, branch or deploy.', story: 'ST-57' },
  why: { title: 'Why it asks', what: 'The agent’s own words on a request.', story: 'no story yet (a “why” field on the deposit)' },
  remind: { title: 'Remind me', what: 'Move a request down your list for an hour, an afternoon or a day.', story: 'no story yet (a small defer action)' },
  answerText: { title: 'Answer with text', what: 'Reply to the agent in free text.', story: 'ST-50, ST-51 (chat with a session)' },
  calendar: { title: 'Calendar', what: 'Day view with your calendar events and planned blocks.', story: 'after the V1 (calendar source)' },
  slipped: { title: 'Slipped from yesterday', what: 'Tasks that slipped from the day before, marked in the list.', story: 'no story yet (slipped-day logic)' },
  capacity: { title: 'Capacity of the day', what: 'Planned load against what you can do, and “Push overflow to tomorrow”.', story: 'no story yet (a capacity setting)' },
  agentSettings: { title: 'Agents: models, thinking, parallel sessions', what: 'Model and thinking per role, sessions at the same time.', story: 'no story yet (model and thinking per role)' },
  cycle: { title: 'Steps by kind of code', what: 'Which steps each kind of code goes through.', story: 'no story yet (zone profiles)' },
  notifications: { title: 'Notifications', what: 'The bell, the seven kinds, mute and browser notifications.', story: 'no story yet' },
  files: { title: 'Instructions and skills', what: 'Edit CLAUDE.md, AGENTS.md and skills for every session.', story: 'no story yet' },
} as const satisfies Record<string, Greyed>
export type GreyedId = keyof typeof GREYED
