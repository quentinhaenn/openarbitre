import type { Obj } from './api.ts'

/** The input of `diff.summarize` for a pull request: its locator and the head the page shows. */
export const summarizeInput = (pr: string, head: string): Obj => ({ pr, head })
