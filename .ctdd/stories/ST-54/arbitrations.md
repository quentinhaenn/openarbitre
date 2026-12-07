# ST-54 arbitrations

## A-1: the module is off by default

`inbox` is a toggleable module. A module is on by default only if listed in `DEFAULT_ON` (`crates/core/src/module.rs`), a Full zone file: changing it forces the full cycle.

- (a) Keep it off; the Inbox screen shows an "Enable the inbox" button (calls `arbitre.module.enable`) and the CLI says `arbitre module enable inbox`. No core change. **Recommended** for this story.
- (b) Add `inbox` to `DEFAULT_ON`: zero-step first use, but a one-line core change with its own full-cycle story (and an amendment note, like plan's "first-use comfort").

## A-2: what "triage to story" does

- (a) Record the decision only (`status = story`). **Done here.**
- (b) Also create a plan item or a story sheet. Needs a cross-module write (`apply_items`) or a repo file; a separate story.

## A-3: screenshot of the screen (frame 08)

The frame shows a checkbox "Attach a screenshot of this screen". Capturing the screen from the page (`getDisplayMedia`) and keeping it as a local file needs a new web route that writes to disk (permissions, location, cleanup): its own story.

- (a) Keep the optional local file path (done here): the screenshot stays a local file, only its path is stored. **Recommended for now.**
- (b) Add the capture and a write route in a follow-up story.
