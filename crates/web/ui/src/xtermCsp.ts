// xterm.js writes its CSS into `<style>` elements, which the page's CSP (`default-src 'self'`) blocks.
// A constructable stylesheet is not blocked: every `<style>` created from here on gets a `textContent`
// that feeds one. Why, and the alternative (a looser `style-src`): docs/decisions/ST-51-terminals.md.

let installed = false

export function adoptStyles(): void {
  if (installed) return
  installed = true
  const create = document.createElement.bind(document)
  document.createElement = ((tag: string, o?: ElementCreationOptions) => {
    const el = create(tag, o)
    if (tag.toLowerCase() === 'style') {
      const sheet = new CSSStyleSheet()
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
