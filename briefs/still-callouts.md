**Branch:** `ux/still-callouts`. **Row (P0):** `work/ux/a-failure-callout-re-measures-every-frame.md`.

Ev hit this: a red egui warning ("request_discard has been called 467 frames in a row") painted over New, Open, Save and Undo while a failed hollow elbow and a tube mated to it were on screen. The row says what was tried and did not reproduce it, and gives two likely causes in the code.

- Rebuild Ev's case first: a hollow elbow whose major radius equals its minor radius (it fails), with a straight hollow tube placed into the elbow's space and mated to an edge of it. Then vary: a callout near each screen edge, two callouts that push each other, and more callouts than fit (the overflow line).
- The end state is a property, not a patch: **a still frame takes one pass.** The callouts re-measure once per change of what is shown (the words, the anchor, the viewport), never because last frame's size disagrees with this one's. Prefer a layout whose size does not depend on where it was placed, over a cap on the number of discards.
- Prove it over the class: a test that drives every arrangement above and asserts no discard on a still frame, in the shape of `hold.rs`'s `reviewer_no_discard_repeats_on_a_still_frame`. Sweep the viewer's other `request_discard` callers for the same loop.
- The elbow's own failure is a kernel defect filed elsewhere. Do not fix it.
