export const THEMES = [
  { id: 'g3', label: 'Lamp-lit desk', bg: '#0D1B2A', accent: '#D4AF6A' },
  { id: 'g1', label: 'Night forge', bg: '#0D1B2A', accent: '#97BBE3' },
  { id: 'g2', label: 'Day ledger', bg: '#FAF8F4', accent: '#24476C' },
  { id: 'light', label: 'Light', bg: '#ffffff', accent: '#4f46e5' },
  { id: 'tokyo', label: 'Tokyo Night', bg: '#1a1b26', accent: '#7aa2f7' },
  { id: 'dracula', label: 'Dracula', bg: '#282a36', accent: '#bd93f9' },
  { id: 'solarized', label: 'Solarized', bg: '#fdf6e3', accent: '#268bd2' },
] as const

type Store = Pick<Storage, 'getItem' | 'setItem'>
type Root = { dataset: Record<string, string | undefined> }
type Key = 'theme'
const CHOICES: Record<Key, readonly { id: string }[]> = { theme: THEMES }

export function safeStore(): Store | undefined {
  try {
    return localStorage
  } catch {
    return undefined
  }
}

/** The stored id, or the first choice when nothing valid is stored (or the storage is unreadable). */
export function pref(store: Store | undefined, key: Key): string {
  const ok = CHOICES[key].map((c) => c.id)
  try {
    const v = store?.getItem(key)
    if (v && ok.includes(v)) return v
  } catch {
    /* storage refused: default */
  }
  return ok[0]
}

/** Sets the attribute and remembers it; an unknown id is ignored. */
export function setPref(key: Key, id: string, root: Root = document.documentElement, store: Store | undefined = safeStore()) {
  if (!CHOICES[key]?.some((c) => c.id === id)) return
  root.dataset[key] = id
  try {
    store?.setItem(key, id)
  } catch {
    /* kept for this visit only */
  }
}

/** Run once at startup, before the first render. */
export function applyPrefs(root: Root = document.documentElement, store: Store | undefined = safeStore()) {
  root.dataset.theme = pref(store, 'theme')
}
