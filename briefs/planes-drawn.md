**Branch:** `ux/planes-drawn`. **Rows**, one PR, in this order:

1. `work/ux/split-and-mirror-do-not-draw-the-plane-they-take.md` (P2)
2. `work/ux/a-planes-circle-can-lie-on-an-arc-of-its-own-outline.md` (P3)
3. `work/ux/a-failure-callout-is-drawn-over-the-axes-and-the-scale-bar.md` (P3)

Start from main now. PRs 10087, 10098 and 10092 land within the hour, and touch `pane/viewport.rs`, `tools.rs` and `combine.rs`: merge main once I say that they have.

**Row 1.** A person is about to cut a body, or mirror it, and has to see where. So the plane is drawn across the body that it cuts: past the face that it was read from, and no further than the body needs.
- Draw it as the picture draws other planes (`marks`, and what a datum plane looks like), and do not make a third look. If the two that exist cannot say it, say why in the PR.
- What is drawn is what the commit will take, read by the one door that the commit reads it by: a picked face's plane, a variable's, a datum's. A plane that the picture is behind on is not drawn as if it were current.
- Before the click, a hovered face shows the plane that it would give, as a mate row's hover does. Nothing in the panes moves for it.
- A mirror's plane usually lies off the body, or touches one side of it. Look at that case, at a plane that misses the body altogether, and at a body much larger or smaller than the face.
- Drawn over a solid it must neither hide the solid nor take its clicks. Look at pictures in both themes, and with a held body lit under it.
- Sweep for the other seats that hold a plane or an axis and do not draw it. File those that are not one line more.

**Row 2.** The row says what the choice has to tell apart. Look at a gear, a plate with rounded corners, and a round face with a round hole.

**Row 3.** The fix is written in the row. Check the two that nobody drove.

This needs one full review.
