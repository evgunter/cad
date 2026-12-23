# `ux/foot-captions`: the captions at the picture's foot, and two small viewport rows

**Rows, one commit series each, in this order:**
1. `work/ux/a-stand-in-caption-is-drawn-over-a-failure-callout.md` with `work/ux/a-stand-in-caption-keeps-the-width-it-was-last-drawn-at.md`, as one change
2. `work/ux/a-patterns-direction-pick-does-not-show-its-direction.md`
3. `work/ux/five-doc-links-in-the-viewers-app-half-do-not-resolve.md`

**Row 1.** 9818 is merged: `crates/viewer/src/pane/captions.rs` places the caption of a space that is not the world, clear of the callouts, and draws none where no place is clear. A stand-in's caption ("showing Extrude in place of Fillet") is another caption in the same picture, so it is placed by the same code and by the same rule, unless you find a reason that it can't be. If it can go nowhere, the words must still be somewhere: check that the pane says them, and say where. Captions of both kinds and callouts must keep clear of one another. 9837 measures a callout before it is drawn; a caption is measured the same way, which also closes the width row. No caption may move under a resting pointer or jump as a value is dragged.

**Row 2.** The fix is written in the row: `marks::given` with `Gives::Direction` for a row and `Gives::Axis` for a circle, before the click and while the seat holds it. The split and mirror tools take a plane off a picked face: read whether they show what they took, and say so.

**Row 3.** The nightly's doc gate is red on more than the row lists: also `asked_corners` (`crates/viewer/src/pane/viewport.rs`), `crate::gated` (`demos/tour/src/probe.rs`), and a dead method, `Tools::waiting` without the `app` feature. Run `scripts/doc-gate.sh` over every root on your head, fix what the viewer and the tour own, and leave it green. Red links in other crates: name them to me with the row that holds each. Then say in the row whether a PR's lint job could read the viewer's app half at little cost, since these links rot because only the nightly reads them (`--skip-viewer-toolkit`): measure it, and don't change the workflow.
