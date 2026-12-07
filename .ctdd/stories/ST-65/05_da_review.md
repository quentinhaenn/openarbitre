# Devil's advocate: ST-65

Verdict: **PASS, findings folded.**

- **F-1 (blocking, folded)** "Just make `enable` pilot-only" removes it from the CLI and MCP (`pilot_only` is GUI-only, check 7). Decision: a new action (03_archi).
- **F-2 (folded)** A link that flips the switch by itself lets a stray click change what runs. RG-ST65-2.3: the link only opens Settings.
- **F-3 (folded)** An optimistic switch would show "on" while the window was closed. AC-1.2: shown after the server confirms.
- **F-4 (open, A-1)** The pilot route needs the Touch ID window, so a first turn-on asks for a touch. Safe default (the `agents` module launches sessions); relaxing it means touching the gate (Full, frozen). Kept.
- **F-5 (open, A-4)** Turning `agents` off while sessions run: data kept, actions leave the catalogue, sessions keep running. Default: the row says so, no block.
- **F-6** The CLI flips while the page is open: the page re-reads `module.list` on open and after each switch, and `changed` is reported. Accepted.
- **F-7** A session cannot use the pilot route: presence and proof are the pilot's, and `Author::UiUser` is set by the gate only.
- **F-8** "Module off" vs "not built" relies on the module being in `module.list`; an old server without `switch` shows the row disabled, in words (RG-ST65-2.4).
