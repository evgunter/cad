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
