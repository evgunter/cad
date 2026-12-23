# `ux/number-fields`: typing, dragging and undoing a value

**Rows, one commit series each, in this order:**
1. `work/ux/undo-is-grey-over-a-held-placement-draft.md` (its fix serves the undo half of `a-door-refused-draft-has-three-stale-behaviours.md` too: add to that row what you closed of it)
2. `work/ux/a-press-that-lands-a-typed-number-misses-the-button-under-it.md`
3. `work/ux/editing-a-datum-says-it-changed-under-the-editor.md`
4. `work/ux/dragging-a-value-moves-it-in-fixed-steps.md`
5. `work/ux/a-placed-step-shows-float-noise.md`
6. `work/ux/creation-defaults-the-first-sweep-left-fixed.md`

All are P2 and small. They were found over two weeks in which the pane, the placement editor and the leaving rules all changed, so **drive each on today's main first**, and tell me which no longer happen instead of fixing them.

- **Undo.** The button offers Undo wherever `SessionOp::Undo` would do something. Ask the door that performs it, and don't write its condition a second time.
- **The missed press.** Trace which block moved between the press and the release, and why `hold::settle` did not take it up. The fix belongs to the hold and not to this one button. Test with the press and the release on separate frames.
- **The datum.** Read what else raises `PlacementEvent::Reloaded` for the author's own edit: undo, a rename, a variable's change.
- **The drag rate.** A default is scaled to what it is about (Ev). A drag's rate is a fixed fraction of the value, or of what the picture shows where the value is zero, and it snaps to the notation's step. Say in the PR body what 100 points does to 3 mm, 80 mm, 90° and a count, before and after. The click-or-drag threshold belongs to `clicking-a-variable-drops-the-node-being-edited` (P3): leave it unless the rate makes it moot.
- **Float noise.** The placed step's own numbers round to the notation's tick. Do not change how an authored number is shown.
- **Creation defaults.** The rule is Ev's (README, "A create gesture commits the node"): the smallest sensible value, worked out from what is read, round in the working unit. Use the measures that already exist. `ux/open-on-the-selection` is in `create.rs` at the same time: keep to the constants and what computes them.
