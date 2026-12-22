// The words of a `.law` file (ST-205 LW-01 to LW-04, LW-100): colouring and rule blocks only. The compiler decides; its lexer is crates/ctdd/src/lex.rs.
export type Cls = 'comment' | 'keyword' | 'invalid' | 'title' | 'id' | 'value' | 'builtin' | 'term' | 'literal' | 'operator'
export type Token = { from: number; to: number; cls: Cls }
/** A rule of the text; lines are 1-based and inclusive. */
export type Rule = { id: string; title: string; start: number; end: number; twice: boolean }

/** The compiler's keywords, without the backslash (kept equal by lawKeywords.test.ts). */
export const KEYWORDS: readonly string[] = []

/** Tokens of one line, UTF-16 offsets; every non-space character is covered once. */
export const lexLine = (_line: string): Token[] => { throw new Error('ST-205 T-2') }

/** The line cut for display: tokens and the spaces between them, in order; `text` is made safe to show. */
export const segments = (_line: string): { text: string; cls: Cls | null }[] => { throw new Error('ST-205 T-2') }

/** Control and direction characters written out, as `⟨U+202E⟩`; tabs stay. */
export const shown = (_s: string): string => { throw new Error('ST-205 T-2') }

/** Lines of a law as the compiler counts them: no line after a final newline, no trailing `\r`. */
export const linesOf = (_law: string): string[] => { throw new Error('ST-205 T-2') }

export const rulesOf = (_lines: string[]): Rule[] => { throw new Error('ST-205 T-2') }
