Status and the two plans you asked for before building.

Running now:
- (1) the dense sweep at tubes 0.001 and 0.01: 2e-3 to 8e-3 and 1/32 to 1/4 of a step, both sides, main / State 2 / State 3 corrected, so that both edges of each arm's change come out exactly;
- (a) the slanted cut: probe switch LANE_PLANE, a half-space through a ring point at azimuth 22.5° (mid-way between division points), with its normal leaning from the ring tangent toward y so the section edge's u moves by δu between the rim (v 90°) and the first row (v 45°). δu = 0.3°, 1° and 2° at tubes 0.001 and 0.01; main, State 2 and State 3; δ 1e9 and 1.

Cell 5 is NOT buildable with a plane on tube 0.001, by geometry, not by the kernel:
- for the section to move 45° (one step) along the rim between v 90° and v 45° it needs r·tan β·(1 − sin 45°) = 0.785 m, so r·tan β = 2.68 m;
- the plane's along-ring coordinate is linear, so the section would span ±2.68 m, more than the ring's diameter. It cannot stay on one place of the ring.
- The furthest a plane cut gets on tube 0.001 is about ±1 m (r·tan β ≤ 1), so the end stands at most about 17° (0.29 m) from the first-row crossing.
- I can build "the section crosses the 45° column at v 45° within 0.5°, with the end 17° away" if that serves; say so. Otherwise it needs a thicker tube or a non-planar cut.

c-iii, how I would order it (two lines, plus the time):
- Order: after the chord pass and DIV2's columns, but before laying the rims, build each face's trim polygon (its other edges' chord points are already fixed), lay the first-row node on each division line with the face's own clearance box, and record which are left unlaid. Then lay the rims: a rim takes a division point only if that node is laid. A rim point at the rim's v is a whole row away in v, so it cannot enter the node's box: there is no circularity.
- A rim on two faces: the point is taken only if the node is laid on EVERY face that holds the rim. Otherwise it is taken on no rim of the run and the line is not laid (wording 1).
- Wording 2 differs where the edge that displaces the node CROSSES the line between rim and row: wording 1 drops the point anyway; wording 2 keeps it.
- Cost: about 1–2 hours. The polygon and the clearance live in trimmed.rs and need exposing to lane_div2 (face_domain, TrimPolygon, lay, the CLEAR_DIV step).

The count (no build): I would gather it with the same exposure, so it costs about the same as c-iii's first half. I propose to do them together after (a). Say if you want the count first, or c-iii in wording 2 instead.

Note: the old-clause tangent job was stopped at its time limit before its State 3 K 1024 and today's-arm rows finished. Those rows are not reported and are not being re-run unless you want them.
