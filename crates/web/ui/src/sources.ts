// What Review says about the sources of a decision: their titles, a prepared refusal, what the report does not give (ST-235).

type Ref = { path: string; side: string; range: { start: number; end: number } }

/** `src/main.rs, lines 4 to 9`; the old side says so (R-11). */
export function sourceTitle(_e: Ref): string {
  return ''
}

/** The reason a refusal opens with when sources could not be read, within the 200 characters of a reason; empty when all were (R-6). */
export function refusalDraft(_unreadable: Ref[]): string {
  return ''
}

/** One line for the parts the report does not give; empty when it gives them all (R-10). */
export function missingLine(_d: { before: unknown; after: unknown; reason: unknown }): string {
  return ''
}
