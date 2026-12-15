chord-lens-cut: yes, dc7151ffdb is the frozen fix-pass head, and nothing has been pushed after it. The full per-item fix-pass report went to you just before this message; our messages crossed. It has each item, the cost table, the long mesh run (538 run, 536 pass, the 2 reds the d9 pair) and the sweep release run (all 28 reds fail identically at base).

On your note about 2·sag in the circle region: it stays, by argument, not by a row.
- A found point P is within sag + rounding of its foot F (condition 3), and F lies on the arc.
- Every point of the arc is within sag of the chord.
- So P is within 2·sag (+ rounding) of the chord's box. That triangle inequality is the whole argument, and it is in lens_region's doc.
- A tighter, one-sag bound would need P within sag of the chord itself. Conditions (1) and (2) do not give that on a curved face: P need not lie in the rim's plane, and the frustum's small-rim point is off it.
- So one sag would be unsound in principle even though no body reaches the gap. I kept the bound the argument needs; no row reds it.

The other three notes (the geom foot doors, the counter gone in favour of Pass, the cost paragraph and table) are done at dc7151ffdb as the report says. The scratch worktrees stay until you say.


-----

chord-lens-cut: noted. Nothing will be pushed after dc7151ffdb, main stays unmerged, and both worktrees stay.

(1) The in-read sagitta check is not dead code. Its gap is real, but no body read reaches it.
- The region holds the ball, not the other way round. For a circle it is the chord's box grown by 2·sag + 2·allowance per axis, so it admits points up to about 2·sag from the chord (more at its corners) whose distance to their foot exceeds sag. The in-read check removes those.
- Whether a real body puts a FOLDED point in that gap: measured, the ratio |P−F|/sag of every folded candidate over the 30 firing tests and the probes falls at ≤ 0.913 (genuine) or ≥ 5.14 (spurious, the tee probe; next 20.5). Nothing lies in (0.913, 5.14).
- The shallow frustum is the nearest family. Raising h moves |P−F| past sag at about h 0.035, but its fold read stops at about h 0.0234 (trace 7i). So the point enters the gap only after it stops reading folded, and the check never decides.
- I built no body for the gap. All I tried was the frustum's h sweep (0.0225, 0.0231, 0.024) and the families above. My inference: on a plane, (1) and (2) already confine a folded point to the lens, so a body for the gap would need a curved face whose fold read holds a little past the sagitta. The cone does not.

(2) The tie's rounding term is lens::rounding(tri) = cert::rounding_allowance(cert::coordinate_scale([A, B, P])): ROUNDING_ULPS·ε·the largest corner norm.
- It is the same factor the fold read uses to decide a tie: validate::normal_bound = rounding_allowance(coordinate_scale(tri)) × the triangle's longest side.
- Both readings are differences of the same three stored corners, rounded at their coordinate scale: |P − F| (F the carrier's point at the foot) and the sagitta, itself a difference of the chord's own carrier points.
- So the term lets (3) admit exactly the rounding at which (1) calls the triangle a tie, and no more. Without the term the tie row reds.
