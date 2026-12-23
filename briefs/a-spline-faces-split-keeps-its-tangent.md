# Unit: a split on a spline face's boundary keeps its tangent at a dual

Row: `work/scalar/a-spline-faces-boundary-meeting-is-split-with-a-zero-tangent-at-a-dual-over-interval.md` (P1, E). Common brief: `briefs/implementer-common.md`. Branch `scalar/a-spline-faces-split-keeps-its-tangent` from `origin/main` as you find it.

**What is wrong.** The row has it, with a measured pose. An edge is split where it meets a spline face's boundary, and at `Dual<Interval>` both stored parameters carry a zero tangent whatever the model's is. Whoever asks for a derivative reads "this does not move", with no refusal.

**What to do.** The same fault was fixed for a crossing's trim side in PR 9799: read that PR's body, `curve_face::stored_beside`, and its rows first. Give this arm the same door, for both parameters, the edge's and the boundary edge's. One home: if `stored_beside` does not fit as it stands, widen it, and do not write a second reading of a tangent beside it.

## Done when

- the row's pose, through the public reading, gives `dt = −3.33` on the edge and `−0.048` on the line at `Dual<Interval>`, as `Dual<f64>` does, each checked against the closed form and not against the other scalar. The row reddens if either lift is dropped;
- a pair of parallel curves refuses typed, by the door's own refusal;
- you have looked for a third reader: every place where a parameter that a search found is *stored in a body* and reached it through `from_computed`. List them in the PR body. One that has the same fault and takes the same door in a few lines goes in this PR; any other gets a row.

No answer at `f64`, `Probe` or `Interval` may move. Your unit row stays open: I close it.

No review lane: I read this one myself. Keep the diff small enough to read.
