## A sphere, torus or cone face bounded by a spline section's projected image meshes

### The defect

A section between two quadrics in a general pose is a fitted spline, and on each analytic face its edge stores the chart's inverse applied to it (`Pcurve::Projected`, a net carrier). Two things stopped such a face:

- `mesh::chords::chart_image` refuses a projected image of a spline carrier on every analytic arm (`UnsupportedCurve`), so every cylinder × sphere, sphere × torus and cylinder × torus boolean in a general pose, and the tour's joined teapot, builds and does not mesh.
- Behind that refusal, `geom_brep::Pcurve::speed_bound` reads a projected net's lever (its distance from the chart's axis, origin or core circle) off the box of the WHOLE net's control points, whatever span is asked. A section loop that winds round the chart's axis has a box that reaches it: on the ball across a cylinder's wall the lever reads `7.6·10⁻¹⁴` (rounding) and the bound `2.510·10¹³` where the image moves at 21.07, and over a whole loop the lever is exactly 0 and the bound refuses. That refusal is typed `SphereTrimShape { ThroughPole }` for an image 0.09 m to 0.25 m from the pole axis, which is false of the body, and `UnsupportedCurve` on a torus.

Nothing past the chord pass was missing: with a chord count sized from the image's sampled speed (a probe that did not ship), every sphere, torus and cone face of the corpus below meshes with no change to the trimmed lane.

### The cure

- **`geom-brep`, `pcurve_cache/speed.rs`**: a net is read part by part (`net_stretches`). The asked span is cut at the net's knots and at the image's own piece breaks; each part reads its knot span's own `sup|C′|` over the levers of the net RESTRICTED to that part (`part_stretches`, `hull_levers`; `projected::piece_controls` at `Interval`), the quotient in `Interval`; the bound per axis is the largest over the parts.
  - **The lever is the hull's, the box's where the hull gives none.** For a direction `d`, every point of the restricted controls' hull is at least `minᵢ d·pᵢ/|d|` from the axis (in the plane across it) and from the origin (in space); `d` is the controls' mean and the midpoint of the two end controls. The curve lies in that hull because a rational part with every weight positive does, and `piece_controls` keeps a net's positive weights positive; a weight that does not certify positive refuses.
  - **A wide part is halved.** While a part's upper bound on `ρ` stands more than twice (`HALVE_PAST`) above its lever it is halved, to a depth of 20 (`HALVING_DEPTH`); on a torus, on the same terms against the core circle too (`Levers::tube_far` against `Levers::tube`), where no hull lever stands (ρ is not linear in the controls) and it is halving alone. Which levers a part is halved against are the ones its chart's channels read (`levers_read`): none on a plane, and never the origin lever. An arc so near an axis that a part at depth 20 is still wide against it moves at about `1/d` and is refused by count at the mesh (`MAX_SPHERE_EDGE_CHORDS`, `MAX_COUNT`); nothing ties those numbers to this one, so that argument is here and not in the source.
  - **A part's restrictions are budgeted** (`PART_RESTRICTIONS`, 512): a part that stays wide however it is halved would double its count at every level, `2²⁰` at the depth. Past the budget the rest of the part is read as it stands, which is what the depth does too: no refusal of its own.
  - A conic, a line and a net keep one formula (`Stretch`, `Lever`, `over`), and the carrier each arm handles is in its signature. `Pcurve::speed_bound`'s signature is unchanged.
- **`geom`, `curves/nurbs.rs`**: `span_speed_upper_bounds` (new): each nonempty knot span's held ends and the max of its own pieces' `QuotientPiece::sup_norm`, rational nets included. It, `length_upper_bound` and `speed_upper_bound` read ONE pairing of pieces to spans, `geom_core::spline::speed_pieces_by_span` (new), as the second order's `accel_pieces_by_span` already did.
- **`mesh`, `chords.rs`**: `chart_image` admits a spline's projected image. A line's stays refused. `trimmed.rs` is untouched.
- **Refusals keep their types.** A part that still reaches the singular set reads `NoSpeedBound::ThroughSingularSet` (`ThroughPole` on a chart with singular rows, `UnsupportedCurve` on a torus). `NetUnbounded`'s doc lists its four causes.

### What changed in review: the window box became the restriction

The first reviewed head read the lever off each knot span's `p + 1` controls' box. That refuses a COARSE net wherever one span's controls box the axis, and types it `ThroughPole`: the textbook one-span rational quarter of a parallel of a sphere (which `step-import` mints as a `Curve3::Nurbs` edge) read "passes so near a chart pole" on the equator. Reading the box of the net restricted to each part answered that quarter at the pose the row drew, and only there (next section). Measured for the restriction against the window, before building it: a search of 24,480 asks over drawn nets answered 22,725 against 20,614, neither with an ask under the image's true speed; on 20 bodies of fitted sections (50 section half-edges) the restriction was never above the window's bound (0.991 to 1.000 of it) and the triangle count of all 60 cells of that corpus (20 bodies at δ 2e-2, 5e-3, 1e-3) was the same.

### What changed in the delta review: the lever no longer follows the frame

**The finding.** The one-span rational quarter answered tightly at one pose only. Started at azimuth τ in place of 0 its controls' box starts `sin τ` from the axis with no piece break to cut it, so the box's lever read `sin τ` where the curve stands its whole radius off: a bound `1/τ` times the image's speed. The same on the torus's other lever: a quarter of a meridian circle started at tube angle `s` read `1/s`. `speed_bound(0, 1)` over the sampled speed (1.657), ε 1e-9; the first column is a unit sphere's equator, its parallel at 45° and a unit cylinder's rim alike, the second a torus of major radius 1 (minor 0.3 and 0.05 alike):

| start τ or s | azimuth, box | azimuth, as built | tube, box | tube, as built |
|---|---|---|---|---|
| 0 (the mint cuts it in two) | 1.414 | 1.082 | 1.414 | 1.414 |
| 0.3 | 3.384 | 1.082 | 3.38 | 1.280 |
| 0.1 | 10.02 | 1.082 | 10.0 | 1.561 |
| 1e-2 | 100.0 | 1.082 | 100 | 1.429 |
| 1e-3, −1e-3 | 1000 | 1.082 | 1000 | 1.416 |
| 1e-6 | 1.0e6 | 1.082 | 1.0e6 | 1.414 |
| π/4 | 1.414 | 1.082 | 1.414 | 1.414 |
| 1.2 | 2.760 | 1.082 | 2.76 | 1.265 |

At ε 1e-12 the mint does not cut at τ 1e-9 and the box read 1.0e9. **Not run on a body**: no body with a face bounded by a one-span rational conic edge was built (it needs a STEP fixture; `step-import`'s fixtures hold spline rims of cylinders but none was meshed here). Read from `mesh::chords` and not run: a sphere edge's count past `MAX_SPHERE_EDGE_CHORDS` refuses `SphereTrimShape { ChordBudget }`, so at τ 1e-6 an arc of the equator would read "passes so near a chart pole" under another cause; a cylinder, cone or torus arm has no per-edge budget and would chord a rim a thousand times too fine at τ 1e-3.

**Neither half of the cure does it alone** (the quarter, and 400 drawn arcs at 24 turns each): halving alone reads 1.27 to 1.56 on the quarter; the hull lever alone 1.41, and up to 151 times apart between two turns of one arc.

**The depth is 20 because of a pole's neighbourhood.** The cure was first built at a depth of 6, and a hosted slow-set run drew what my seeds had not: a small circle of the unit sphere passing 0.0018 from the pole axis, sound at every turn, reading 827.7 at one and 1422.1 at another (1.718 apart). At depth 6 a part is at best 1/64 of a knot span, an order wider than that distance. Over 300 seeds at depth 6 the sphere's arcs 1e-3 to 1e-2 from the pole read up to 182.8 apart; at 12, 20, 30 and 40 every band reads alike (table below). That arc is a static row.

**Measured at the shipped depth, 300 seeds** (conic arcs minted through `chart_pcurve`, each at 24 turns about the axis or 24 places round the tube; the largest bound of an arc over its least; nothing refused, nothing under the sampled speed, in 2.4 million asks):

| family | arcs | worst spread | most restrictions a part took |
|---|---|---|---|
| unit sphere, small circles; least distance from the pole axis in [1e-5, 1e-4) | 2 | 1.214 | 47 (all bands) |
| [1e-4, 1e-3) | 54 | 1.275 | |
| [1e-3, 1e-2) | 538 | 1.260 | |
| [1e-2, 3e-2) | 1,213 | 1.265 | |
| [3e-2, 0.1) | 4,320 | 1.272 | |
| [0.1, 0.3) | 12,595 | 1.318 | |
| [0.3, 1] | 41,278 | 1.381 | |
| unit cylinder, plane sections | 60,000 | 1.306 | 47 (with the sphere's) |
| torus (major 1, minor 0.05 to 0.6), meridian arcs, tube angle | 180,000 | 1.497 | 11 |
| cone (half angle 0.15 to 1.1), tilted sections 1e-4 to 1 above the apex | 60,000 | 1.335 | 15 |

The search over drawn nets (24,480 asks) takes 93 restrictions at most; the fitted corpus takes 1 (no part halves). The budget is 512, and a segment through the axis asked whole, the worst legitimate part counted, takes 79.

**The spread rows allow 2.0, and what that gives up.** 2.0 is a margin over the measured spread, not a derivation (a reviewer's independent maximum over 101 turns is 1.262; mine 1.381 over 300 seeds). It is set to the halving factor only because a number had to be chosen that a sound tree does not flake on; no spread bound is claimed as a theorem. It would not have caught the seed that found the pole's neighbourhood: that arc read 1.718 at depth 6, under 2.0 (the search at depth 6 did have spreads past 2 in the near-pole bands, 3.8 and 182). The static row of that arc (a stated 1.2 on a measured 1.086) is what holds that defect now, and a drift from 1.4 to 1.9 is one the searches will not red. The residue is filed (`the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved`, P3).

**What moves.** Over 10 pairs of the unit's bodies, six ops each, at the four δ (240 cells, every one meshed, closed and wound under both readings), the head against the same head reading the restricted box with no hull lever and no halving (the first reviewed reading): nine cells move, each two triangles fewer. The turned ball against the cylinder at δ 1e-3 on all six ops (A ∪ B and B ∪ A 2820 → 2818, A ∩ B and B ∩ A 2666 → 2664, A ∖ B 2910 → 2908, B ∖ A 2576 → 2574), and the cone against a ball at δ 2e-4 on three (A ∪ B and B ∪ A 46956 → 46954, A ∖ B 44074 → 44072). On the fitted sections' half-edges the bounds are 0.9945 to 1.0000 of the box's (the turned ball's latitude bound reads 6.3201 where the sample reads 6.3201 and the box read 6.3397). Depth 6 to depth 20, the tube halving, and halving by the chart's own levers move nothing on those bodies. No golden, digest or pinned count in `mesh` moved (the suite passes whole, below).

### What moved, and why no other face can

`Pcurve::speed_bound` has one production reader, `mesh::chords::FaceLattice::speeds`. Before this change no production path read a projected NET's bound: `chart_image` refused it on the analytic arms and `spline_image` refuses every projected image on the spline arm. So the faces whose bytes move are the faces that did not mesh at all: those with a projected-spline boundary. The conic and line arms read the same closed forms through the same quotient. That argument is from the one reader; the per-patch DIFFERENTIAL was supplied by the two reviews, each apart (over `mesh`, and one over `sweep`'s ci set): only the two `quadric_pair_sections` rows and the new rows differ from the base. `mesh`'s golden and digest rows pass unchanged.

### Measured (ε 1e-9; δ 2e-2, 5e-3, 1e-3, 2e-4)

The bound against a 20,000-point sample of the image's speed, `(s_u, s_v)`; "window" is the first reviewed head's reading, "now" the pushed head's:

| image | before | sampled | window | now |
|---|---|---|---|---|
| sphere, ball across a cylinder's wall | 2.5e13, or refused | 21.067, 6.320 | 21.075, 6.380 | 21.068, 6.320 |
| sphere, the ball's chart turned | refused | 7.412, 3.529 | 7.486, 6.493 | 7.412, 6.364 |
| sphere, a thin rod round the pole | refused | 14.954, 4.002 | 14.954, 4.704 | 14.954, 4.669 |
| torus, donut × rod | 1.377, 36.99 | 1.090, 4.292 | 1.094, 4.344 | 1.090, 4.297 |
| cone, cone × rod | 5.953, 1.193 | 5.927, 1.193 | 5.963, 1.202 | 5.955, 1.193 |
| sphere, ball × donut | refused | 9.902, 5.037 | 9.933, 5.102 | 9.902, 5.037 |
| torus, ball × donut | refused | 6.281, 12.59 | 6.375, 12.88 | 6.296, 12.66 |
| torus, the teapot | refused | 0.162, 6.318 | 1.269, 6.625 | 1.264, 6.378 |

Every op of each pair meshes closed (`check_mesh`), wound (`check_winding`) and within δ by sampled distance at the four δ: cylinder × ball at four poses, ball × donut, donut × rod (∪, ∩, ∖), a thin rod by and round a ball's pole, cone × rod, cone × ball. Triangles on the face and its worst sampled deviation (read on the stage-1 probe; the counts are the same under the restriction where re-read):

| face | δ 2e-2 | 5e-3 | 1e-3 | 2e-4 | the whole operand on the rectangle lane |
|---|---|---|---|---|---|
| sphere r 0.3, cylinder ∪ ball on the wall | 236 : 0.45δ | 872 : 0.47δ | 4064 : 0.49δ | 20120 : 0.49δ | 156 / 600 / 2970 / 14640, 0.80 to 0.99δ |
| sphere r 0.5, ball ∪ donut | 523 : 0.44δ | 1957 : 0.48δ | 9423 : 0.49δ | 46978 : 0.49δ | 224 / 960 / 4970 / 24648 |
| torus band, ball ∪ donut | 595 : 0.19δ | 2209 : 0.24δ | 10443 : 0.23δ | 51508 : 0.23δ | 350 / 1274 / 6104 / 29768 a band, 0.25 to 0.66δ |
| torus, donut ∪ rod | 638 : 0.31δ | 2448 : 0.32δ | 11694 : 0.33δ | 58154 : 0.33δ | as above |

The chart lane's faces carry about twice the rectangle lane's triangles and land at half of δ: that is the lane's open debt (`the-trimmed-sphere-arm-has-no-worst-triangle-theorem` and its sibling) and no row here pins the ratio.

### The lever form alone, against the chart map's own derivative

The bound is the lever form (`sup|C′|` over the least lever). The chart map's derivative on the same boxes (`u′ = (x·y′ − y·x′)/ρ²`) is tighter where the carrier crosses the channel's gradient. Lever alone against the per-axis smaller of the two (read on the window's boxes, before the restriction), over the corpus:

- Triangles per body: equal on every body but three. Cone × ball, ∪ and cone ∖ ball: +0.4% (534 against 532 at δ 2e-2). The thin rod round the pole, ∪: +0.7% (1150 against 1142 at 5e-3). The thin rod round the pole, rod ∖ ball: **+6.7% at δ 2e-2 (128 against 120 triangles)**, +1.2% at 5e-3 (332 against 328), 0 at 1e-3, +0.1% at 2e-4 (5536 against 5528).
- Chords per edge: every face's largest edge count is the same under both on every body, within 1 of what the sampled speed asks (58/58, 116/116, 71/71, 13/13 against 12, 3593/3593 against 3592). The largest difference on any edge: two arcs of the thin rod round the pole whose lever bound reads 8.447 where the azimuth moves at 5.392, **13 chords against 8** (14 against 9 on the union's face); neither is its face's largest (15 and 17).

So the lever form stands, and the chart-map form is filed with this table (`a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed`, P3).

### MAJOR from review: a fast row red at ε 1e-12

`mesh` `chords::tests::a_sphere_arm_row_of_a_spline_carrier_is_admitted_and_a_lines_refuses`, new in this change, was red on hosted CI at `CAD_TOLERANCE_EPS=1e-12` (green at the default ε and at 1e-6). Its line fixture ran from `(1, 0, 0)` along `(0, 1e-4, 1)` over `|t| ≤ 0.2` on the unit cylinder: at its ends it stands `√(1 + (2e-5)²) − 1 = 2.0e-10` off the cylinder, inside the band at ε 1e-9 and past it at 1e-12, so `chart_pcurve_over(..).expect(..)` panicked before the row reached what it asserts. I had run the row at one ε.

The cure: the tilt is the run's own, `τ = √(0.2·ε)/0.2`, so the line lifts a tenth of ε off the radius (on the chart at every ε) and moves `√(0.2·ε)` along the wall (hundreds of ε or more: its image is a projected LINE at each ε, which the row asserts first). No fixed tilt serves: the lift is (move)²/2, so in band at 1e-12 needs a move under 1.4e-6, and not a ruling at 1e-6 needs a move well over 1e-6. The row also carried two unrelated fixtures under one name, which is how the second could kill the first; it is two rows now (`an_analytic_arm_admits_a_spline_carriers_projected_row`, `an_analytic_arm_refuses_a_lines_projected_row_and_an_iso_line`). Every fast row of the unit runs at ε 1e-9, 1e-6 and 1e-12 below.

### Rows, each with what breaks it

`geom-brep`, `pcurve_cache::speed_net_rows` (fast, static):
- `a_net_round_the_axis_reads_each_parts_own_lever`: a flat ring of 384 controls round the axis, 0.29 from it; on every chart with an axis the azimuth bound is within 1.1 of its sampled speed and dominates on both axes.
- `an_uneven_nets_bound_dominates_on_every_asked_span`: a rational quadratic of five spans (one knot doubled) whose speeds and distances from the axis differ by an order between spans, on six charts over seventeen asks; the bound dominates and at least 80 of the 102 asks answer.
- `a_span_on_or_ending_at_a_kink_reads_both_sides`: a two-leg polyline, slow then fast; a span of no width on the knot and spans ending on it answer for the fast leg, and a span short of the knot for the slow leg alone.
- `a_net_through_the_axis_refuses`: a segment through the axis refuses `ThroughSingularSet` over the whole, over a hair about the crossing and at the point, and answers clear of it (0.005 s before the halving, 0.007 s with it).
- `a_rational_quarter_of_a_parallel_is_bounded_at_every_turn`: the quarter on the equator, at 45° and on a cylinder's rim, started at fifteen turns (the table's and others), through `chart_pcurve` at the run's ε: within 1.2 of the sampled azimuth speed (measured 1.082 at every turn, `1/cos(π/8)`).
- `a_quarter_round_a_torus_tube_is_bounded_at_every_phase`: the meridian quarter at the same fifteen starts, minor 0.3 and 0.05: within 1.7 of the sampled tube speed (measured 1.27 to 1.56), and dominated on both channels.
- `an_arc_by_a_pole_is_halved_until_each_parts_lever_is_its_own`: a great-circle arc 0.03 from the pole at three turns, within 1.5 (measured 1.16 to 1.21; 66 at a depth of 2).
- `an_arc_two_thousandths_from_a_pole_reads_alike_at_every_turn`: the arc the hosted search drew, written out, at eight of its turns: sound at each, and 1.2 apart at most (measured 1.086; 1.718 at a depth of 6).
- `a_net_along_a_torus_core_circle_refuses_within_its_budget`: a hand-built image of the core circle on its own torus's chart refuses `ThroughSingularSet`. Its clock is the budget's one holder (the restriction count has no reader a test can ask, and no seam was built for one): 2 s, against 5 ms within the budget and 18.7 s without it.
- `a_net_beside_a_torus_core_circle_spends_its_budget_and_is_bounded`: the same quarter a thousandth above the core's plane spends its budget (measured once with a counter no test keeps) and still reads a bound, its azimuth within 1.2; that the open parts are read and not dropped is the last row's of this list.
- `a_net_at_the_ends_of_the_floats_range_refuses`: controls at ±1e308, and weights 600 orders apart, refuse `NetUnbounded` on every chart.
- `a_thin_rings_equator_arc_reads_on_the_images_own_pieces`: a quarter of the inner equator of a ring torus (major 2, minor 0.01 and 0.001), minted into 154 and 1,419 pieces: the bound answers, dominates, and its azimuth is within 1.1 of the sampled speed (measured 1.00). Without the cut at the image's piece breaks both refuse.
- `a_net_that_spends_its_budget_is_bounded_where_its_open_parts_are`: a quarter of the ellipse of radii 2.01 and 1.9999, 1e-7 above the core's plane of a torus of major 2: it spends its budget early and crosses the core's radius just short of its end, where the tube angle turns at 29,391; the bound is at or above the image's speed sampled at 400,000 points.

`geom-brep`, `pcurve_cache::speed_net_search` (slow set; `test_utils::fuzz`, seed varying and replayable):
- `a_drawn_nets_bound_dominates_the_chart_maps_derivative_on_every_asked_span` (42 s): 120 drawn nets, six charts, each image cut into one to six pieces at drawn parameters that are no knot of the net's, about thirty asks; the bound is at or above the chart map's derivative at 601 points of each answered ask, refuses only at a singular set, and at least 19 in 20 asks answer (99 in 100 do: 24,316 of 24,480; 92 in 100 before the halving; 48 in 100 on the whole net's box).
- `a_drawn_arcs_bound_holds_at_every_turn_of_the_chart_frame` (6 s): 400 drawn conic arcs on the sphere and the cylinder at 24 turns each: sound at every turn, and within the halving factor between turns.
- `a_drawn_meridian_arcs_bound_holds_wherever_it_sits_round_the_tube` (9 s): 600 drawn meridian arcs of a torus at 24 placings each: sound on both channels at every placing (this row is the tube lever's soundness holder), and within the halving factor between placings.

`geom`, `curves_speed_upper_bound::each_spans_bound_is_its_own`: `span_speed_upper_bounds` on the uneven net at `Interval`: one entry per nonempty span in ascending order, its ends its own knots; each bound at or above the speed sampled inside its span and within 1.5 of it, at most the whole domain's.

**Mutants** (23, on `0f6a0456dc`; the commits after it touch no line of `speed.rs`'s or `nurbs.rs`'s code; search seed 0x5eed), each with every row that reds:

| mutant | reds |
|---|---|
| the whole net's control box for every part | ring, uneven, through-the-axis, quarter, tube quarter, both pole arcs, the thin ring, beside the core; both spread searches (the nets search NOT RUN to its end: stopped after ten minutes under this mutant) |
| one part only | ring, uneven, kink, through-the-axis, both pole arcs, the budget's open parts; nets search, arcs search |
| a part's box is its neighbour's | kink, through-the-axis, the arc by a pole, `speed_rows::a_projected_images_bound_dominates_it_on_every_chart`; nets search, arcs search |
| each stretch given the NEXT stretch's levers (the review's spelling) | the nets search ONLY |
| a part reads the first part's restriction | the arc two thousandths from a pole; nets search, arcs search |
| a half reads its parent's range | quarter, tube quarter, both pole arcs; arcs search, meridian search |
| a half reads its sibling's | uneven, through-the-axis, both pole arcs, the budget's open parts; nets search, arcs search |
| no part halved | quarter, tube quarter, both pole arcs, beside the core; all three searches |
| no hull lever | quarter, the arc two thousandths from a pole |
| the depth at 2 | both pole arcs; arcs search |
| the depth at 6 | the arc two thousandths from a pole ONLY |
| no tube halving | tube quarter; meridian search |
| the tube halving reads ρ only | tube quarter ONLY |
| no budget | the core-circle row (by its clock) ONLY |
| the parts still open when the budget is spent are dropped | `a_net_that_spends_its_budget_is_bounded_where_its_open_parts_are` ONLY |
| the image's piece breaks not cut at | `a_thin_rings_equator_arc_reads_on_the_images_own_pieces` ONLY |
| a span's speed that is not finite or certified is read | the range's-ends row ONLY |
| an open overlap | kink, through-the-axis; nets search |
| the last stretch's quotient for the largest | ring, uneven, both pole arcs; nets search, arcs search |
| a span's bound paired to another span (`geom`) | `geom`'s row, uneven, kink; nets search |
| a ruled chart's `v` off the first stretch's speed | uneven; nets search, arcs search |
| **a restricted control that does not certify is boxed** | **SURVIVES.** No net the constructors admit was found to reach the arm (controls at ±1e308 and weights 600 orders apart refuse at their span's speed first; subnormal weights box soundly). It is kept as the hull lever's premise and says so at the site. |
| **a restricted weight not certified positive is boxed** | **SURVIVES**, the twin of the line above on the same premise. |

A further mutant I proposed and then removed the code for: "halving on the box's ρ upper bound only" survived every row, because a farthest-control bound on ρ changed no bound, only how often a part halves. That refinement is not in the tree, and every number here is the shipped variant's.

**The overlap is closed.** Which statement each form is true of: for the chord rule on a span of nonzero width, open and closed agree. Pointwise, with the derivative at a knot read on the far side, and on an ask of no width, only closed holds: a knot span touched at one point gives a part of no width, its speed over the lever of that point. The documented contract is the pointwise one, and the kink row holds it.

`mesh`:
- `chords::tests::an_analytic_arm_admits_a_spline_carriers_projected_row` and `…refuses_a_lines_projected_row_and_an_iso_line` (the MAJOR, above).
- `reach_probes::a_sphere_face_bounded_by_a_spline_section_meshes` (was `…_refuses_in_the_chord_pass`): the wall pose's ∩ and ∪ mesh at four δ, and every section half-edge on the sphere face has a bound at or above its sampled speed and within 1.1 of it on both axes.
- `quadric_pair_sections`: `a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin` and `a_ball_and_a_rod_against_a_donut_build_on_periodic_loops` answer `Meshed` at four δ where they pinned the refusal.
- `spline_section_trims` (new, seven rows, each a pair's six ops built once and read at four δ: closed, wound, within δ, the body's volume enclosed). All seven run at every ε. At ε 1e-12 the enclosed-volume check alone is not taken (it is at ε 1e-9 and 1e-6): reading the body's volume there is most of a row, 5,661 s for the seven against 1,579 s without it, and the nightly's 1e-12 legs are at their cap (the per-PR gate does not run slow rows at 1e-12). The schedule is `tesslane/four-section-trim-rows-are-not-run-at-eps-1e-12` (P3). In the slow set, and in a nextest test group of two in the `ci` profile (`section-trims`): a row holds up to 6.4 GB at ε 1e-12, reached inside its booleans, so two at once fit a 16 GB machine and three do not. Per row at ε 1e-12, seconds with the volume check and without it, and peak:

  | row | with | without | peak |
  |---|---|---|---|
  | the turned ball | 171 | 69 | 0.5 GB |
  | the ball outside the wall | 461 | 125 | 6.4 GB |
  | cone × ball | 548 | 169 | 6.2 GB |
  | a thin rod round the pole | 607 | 185 | 3.6 GB |
  | the ball inside the wall | 849 | 213 | 5.2 GB |
  | cone × tilted rod | 1,543 | 360 | 4.1 GB |
  | a thin rod by the pole | 1,482 | 458 | 3.4 GB |

  With the check a row split as build 55 to 440 s, `tessellate` 8 to 19 s, its own checks 98 to 1,128 s. At ε 1e-9 the same rows take 67 to 229 s (build 19 to 46 s, peaks 0.2 to 0.9 GB); at 1e-6, 7 to 13 s.
- One sampler: `test_utils::rates::sampled`, read by `speed_rows`, `speed_net_rows`, the searches' spread rows and the reach row. Two exceptions, each left: `trimmed.rs`'s older hand-rolled sampler (not this unit's), and `rate_rows.rs`'s `slope`, which is not a sampler of a largest speed but one chord's slope checked against a box per chord. The search's `true_speed` (the chart map's derivative at a point) is a second truth beside the sampled chord slopes and says so. The six charts have one spelling, `rate_rows::charts_about`.

The tour: `teapot::wall_probes` asserts the joined pot's mesh closed and wound at the scene's δ 2e-4 where it pinned wall 2's refusal.

### The merge of main, and the teapot's two walls

Main meanwhile pinned teapot wall 3 (the lofted spout ∪ the vessel builds at ε 1e-6 and 1e-9 and does not mesh, on the section edge's projected spline image on the belly's sphere) on the row this change closes. Measured on the merged tree with main's pin left in place, both wall tests panicked "NO LONGER REFUSES": the pot with its spout meshes. So wall 3's mesh pin retires as wall 2's does: `teapot::wall3_probe` asserts at ε 1e-6 and 1e-9 that the joined pot's mesh at δ 2e-4 exists, is closed and is wound (`teapot::joined_pot_meshes`, shared with the handle's), `sphere_trim_unmeshed` is gone, and wall 3's 1e-12 stop in the join is main's and untouched. The scene has two unions, cup ∪ handle and cup ∪ spout; no node joins all three, so a pot with handle AND spout is not measured. The montage still draws both apart (`splice/the-teapots-handle-union-meshes-and-the-montage-draws-it-apart`, filed; `splice/the-teapots-spout-union-builds-and-the-montage-draws-it-apart`, noted): shipping the unions moves rendered frames and is not done here.

### What still refuses

- A rod's wall 1e-4 m and 1e-6 m from a ball's pole now mesh, every op at the four δ, closed and wound (PR 7573 is in this head); nothing here waits on it.
- **A net whose weights span about ±8 decades or more** refuses `NetUnbounded`, typed truly (a reviewer: 10 of 600 drawn nets there, 289 of 600 at ±20).
- **A thin ring's equator arc taken as one unminted piece** refuses `ThroughSingularSet` though it stands the tube's width off the core (filed P4); a minted one answers down to a minor radius of 1e-6 on a major of 2.
- **A part of a net that still reaches the singular set after its halvings** (`ThroughSingularSet`): a curve through or within rounding of the axis (`a_net_through_the_axis_refuses`), or along a torus's core circle (`a_net_along_a_torus_core_circle_refuses_within_its_budget`). No body was built that reads it (a rod's wall 1e-6 m from the pole meshes; 1e-7 m refuses in the boolean's section), so at the mesh the map to `ThroughPole` is held by the existing conic rows, not by a built body with a net.
- A projected LINE image on an analytic arm; a sphere edge past the arm's per-edge chord budget; `OutsideDomain`, `NetUnbounded`: as before.
- The uniform schedule's cost near a pole is unchanged (58 chords of a half loop where the latitude asks 18; 3,592 of one arc 7.7e-4 m from the axis, 28 s at δ 2e-4): noted on `a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm`.

### Measured and not cured

- **The lever form's own looseness** (filed P3, `a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed`). With the lever no longer following the frame, what is left on 3,000 minted conic arcs (28,434 asks) is a bound up to 176.7 times the image's azimuth speed and 496 times its second channel's: a short sub-span charged its knot span's whole `sup|C′|` in a channel the carrier barely moves along there (the worst: a sub-span 0.04 of a knot span of a 153° arc of a small circle, azimuth 0.038, bound 6.68). The median is 1.43.
- **The sphere's latitude channel** reads 8.69 times the image's at most over 600 small circles at 24 turns: three spans of 35.7° of a circle whose latitude barely moves (0.065) against a bound of 0.567. The same cause; its spread over turns is 1.285.
- **The cone's azimuth** reads 21.3 times the image's at most on tilted sections near the apex (a 45.5° span of an ellipse tilted 0.89 of the cone's own slope). The same cause; its spread over turns is 1.335.
- **The spread over turns is measured, not proved** (filed P3, with the band and depth tables).
- **The least subnormal weights**: a quadratic with weights `5e-324, 1e-323, 5e-324` refuses `ThroughSingularSet` for a curve half a unit from the axis: its restricted controls round to a box that reaches the axis. Sound, and a false cause; not chased (no door mints such weights).
- **The per-span speed table is rebuilt on every ask** where the second order's is memoised (filed P3, `a-nets-speed-table-is-rebuilt-on-every-ask`, with the cost).
- **The booleans at ε 1e-12** hold up to 6.5 GB and take up to 15 times their time at 1e-9 on these pairs (on `sectarms`' ×100 row, with the table; whether that report is this was not checked).

### For the reviewers: two things I decided, and the piece-break cut

- **The spread rows' allowance is 2.0** (above): a margin over the measured spread, in place of 1.5 and 1.7, which were fitted to the seeds I had run.
- **The budget of restrictions** (512) is an addition the rulings did not ask for: at depth 20 an unguarded part that stays wide costs `2²⁰` restrictions (18.7 s on a hand-built image of a torus's core circle).
- **The image's piece breaks are cut at, and a row now reads it.** The cut is not needed for soundness. It is what lets a minted arc of a thin ring's equator answer inside a part's budget: the mint cuts such an arc into hundreds of pieces short against the tube's width, and read as one piece it refuses (`a_thin_rings_equator_arc_reads_on_the_images_own_pieces`). An earlier text of this PR called the cut dead weight; that was false.

### The class, swept

The shape: a bound over a span read off a whole net. Swept `speed_upper_bound()`, `domain_hull`/`derivative_domain_hull` and `.control()` folded into a box, hull, lever or floor, over `geom-brep`, `mesh` and `topo` production code:

- `speed.rs`, the whole net's control box as a lever: fixed (this change).
- `speed.rs`, a box in the chart's fixed frame standing for a part's distance from a singular set (the delta review's class): the axis lever reads the hull and halves; the torus's tube lever halves; the origin lever reads the hull in space. Measured on each lever with a family at turns (above); the conic's and the line's levers are closed forms and read no box.
- `speed.rs` `general_speeds` (`derivative_domain_hull` for a sub-range): not this unit; a speed over-bound by the image's fastest stretch, stated in its doc, never a lever.
- `topo` `ring_path.rs` (`metered_sup(span, speed_upper_bound())`), `props/quad_lane.rs` (`speed_upper_bound().to_meters(span)`), `shell.rs`, `offset_derive.rs`; `geom-brep` `extent.rs`, `pcurve_cache.rs`: the whole net's SPEED times a span, an over-bound of a length by at most the ratio of the fastest stretch to the span's own; not a lever, cannot collapse. Not this unit. (Dispositioned from the matching lines, not from reading each caller's use.)
- `spline_incidence.rs` `shadow_box(chart.control())`, `extent.rs` `farthest_pair(net.control())`, `pcurve_cache.rs` `point_hull(image.control())`: enclosures read as upper extents, not as a distance from a singular set. Not this class.
- The pairing of pieces to spans by count: `length_upper_bound` (fixed here, on `speed_pieces_by_span`). The `accel` twins already read `accel_pieces_by_span`; `speed_upper_bound` and `accel_upper_bound` take the flat pieces, which need no pairing.

What the patterns cannot match: a lower bound on a distance read off a box minted elsewhere and passed in (an `Aabb`, a cached hull, `projected.rs`'s piece and part boxes). That gap was not searched.

### Tracker

- `a-sphere-or-torus-face-a-spline-section-bounds-meshes`: corrected in place (it cited four functions not in the tree and an arm that was not missing), `review`.
- `a-torus-face-bounded-by-a-projected-spline-image-has-no-chord-bound`, `a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose`, and the sphere half of `cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`: `review`, with their numbers. A cone face bounded by a spline section meshes too; a cone face bounded by a CONIC section is not touched.
- `tesslane/a-coarse-spline-round-a-chart-axis-has-no-speed-bound`: filed and closed in this change. It states the cure as it now is (restriction, hull lever, halving to 20 on both levers, the budget), the turned-quarter table before and after, and the 300-seed worsts. The earlier text of this PR said the restriction "answers each" pose of the quarter; it answered one.
- Filed: `tesslane/the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved` (P3); `tesslane/a-nets-speed-table-is-rebuilt-on-every-ask` (P3); `tesslane/a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed` (P3, with the conic-arc numbers added); `splice/the-teapots-handle-union-meshes-and-the-montage-draws-it-apart` (P1); `sectarms/a-ball-across-a-cylinder-wall-scaled-a-hundredfold-passes-5-gb-in-the-boolean` (P2: retitled, "unreproduced" out, the ε 1e-12 table of both reviewers and this run added).
- Filed, the rulings' schedule rows: `tesslane/four-section-trim-rows-are-not-run-at-eps-1e-12` (P3; its title now says the volume check); `tesslane/a-thin-rings-equator-arc-taken-as-one-piece-refuses-through-singular-set` (P4); `tesslane/subnormal-weights-read-through-singular-set-off-the-axis` (P4; only the least subnormals).
- Filed and closed in this change: `splice/the-tours-wall-registry-rows-are-never-run` (main mounted the check; it then caught this branch's umbrella header one row stale, which is fixed).
- `splice/curved-demo-joins-build`: teapot wall 2's stop and wall 3's mesh stop retired from its table and `blocked_on`.

### What ran, on which tree

Head `784a8e9236b4`: `e9e285cdbf14` (the first reviewed head); main merged at `1c22b9c7ec` (no conflicts); the delta review's cure and fixes; main merged at `56e1786ff6` (two conflicts: the one long `ci` filter line of `.config/nextest.toml`, resolved to main's line with this change's one rename in it; a tracker row both sides appended to, both kept); the addendum review's fixes; main merged at `592a6ee643` (one conflict, the same tracker row, both kept). Hosted reds on earlier pushes that were this change's own, each cured: clippy `neg_cmp_op_on_partial_ord` on `8ca6a0e4cd`; the `bracket-mid-by-hand` gate and the turn-spread search at a seed on `c91180539a2c`; `check-slow-set-names` on `70bacbec5e89` (the test group's override was a regex).

On the head:
- `geom-brep`, the whole suite with its slow set: 3,297 of 3,299. The two reds are main's (below).
- `geom`, `geom-core`, `test-utils`: 2,178 of 2,183. The five reds are main's (below).
- `topo` `m6_3_chart_completion`: 13 of 13.
- The unit's fast rows and three searches at ε 1e-9, 1e-6 and 1e-12: all pass at each.
- `mesh`, the whole suite with its slow set, ε 1e-9: 597 of 597. No golden, digest or pinned count moved.
- `spline_section_trims`: 7 of 7 at ε 1e-9 and 1e-6.
- `cargo clippy --all-targets --all-features -- -D warnings` over `geom-core`, `geom`, `geom-brep`, `mesh`, `test-utils`: clean. `scripts/run-gates.sh`: exit 0. `work.py lint`: ok. `slow_set.py --selftest` and `check-slow-set-names` (mesh): ok.

On `959c192e18`, the commit before the last merge: `spline_section_trims` at ε 1e-12, 7 of 7 with the volume check stood down (one at a time); all seven had passed there with the check on `7d8748d4ff`.

On `0f6a0456dc`: the 23 mutants.

Not run: the workspace-wide suite; `sweep`; the tour on the head (36 of 36 on `7d8748d4ff`); a body with a face bounded by a one-span rational conic edge.

Surveys (300 seeds; the band table and the restriction counts) ran on the depth-20 code with a counter added and removed. The 240 cells ran on a temporary probe in `mesh`, not shipped.

Seven reds on the head that are main's, each red on `592a6ee643` alone (a scratch worktree of it, the same seven rows, 0 of 7 pass) and none in a file this change touches:
- `geom-brep` `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`
- `geom-brep` `m5_pr7_ssi::a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall`
- `geom` `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`
- `geom-core` `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
- `geom-core` `sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these`
- `test-utils` `hand_written_impl_census::every_hand_written_walk_is_held_to_its_declaration`
- `test-utils` `reader_census::every_site_that_reads_rust_source_is_in_the_ledger` (it names `crates/topo/src/wedge_reach.rs`)

### Review and closing (the TESSLANE orchestrator)

Dual review, dispatched 2026-12-02 under the model comparison then in force: two reviewers on one frozen head, then a delta round after the fix pass and an addendum round after the halving depth moved. The comparison concluded on 2026-12-04 with this unit's row unrecorded, so it records none.

- **First round.** One reviewer: APPROVE-WITH-FIXES, no MAJOR. The other: one MAJOR, demonstrated on the hosted run (the unit's own new fast row red at ε 1e-12), five of eight mutants surviving the new rows, the search row vacuous under refusal, and the one-span rational quarter typed `ThroughPole` on the equator. All taken.
- **Delta round.** Both APPROVE-WITH-FIXES. The finding that the lever followed the chart frame (the quarter started at azimuth τ read `1/τ` times its speed) is the section above; a hosted fuzz seed then found the same class a third time, a sphere's axis lever beside a pole, and the halving depth went from 6 to 20 on the lane's survey.
- **Addendum round.** Both APPROVE-WITH-FIXES. One showed the piece-break cut is what a thin ring's equator arc answers on (an earlier ruling of mine had called it dead weight); the other that a mutant dropping the parts still open at the budget left every row green. Both have rows.
- **The last fix pass** changed one thing outside tests and docs: `speed::levers_read`, one keying of the chart for reading and for halving. It went in on my read, with no further round: no count, digest or pinned value moved over `mesh`'s suite, and the 240 cells of "What moves" are the same.
- **The ε 1e-12 rows.** Ruled three times, the first on a premise I had not checked (that slow rows at 1e-12 run on every push; they run at the nightly). As merged, all seven run at every ε and the volume check alone stands down at 1e-12, on the measurement in the table above.

**Hosted on the merged head `784a8e9236b4`** (run 47562102273): every job green but `test (kernel)`, red on one row that is main's (`sweep` `self_intersection_proves_injectivity::a_flush_union_at_the_session_boxs_wall_holds` at ε 1e-12, annotated on this PR earlier; 14,152 of 14,152 at the default ε and at 1e-6, and its slow-set step 41 of 41), and `gate ok` with it. `test (app)` green in 29 minutes, the seven section-trim rows in its slow-set step. The head merged is that one plus a clean merge of main (`2c29c86cc51`, no file of this change's but one line of `.config/nextest.toml`'s filter) and the tracker commits below, merged without waiting for a fresh run.

**Tracker, as merged.** The unit and the three rows it answers are closed (`cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`, `a-torus-face-bounded-by-a-projected-spline-image-has-no-chord-bound`, `a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose`). `splice/the-teapots-spout-union-builds-and-the-montage-draws-it-apart` was parked on the first alone and is open. Of the seven reds on main listed above, six have rows; the seventh is filed here as `green/main-red-the-reader-census-meets-wedge-reachs-own-lexer`, with a note on ONEROUND's log. A note on GREEN's log gives what the seven section-trim rows add to the nightly's 1e-12 legs.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
