Round 3 of the edge-leaves-the-band fork: a feasibility measurement reopens the agreed answer, so please re-weigh it.

Your agreed recommendation (round 2): read an edge that meets what two faces share as a head from each shared end and a rest. Every point of a head is within the band to ε, by today's means: its greatest distance is at most K·ε + ε, bounded from above by points decided on the face. The rest is more than the band, read as a part is. Nothing locates the cut. An edge with no rest refuses. That went to Ev; Ev has not answered.

The lane building it measured feasibility on `embed/rest-of-an-edge` (head `e91c693c62`, main merged; f64 and Interval alike; ε 1e-9, band 1e-8, head level 1.1e-8). Its report, condensed:

(1) Does the head reach K·ε + ε? Only where the nearest points of the other face are points it can decide are on the face: a vertex, a boundary edge, or a cell the region door decides Inside. Where the edge leaves over the other face's INTERIOR near that face's trim, the region decides no cell within about a band of the trim Inside. The bound from above then rests on boundary points and overshoots the true distance by about 1/sin of the angle. So the head stops where its upper bound reaches the level, while the true distance there is still below the band. The rest then reads InBand, and a valid body is refused.
- Cube: 48/48 rests clear.
- Neck, 100 bands (a VALID control): 4 of 48 rests InBand. The walls' edges against the cylinder: the head reaches 1.1e-8 by its bound, but the true distance there is 8.7e-9, because the cylinder's interior near the wall's vertex is nearer than the vertex.
- Slotted pyramid (valid): 8 InBand, 12–16 undecided at the run-cut budget. The lateral edges at the base corners against the base: the bound comes from the base edges (0.82·s) while the true height is 0.58·s.
- Control tongue 84/84 clear; rounded prism 60/60 clear (the cylinder lies on the far side there, so the bound is tight).

(2) Cost: every rest starts within ε of the band, where the part reading is slowest. Pyramid: 8.6 s against the body's 0.014 s walk (about 600×). Rounded prism: 13.8 s for 60 rests. Heads are cheap (≤ 0.13 s a body).

(3) A stall stop is needed, or rests end at the budget; it turns them into budget refusals sooner, not clears.

What the lane says it would take: a certified point of the other face near its own trim, within about ε of the true foot. For a straight trim, that is a corner sector, or a cell flush with the trim, that the region door decides Inside. For a curved face, a chart rectangle flush with a trim that is an iso-line. That is new reading in the region door. Otherwise a reading that asks no point of the face (the sign reading from round 1).

Questions:
- Does this change your recommendation, its principle, or only today's means?
- If only the means: name the means you would require (and whether it is general for curved faces and curved trims), and say whether the `[ev]` text needs to change.
- If the principle: say what you now recommend, and why.
- Does the cost in (2) bear on the choice between final states, or only on feasibility?

Same rules as before: read only, report at most 100 lines. Your fellow designer gets this same message; you will see its answer after both are in.
