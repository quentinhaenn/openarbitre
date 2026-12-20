# Colour rules

Frozen by the pilot on 2026-12-12. Values: `palette.css`. Two themes, `parchment` (light) and `forge` (dark), added to the existing four.

- **One brand colour**: the Anvil blue (`#0D1B2A` is step 900). Ochre and bronze are the material (card edges, gold logo, active menu entry on dark).
- **Colours are named by role**, everywhere in the interface: no `zinc`, `indigo`, `amber`, `rose` in components.
- **Blue means clickable**, in both themes. Gold is never a button. Gold is never text on a light background.
- **Attention (amber) and red** stay reserved for what waits for the pilot (R-UI-3). Green is success only.
- **Never colour alone**: every state has a drawn icon and a word (needs you: bell; failure: cross; success: check; idle: circle). In greyscale the three states look the same.
- **Every state is designed**: buttons (default, hover, pressed, focused, disabled), fields (default, hover, focused, disabled, error, success; icon at the end of the field for the last two).
- **Cards** have a full edge (bronze on light, gold on dark) and a tinted shadow (1 rest, 2 hover, 3 window).
- **Edges**: a frame that is the open object (dialogs, the editor) takes a full edge; lists, bands and side panels take hairlines only (C-AR-1).
- **Verdigris** (`--verdigris`) is a material, never a text colour. `--rule-under` is the lower line of an engraved rule (`--rule-engraved`).
- `parchment` is the g2 treatment, `forge` the g1 treatment; their values are in `palette.css`.
- **Greys are tinted**: warm on light, cool on dark.
- **Text is not bold.** Body text contrast at least 4.5:1.
- Active menu entry: blue tint on light, ochre on dark, with a bar.
