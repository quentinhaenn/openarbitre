let installed = false
let original: Document['createElement'] | null = null
const adopted: CSSStyleSheet[] = []

/** Patches `document.createElement` so an xterm style element feeds an adopted sheet (CSP forbids inline style). */
export function adoptStyles(): void {
  if (installed) return
  installed = true
  original = document.createElement
  const create = original.bind(document)
  document.createElement = ((tag: string, o?: ElementCreationOptions) => {
    const el = create(tag, o)
    if (tag.toLowerCase() === 'style') {
      const sheet = new CSSStyleSheet()
      adopted.push(sheet)
      document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet]
      Object.defineProperty(el, 'textContent', { set: (css: string) => sheet.replaceSync(css), get: () => '' })
      const remove = el.remove.bind(el)
      el.remove = () => {
        document.adoptedStyleSheets = document.adoptedStyleSheets.filter((s) => s !== sheet)
        remove()
      }
    }
    return el
  }) as typeof document.createElement
}

/** Undoes `adoptStyles`: the original `createElement` and no adopted sheet left. */
export function restoreStyles(): void {
  if (!installed || !original) return
  document.createElement = original
  document.adoptedStyleSheets = document.adoptedStyleSheets.filter((s) => !adopted.includes(s))
  adopted.length = 0
  original = null
  installed = false
}
