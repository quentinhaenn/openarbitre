# Arbitrations for Quentin: ST-65

Each entry holds the reversible default taken.

## A-1 : Does turning a module on need the Touch ID window?
- **Options**: (a) yes, like every pilot action (no gate change); (b) no, a lighter gate (touches `gate.rs`, Full, frozen contract).
- **Recommendation / default**: (a). The `agents` module launches sessions; one touch is cheap and nothing in the gate changes.

## A-2 : Should `agents` (and others) be on by default?
- **Options**: (a) keep off, switch from Settings; (b) add to `DEFAULT_ON` (frozen amendment, as `plan` was).
- **Recommendation / default**: (a). Your complaint is the missing switch; the switch fixes it. (b) is one line later.

## A-3 : No frame draws Settings › Modules or the "module off" greyed state
- **Options**: (a) build from the rules in 02_specs, you correct on screen; (b) the ux-designer draws a frame first.
- **Recommendation / default**: (a), the rules are small. Say so if you want (b) before the interface tasks.

## A-4 : Turning a module off
- **Options**: (a) no confirmation, the row says "Data is kept"; (b) confirm; (c) block while sessions run.
- **Recommendation / default**: (a).

## A-5 : New action or relaxing `enable`
- **Decided in 03_archi**: new action `arbitre.module.switch` (relaxing `enable` would break CLI and MCP). Say if you prefer another route.
