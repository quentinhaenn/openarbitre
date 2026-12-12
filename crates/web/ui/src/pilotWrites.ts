/** Pilot actions the page sends as `POST /api/pilot/<action>` with the input in the body; sorted. */
export const PILOT_WRITES: readonly string[] = [
  'agents.chantier.decide',
  'agents.orchestrator.thread',
  'agents.role.set',
  'agents.role.unset',
  'agents.session.send',
  'agents.settings.exec-limit',
  'agents.settings.get',
  'agents.settings.session-limit',
  'agents.settings.set',
  'agents.settings.tier',
  'agents.setup.mark',
  'agents.trust.set',
  'arbitre.calendar.connect',
  'arbitre.calendar.disconnect',
  'arbitre.memory.project.set',
  'arbitre.module.switch',
  'arbitre.settings.set',
  'diff.review',
  'plan.blocks.apply',
  'prs.account.set',
  'prs.merge',
]

export const isPilotWrite = (action: string) => PILOT_WRITES.includes(action)
