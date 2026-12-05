REVIEWER, delta of PR 8033 at e9e285cdbf — INTERIM FINDING, DEMONSTRATED at the bound (no body built). I band it MAJOR because it falsifies item 6's outcome and a tracker row is closed on it; the bound stays safe-side throughout, so if you band by safety alone it is a MINOR. Your call; here is the evidence.

**Item 6's cure holds at one orientation only. The same quarter of a parallel, turned by ε about the chart axis, answers with a bound 1/ε times the image's speed.**

Fixture: the one-span rational quadratic quarter (weights 1, cos 45°, 1) of a parallel of the unit sphere (equator; latitude 45°) and of a unit cylinder's rim, its start at azimuth ε instead of 0, minted by `geom_brep::chart_pcurve` at ε_tol 1e-9; `speed_bound(0, 1)` against the azimuth speed sampled from the chart map's derivative (1.6569 on all three). Raw (sphere equator; latitude 45° and the cylinder read the same azimuth numbers to 12 digits):

  turn 0      pieces 2  bound 2.3433        bound/true 1.414   (the committed row's pose)
  turn 0.3    pieces 1  bound 5.6070        3.38
  turn 0.1    pieces 1  bound 16.598        10.0
  turn 1e-2   pieces 1  bound 165.70        100
  turn 1e-3   pieces 1  bound 1656.99       1000
  turn 1e-4   pieces 1  bound 16569.9       1.0e4
  turn 1e-6   pieces 1  bound 1656993       1.0e6
  turn 1e-9   pieces 2  bound 2.3433        1.414
  turn 1e-12  pieces 2  bound 2.3433        1.414
  turn −1e-3  pieces 1  bound 1656.99       1000

Why, by arithmetic: the controls are (cos ε, sin ε), √2·(cos(45°+ε), sin(45°+ε)), (−sin ε, cos ε). Their x range straddles 0 and their y range starts at sin ε > 0, so the mint's sector condition holds in a quarter-turned frame with NO cut (one piece), and the restricted box of the whole quarter reads ρ ≥ hyp(0, sin ε) = sin ε. The curve is 1 from the axis everywhere. Only where the box touches the axis within the band (turn 0, 1e-9, 1e-12) does the mint halve the piece, and that is the pose `speed_net_rows::a_rational_quarter_of_a_parallel_is_bounded_across_its_piece_break` pins (QUARTER_SLACK 1.6, "measured √2"). So the sector condition is inherited, as the PR hoped, and that is exactly the trouble: it lets a box come arbitrarily near the axis, and an axis-aligned box of a hull that stands 0.7 off the axis can.

Same family at random: 3,000 kernel-minted conic arcs (small circles of the sphere in drawn planes; plane sections of the cylinder; 1 to 4 rational spans of 11° to 176°), 29,708 asks: none refused, none under the true speed, and the loosest answered azimuth bound is 2,601 times the image's.

What the mesh does with it (read, not run: `chords.rs:431–452`, `sizing.rs:390`): on a sphere face a turn of 1e-6 asks 1.66e6·span/h_u chords, past `MAX_SPHERE_EDGE_CHORDS` (65,536) at any lattice step under 25 rad, so it refuses `SphereTrimShape { ChordBudget }`, "a tilted circle … passes so near a chart pole", for an arc of the equator: item 6's false type under another cause. On a cylinder, cone or torus arm there is no per-edge budget, so the count runs to `MAX_COUNT` (2^24) before `ceil_count` refuses; at a turn of 1e-3 a quarter rim is asked for about 1,000 times the chords it needs and meshes at that density.

Consequences for the record:
- `work/tesslane/a-coarse-spline-round-a-chart-axis-has-no-speed-bound.md` is `closed` on "the quarter parallel at latitude 0°, 45° and 80° … answers … (√2)". True at turn 0; the row's own subject (a coarse net read off a box) is open at every other turn. The frozen head I reviewed had the same looseness at these turns (the window's box is the same three controls) and I did not find it then; my m3 was the turn-0 case of this.
- The PR body's "Measured before building" bullet for the quarter, and claim 2 of the delta brief ("no refusal is false now") hold literally for `ThroughSingularSet` (I found no false one on a minted image: 29,708 asks, 0 refused), and fail in substance through `ChordBudget`.
- The quarter row cannot fail on this: it draws one pose. A second pose (turn 1e-3) reds it today.

Whether a user's body reaches it is as unverified as before: `step-import` mints `Curve3::Nurbs` edges (`entities.rs:1371`); I have not built such a body.

Also so far (delta claim 1): my probe turned on the restricted bound: 61,539 answered asks over nets with piece breaks that are not knots (some one ulp beside a knot), asks one and four ulps wide at knots and breaks, zero-width asks, degree 1 in a third of the nets, weights to 1e±6: 0 under the true speed (least bound/true 1.00006), 0 refusals other than `ThroughSingularSet`. Rebuilt after the head change: nothing but the probe's adaptation (my container, base worktree and the first review's digests survived). Continuing with the differentials, the mutants and the rest.
