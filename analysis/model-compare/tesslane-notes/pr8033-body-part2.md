PART 2 of 3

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
