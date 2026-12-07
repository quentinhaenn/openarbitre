// Count badge split (ST-77): red for what to look at now (critical), grey for the rest. The server states "critical"; no finer level is read yet.
export function levelSplit(critical: number, total: number) {
  const urgent = Math.max(0, Math.min(critical, total))
  const rest = Math.max(0, total - urgent)
  const label = `${urgent ? `${urgent} to look at now (critical), ` : ''}${rest} other${rest === 1 ? '' : 's'}`
  return { urgent, rest, label }
}
