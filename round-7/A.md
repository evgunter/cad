# Corner fork, round 7, designer A

## For Ev

**I have now traced both stray values. Neither needs the mint, and neither needs a slack.** Each is the build applying an agreed rule incompletely.

**The notched half donut.** `3.33e-16` is a halving midpoint (measured).
- The torus face's window on `v` is `[-1.5707963267949066, 1.5707963267949072]`, four ulps lopsided. Its first halving lands at `3·2⁻⁵³`.
- No corner cut applies to that cell, and every later halving keeps that low side. About 13,850 cut events in the run share it.
- I made the walk cut, before it halves, at a stored line strictly inside the cell's middle half (the line `v = 0`). Measured with that change:
  - The body's `f64` legs all embed at ε 1e-12 and 2e-13, in 6.8 s, where the lane's branch refuses `Budget` after 149 s.
  - At the default ε, the 8 tests of `a_reflex_corner_on_a_cells_side` give identical results and identical time (39 s) with and without the cut.

**The coaxial seam.** `7.0e-17` is not a cell side, and not a second copy of the seam line (measured).
- It is the face's extent: the extent's high `u` end is the exact point `6.997664042571641e-17`.
- The cover reads the covering edges' spans, which end at the joint's enclosure `[0, 2.78e-17]`.
- So the face's extent reads the corner at one value and its edges read it at another. This is round 4's finding about the extent's end again, on the path that bounds the presented rectangle (`within`, by the sheet's copy).
- Round 5's agreed rule fixes it: the extent's end at a corner is the joint's one enclosure, for every row.
- **Unconfirmed:** whether the joint's enclosure takes in `7e-17` (which row stores it, and at which vertex). Separately, the cut on lines also makes this body build at 2e-13. That is the cells moving away from the corner, not a fix, so I do not count it.

1. **What moved me, and is each argument answered?**
   - **B's point stands, and I withdraw "the mint blocks".**
     - The mint does not touch the notched donut.
     - The coaxial seam's value is the extent reading a row's end where the edges read the joint, which round 5 already covers.
     - "One value per line at rest" stays a P3 row.
   - **My point against keeping a slack stands, but weakly.** Both slacks already stand on main, so keeping them adds no exception; it leaves two in place. Now that both sites have a fix under the agreed rules, there is no reason to keep them as the landing.
2. **Cutting on lines.**
   - **It closes the donut.** The midpoint is confirmed, and a turn-moved bound is ruled out: there is no turn in it.
   - **What it costs:** nothing measured. It decides only where the walk cuts, not any verdict, so it is no new reading.
   - **Not measured:** the rest of the suite. That needs the lane.
   - **Scope:** this is my prototype. It runs only on a split that has no corner cut or shared cut, and only for a line stored as an exact point.
3. **The coaxial seam.**
   - **Keeping `inward`** is a concession main already makes, so it would not be new to this unit. But "Float rounding" does not permit it; it is a residue.
   - **The third way:** apply round 5's extent rule on the sheet's path, so the extent's end at that corner is the joint's one enclosure. That keeps no slack and does not block on the mint.
4. **Recommendation**, which I believe B can join because it keeps B's no-new-refusal goal:
   - **Lands now:**
     - The bullet, unchanged.
     - The walk cuts at a stored line in the cell before halving.
     - Round 5's extent rule, applied to the face's extent wherever it bounds a presented rectangle.
     - Both slacks come out.
   - **Fallback:** if either fix fails the lane's full suite, that site keeps main's slack for now. B's paragraph then goes into PR 9588's body, naming the site and the row that removes it.
   - **Refuses:** nothing that I measured. The pinned `Interval` refusals that now embed are pins to update; the lane's branch shows this already, at the default ε as well.
   - **Rows:**
     - one value per line at rest (P3);
     - the periodic window (P2), unchanged.
   - **Where we may still differ (one sentence):** I would land the two fixes and fall back to a named slack only where the suite forces it, while B lands the slacks first and removes them by row.

## For the orchestrator

- **Run on:** the read-only worktree of `oneround/corner-readings-wip` @ `069093baf`, at `/tmp/claude-0/s/088005245139/scratchpad/wt`, built into my own target. Nothing pushed. Probes are unpushed, env-gated, and print only, apart from one opt-in experiment:
  - `CAD_P_R7`: logs `cut_at`'s cell, its corner cut, its shared cut, and the value it returns, wherever a side is within 1e-13 of a whole turn.
  - `CAD_P_R7`: also logs the presented rectangle after `within`, with `sheet`.
  - `CAD_P_R7CUT`, the experiment: a fallback in `cut_at` before the midpoint, `injective::line_cut`. It takes the stored point line of the split's axis nearest the middle, strictly inside the middle half of the cell.
- **Facts:**
  - **Notched, face 4v1:** a V split of `[-1.5707963267949066, 1.5707963267949072]` with corner cut None and shared cut None returns `3.3306690738754696e-16`.
  - **Coaxial:** `R7WITHIN xy=((-1.709e-4, 6.997664042571641e-17), …) cell=((-1.709e-4, 3.797e-15), …)`, with the sheet a `Copy(Span{lo −1.5707963267948966, hi 6.997664042571641e-17 Com})`, and another copy with lo `-0.7000000000000001`.
  - The `R6C` ranges end at `[0, 2.78e-17]` and `2.78e-17`.
- **Runs:**

  | Run | Result |
  | --- | --- |
  | Notched T−P, 1e-12, base | `Budget` after 149 s (earlier run) |
  | Notched T−P, 1e-12, cut on | every `f64` leg embeds, 6.8 s |
  | Notched T−P, 2e-13, cut on | every `f64` leg embeds |
  | Coaxial seam, 2e-13, cut on | every `f64` leg embeds |
  | All 8 tests of `a_reflex_corner_on_a_cells_side`, default ε | the same 6 pass and 2 fail, base and cut alike, 39 s each |

  - Where a run is listed as `f64` legs embedding, the test then stops at an `Interval` pin that now embeds, `T − P as built`. That pin already fails the same way on the base at the default ε.
  - At the default ε, the 2 that fail, base and cut alike, are `the_notched_half_donut_is_embedded_at_f64` and `the_bar_on_the_meridian_plane_at_interval`.
- **For the lane:**
  1. Run the full suite with a cut on lines.
  2. Find which `extent_of` row stores the end at `7e-17` (face 3v1 or 5v5, `u`), and whether `image_ends` for that joint takes it in. If it does not, the joint's enclosure is missing an image. That is still round 5's to fix, not the mint's.
