// A skeleton that waits too long becomes an error with a retry (the read hung or failed).
export const LOAD_TIMEOUT_MS = 20_000

/** `stalled` once a read has waited `LOAD_TIMEOUT_MS` or more. */
export const loadPhase = (waitedMs: number): 'loading' | 'stalled' => (waitedMs >= LOAD_TIMEOUT_MS ? 'stalled' : 'loading')
