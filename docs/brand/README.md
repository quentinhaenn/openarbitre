# Anvil brand assets

| File | Use |
|---|---|
| `anvil-mark.svg` | Flat mark, navy. Main product mark (README, sidebar, docs). |
| `anvil-mark-gold.svg` | Same paths, gold. Use on navy backgrounds. |
| `anvil-wordmark.svg` | "ANVIL", traced from the banner. Sidebar, About screen. |
| `anvil-banner.jpg` | Emblem banner, 1600 × 900, parchment. Headers and covers on light, not icons. |
| `anvil-banner-dark.jpg` | Same, navy. Headers and covers on dark. Both are copied to the UI for About. |

Web UI copies (`crates/web/ui/public/`): favicons, apple-touch-icon and
`manifest.webmanifest` come from the navy/gold badge set; `anvil-mark.svg` is
the sidebar mark; it and `anvil-wordmark.svg` are drawn with a CSS mask in the
theme logo colour. `anvil-emblem.png` (transparent, 640 px) is the full emblem
(empty Cockpit, About).

## Palette

| Name | Hex |
|---|---|
| Navy | `#0D1B2A` |
| Parchment | `#FAF7F0` |
| Gold | `#D4AF6A` |
| Bronze | `#8C6D3F` |
| Patina | `#4A7068` |

Contrast: gold on parchment is about 2.2:1. Never use gold for text, on any background.

## Regenerate the banner

```sh
sips -Z 1600 -s format jpeg -s formatOptions 82 SOURCE.jpeg --out docs/brand/anvil-banner.jpg
```

Colour rules and theme values: [`palette.md`](palette.md), [`palette.css`](palette.css). They replace the raw palette above where they differ.
