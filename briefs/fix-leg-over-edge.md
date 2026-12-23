# Fix pass: a leg read across an edge's plane (PR 10052)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), then the PR's body and comments, then the review: `analysis/reviewer-compare/embed/PR-10052-R1.md` on the branch `analysis/reviewer-compare/embed-1222`. Read no other file there.

**Branch:** `embed/leg-over-edge`; you are its only writer now. The unit's author is pushing its merge with main to `embed/leg-over-edge-merged`: fetch it, and **merge that branch first**, before you change a line. If it is not there within twenty minutes, tell me, and read meanwhile.

**This PR is the first of a stack to land**, so what is quick goes first, and nothing here waits for a nicety.

The review found no wrong side. As adjudicated:

**Take**
- **The three mutants that survive** (the depth not lessened by `m`; the mirror's test without the reach; the turn's bound without `π`), and with them the ★ finding on the rows: every fixture is the torus (R, r + δ) under curves of (R, r). Add rows whose edge is shifted, tilted or on another major radius, with the foot solved for. The review's spiric and Villarceau sweeps are on `embed/leg-over-edge-review-c3669c`; take their fixtures, not their size. For a mutant that no row can turn red: is the term needed? The review says `π/2` would do for `π`. A term that nothing needs goes.
- ★ **`Reached.along`**: make the reach say what it measures by its type (an arc of the leg, or metres in space), so that the wrong reading does not compile.
- ★ **`offer`'s premise** (`region.rs`): "the side's sign is the edge's side of the leg's plane, which the crossing's door proved one-signed over its bracket" is not said of a leg read across an edge's plane, with a reach of up to about 1e-5 m. Work out what holds there: is the side one-signed over the reach? If it is, by which bound, and state it. If you cannot show it, that is a finding to send me at once, and not a comment to soften.
- The `Interval` lane at one station in many, against "at either scalar". `beside`'s comment on what `k` tops means. The two floors that a much worse reading still clears. The two things named `off_surface`: name them apart, and set one against the other in a row. "Or spindle sheet": the bound is to the whole spindle. The sentence on a parallel's own plane. `NoTorus` on another carrier's word. The `abs` in `stand`, and the reach computed from a rate that nothing reads. `toward`, shortened by a constant: why, or drop it. The second start check beside `Places::spread`'s. The fixtures written twice, where one home is a small change.

**Not yours**: the PR body; the row in `work/cpair` on a parallel leg by the crest, which the review showed to be a wrong answer live on main. `embed/leg-by-the-crest` takes it, built on your branch, so leave `Read`'s other arms and that row alone, and tell its lane (I give you its id) if you rename `stand` or the reach's type.

**Argued down**: the length of `on_surface.rs`.

**Then**, on the final head: what the common rules ask for `geom-brep`, `topo` and `sweep`, with `sweep`'s slow set, and `mesh` and `editor-core` in the `ci` profile (busy mode is on, so `closure` runs nothing). Re-run the review's nine mutants and give the table again. Send `LEG OVER EDGE FIXED <head>` as soon as the `ci` profiles of the three crates are green, and the slow set and the dependents after it.
