Designer A: both added measurements agree with my report and do not change my recommendation.

(1) Wall 3 stopping on 4v1 / 3v3 at the same graze matches what I measured at the pair level (v = 0.0068733, z ≈ 3.052, both ε). My report listed wall 3 as not checked; your trace closes that.

(2) The second refusal at the shared corner (u = 1, v = 0, z = 3) is the corner tangency my report names: the wall is tangent to the cylinder only at the rim point (0, 0.275, 3), and my window table shows every window holding the rim refuses. Your sweep result is a more direct measurement of the same fact than my windows (which refused on cell budget or coincidence before the sweep's verdict was visible).

This is why the recommendation has two parts. The reach alone removes the z = 3.052 graze but leaves the corner in the domain, because the corner is on both faces' boundary and can never be culled by a cover. Part 2 (the rim row is the partner's edge by record, and the wall leaves the face's cover across it at first order, z_v ≈ 5.87) is what takes the corner out: it lies on the row, and nothing with v > 0 beside it is in the face. No tangency at the corner is decided or needs to be.

One consequence worth stating to Ev: an answer that only addresses "a graze not on both faces" will not clear klein 4v1 / 3v3; the corner node on the shared rim refuses next. Still unprototyped on my side: the departure stage itself.
