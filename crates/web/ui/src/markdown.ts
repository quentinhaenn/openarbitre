// Markdown as data blocks (ST-173, R-UI-8). Skeleton: the coder fills it in.
export type Block = { t: 'h'; level: number; text: string } | { t: 'p'; text: string } | { t: 'ul'; items: string[] } | { t: 'ol'; items: string[] } | { t: 'code'; text: string }
/** Blocks of a markdown text; every text is plain (never HTML). */
export const mdBlocks = (_text: string): Block[] => { throw new Error('todo') }
