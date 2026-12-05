(projected-spline-trims implementer) FIX-PASS REPORT, PR 8033, the 20-item list (6d567f1f431).

HEAD: e9e285cdbf1461026eb3b0278fa0982b249eb377 on origin/tesslane/projected-spline-trims (ls-remote agrees). Merge base with main 1a07effb9f; main is 292 commits on, not merged again. No PR opened, no GitHub comment, no trailer.

TWO THINGS TO KNOW FIRST
- Your clippy red on 8ca6a0e4cd was mine (no clippy run on that commit). Cured at the head: `partial_cmp`; a span clear of the asked one is skipped, ends that do not compare refuse `NetUnbounded`, said at the site. That arm is unreachable (the domain check refuses a NaN ask; `max`/`min` drop a NaN knot end), so no row reds on it. Clippy over the touched crates now runs before each push.
- The slow rows at ε 1e-6 and 1e-12 and the eight mutants ran on 385c8242b9, three commits before the head. Those commits: one refusal arm in `net_stretches` (a restricted control whose bound is not certified refuses `NetUnbounded`), that comparison's spelling, one census roster line. Not re-run on the head (49 min at 1e-12). Everything else below is on the head.

PER ITEM
1. Done. The row is two rows (`an_analytic_arm_admits_a_spline_carriers_projected_row`, `an_analytic_arm_refuses_a_lines_projected_row_and_an_iso_line`); the PR body has the MAJOR under its own heading (the red, the arithmetic, the cure).
2. Done. Every one of the eight mutants now reds at least one static row of `speed_net_rows` (or `geom`'s row), without the search; table below.
3. Done. The false *Breaks if* is gone with the row it sat on; the uneven-net row and `geom`'s row hold the pairing (mutant 7).
4. Done. The search has a floor (3 in 4 asks answer; 93 in 100 do, the whole-box mutant answers 48 in 100) and lives in the house harness (`test_utils::fuzz`, seed logged, EFFORT dial, `gated_to!`), in the slow set (42 s on the head).
5. Done. `geom` `curves_speed_upper_bound::each_spans_bound_is_its_own`.
6. Built as ruled; measurement before the build is below. The coarse-net row is closed, the quarter parallel is a row with a stated factor (1.6, measured √2) at three ε, the refusal's arm is kept, `ThroughPole`'s doc is made true.
7. Done. No ε stand-down on `spline_section_trims`: 7 of 7 at ε 1e-6 (7 to 13 s each), at 1e-9 (58 to 191 s on the head), at 1e-12 (160, 469, 517, 625, 831, 1458, 1472 s; about 6 GB each, so two at a time on a 16 GB box). Timings in `.config/nextest.toml`.
8. Done. `span_speed_upper_bounds`' doc says what a poisoned piece gives; the `%` guard is gone with item 17.
9. Done. Header says three f64 decisions.
10. Done. No `NetUnbounded` for an empty overlap: an `assert!` that some part was read; the doc states closed overlap as a choice with its reason (the kink).
11. Done.
12. Done. The umbrella row says δ 2e-4, what `wall_probes` asserts.
13. Done. Retitled; the numbers in title and body agree.
14. Done. The cost is at `net_stretches`, marked measured (window median 18.5 ms / max 56 ms; restriction 22.8 / 77; about 10 ms at 184 controls, 170 ms at 2,937). No memo built.
15. Done. One sampler, `test_utils::rates::sampled`; callers state a channel's period. `speed_rows`' `projected`/`projected_charts` are the one image/charts spelling. `trimmed.rs`'s older sampler left (not this unit's).
16. Done. `ball` and `SECTION_DELTAS` have one home in `reach_probes`.
17. Done. `geom_core::spline::speed_pieces_by_span`, read by all three.
18. Done. `conic_speed`/`conic_levers`, `line_speed`/`line_levers`, `net_stretches`; `Stretch`, `Lever`, `over`. No `unreachable!`, nothing accepts a carrier it must not be given.
19. Done. Body in full at the end.
20. Filed: `sectarms/a-ball-across-a-cylinder-wall-scaled-a-hundredfold-passes-5-gb-in-the-boolean` (P2, as reported, unreproduced by the other review).
Also mine, not on the list: `certified_endpoint_census`'s roster line for `speed.rs` moved 38/4 to 42/6 and its note says which reads ask.

ITEM 6, MEASURED BEFORE THE BUILD (as sent then; restriction against the window)
- Search, 24,480 asks over drawn nets (degrees 1 to 5, repeated knots, rational weights, six charts, knot-ended and zero-width spans): window answers 20,614, restriction 22,725; neither under the image's true speed (least bound/true 1.0014).
- Quarter parallel at latitude 0°, 45°, 80°, at ε 1e-9, 1e-6, 1e-12: window refuses on the quarter, its middle fifth and a point; restriction answers each: azimuth 2.343 over the quarter (sampled 1.657; √2 from the mint's two pieces), 1.810 over the middle fifth, 1.657 at the point.
- Corpus, 20 bodies, 50 section half-edges: restriction 0.9953 to 1.0000 of the window on u, 0.9909 to 1.0000 on v; triangle counts identical in all 60 cells (δ 2e-2, 5e-3, 1e-3).
- Cost per ask: window median 18.5 ms, max 56 ms; restriction 22.8 ms, 77 ms.
- Not proved: that a part's restricted box inherits the mint's sector condition. Hence the kept refusal.

MUTANTS (eight, all caught; search seed pinned 0x5eed; on 385c8242b9)
| mutant | reds |
|---|---|
| whole net's box for every part | ring, uneven, quarter, through-axis, search (its floor) |
| one part only | ring, uneven, kink, search |
| a part's box is its neighbour's | kink, through-axis, search, `speed_rows::a_projected_images_bound_dominates_it_on_every_chart` |
| piece breaks not cut at | quarter (alone) |
| open overlap | kink, through-axis, search |
| last stretch's quotient for the largest | ring, uneven, search |
| a span's bound paired to another span (`geom`) | `each_spans_bound_is_its_own`, uneven, kink, search |
| ruled `v` off the first stretch | uneven, search |
One row deep: "piece breaks not cut at" is caught by the quarter row only.

WHAT RAN: the last section of the body, verbatim. In short: on the head, geom-brep whole 3267/3269, geom+geom-core+test-utils 2166/2171, topo chart completion 13/13, the 27 fast rows at three ε, mesh whole with slow set 577/577, tour walls+teapot 36/36, clippy, gates, lint, slow-set selftest. The seven reds are each red on 1a07effb9f alone (scratch worktree, 0 of 7 pass) and in no file this change touches. Not run: the whole workspace, `sweep`.

OPEN, YOURS TO RULE
- Main is 292 commits past the base; I have not merged it.
- ball × donut and teapot rows of the measured table are not re-read under the restriction.
- `.config/nextest.toml`'s comment gives 143 to 235 s for the 1e-9 rows (an earlier, busier run); the head's run read 58 to 191 s. Left as the slower figure.

THE PR BODY, IN FULL
=====
## A sphere, torus or cone face bounded by a spline section's projected image meshes

### The defect

A section between two quadrics in a general pose is a fitted spline, and on each analytic face its edge stores the chart's inverse applied to it (`Pcurve::Projected`, a net carrier). Two things stopped such a face:

- `mesh::chords::chart_image` refuses a projected image of a spline carrier on every analytic arm (`UnsupportedCurve`), so every cylinder × sphere, sphere × torus and cylinder × torus boolean in a general pose, and the tour's joined teapot, builds and does not mesh.
- Behind that refusal, `geom_brep::Pcurve::speed_bound` reads a projected net's lever (its distance from the chart's axis, origin or core circle) off the box of the WHOLE net's control points, whatever span is asked. A section loop that winds round the chart's axis has a box that reaches it: on the ball across a cylinder's wall the lever reads `7.6·10⁻¹⁴` (rounding) and the bound `2.510·10¹³` where the image moves at 21.07, and over a whole loop the lever is exactly 0 and the bound refuses. That refusal is typed `SphereTrimShape { ThroughPole }` for an image 0.09 m to 0.25 m from the pole axis, which is false of the body, and `UnsupportedCurve` on a torus.

Nothing past the chord pass was missing: with a chord count sized from the image's sampled speed (a probe that did not ship), every sphere, torus and cone face of the corpus below meshes with no change to the trimmed lane.

### The cure

- **`geom-brep`, `pcurve_cache/speed.rs`**: a net is read part by part (`net_stretches`). The asked span is cut at the net's knots and at the image's own piece breaks; each part reads its knot span's own `sup|C′|` over the lever of the box of the net RESTRICTED to that part (`projected::piece_controls` at `Interval`, the restriction the mint certifies an image's pieces with), the quotient in `Interval`; the bound per axis is the largest over the parts. The restriction's controls enclose the curve on the part, so each quotient holds there. A conic, a line and a net keep one formula (`Stretch`, `Lever`, `over`), and the carrier each arm handles is in its signature: `conic_speed`/`conic_levers`, `line_speed`/`line_levers`, `net_stretches`; nothing takes a `FramedCarrier` it must not be given. `Pcurve::speed_bound`'s signature is unchanged.
- **`geom`, `curves/nurbs.rs`**: `span_speed_upper_bounds` (new): each nonempty knot span's held ends and the max of its own pieces' `QuotientPiece::sup_norm`, rational nets included. It, `length_upper_bound` and `speed_upper_bound` read ONE pairing of pieces to spans, `geom_core::spline::speed_pieces_by_span` (new), as the second order's `accel_pieces_by_span` already did; the count-and-chunk pairing `length_upper_bound` carried, with its `%` guard, is gone.
- **`mesh`, `chords.rs`**: `chart_image` admits a spline's projected image. A line's stays refused. `trimmed.rs` is untouched.
- **Refusals keep their types.** A part whose restricted box still reaches the singular set reads `NoSpeedBound::ThroughSingularSet` (`ThroughPole` on a chart with singular rows, `UnsupportedCurve` on a torus): the curve passes through or within rounding of the axis there.

### What changed in review: the window box became the restriction

The reviewed head read the lever off each knot span's `p + 1` controls' box. That refuses a COARSE net wherever one span's controls box the axis, and types it `ThroughPole`: the textbook one-span rational quarter of a parallel of a sphere (which `step-import` mints as a `Curve3::Nurbs` edge) read "passes so near a chart pole" on the equator. The stage-1 ruling that left a coarse net only filed is superseded by this. Measured before building, the restriction against the window:

- A search of 24,480 asks over drawn nets (degrees 1 to 5, repeated knots, rational weights, six charts, knot-ended and zero-width spans): the window answers 20,614 and the restriction 22,725, neither with an ask under the image's true speed (least bound/true 1.0014).
- The quarter parallel at latitude 0°, 45° and 80°, at ε 1e-9, 1e-6 and 1e-12: the window refuses on the whole quarter, its middle fifth and a point; the restriction answers each: azimuth 2.343 over the quarter where the image moves at 1.657 (√2: the mint cuts the quarter into two pieces, each reaching ρ = r/√2), 1.810 over the middle fifth, 1.657 at the point.
- The corpus of fitted sections (20 bodies, 50 section half-edges on sphere, torus and cone faces): the restriction is never above the window's bound (0.9953 to 1.0000 of it on u, 0.9909 to 1.0000 on v), and the triangle count of every body at δ 2e-2, 5e-3 and 1e-3 is the same in all 60 cells.
- Cost per ask: window median 18.5 ms, max 56 ms; restriction 22.8 ms and 77 ms (1,143 controls at the largest). Both are dominated by rebuilding the whole net's interval speed pieces on every ask, linear in the controls (about 10 ms at 184, 170 ms at 2,937); no memo is built, and the number stands at `net_stretches`.

**Not proved**: that the restricted box of a part (a piece ∩ a knot span ∩ the asked span) inherits the mint's sector condition (each piece's radial hull in an open half-plane) at every scalar. So the refusal's arm for a part that still reaches the singular set is kept as a refusal with its reason at the site, not made unreachable.

### What moved, and why no other face can

`Pcurve::speed_bound` has one production reader, `mesh::chords::FaceLattice::speeds`. Before this change no production path read a projected NET's bound: `chart_image` refused it on the analytic arms and `spline_image` refuses every projected image on the spline arm. So the faces whose bytes move are the faces that did not mesh at all: those with a projected-spline boundary. The conic and line arms read the same closed forms through the same quotient. That argument is from the one reader; the per-patch DIFFERENTIAL was supplied by the two reviews, each apart (over `mesh`, and one over `sweep`'s ci set): only the two `quadric_pair_sections` rows and the new rows differ from the base. `mesh`'s golden and digest rows pass unchanged.

### Measured (ε 1e-9; δ 2e-2, 5e-3, 1e-3, 2e-4)

The bound against a 20,000-point sample of the image's speed, `(s_u, s_v)`; "window" is the reviewed head's reading:

| image | before | sampled | window | now |
|---|---|---|---|---|
| sphere, ball across a cylinder's wall | 2.5e13, or refused | 21.067, 6.320 | 21.075, 6.380 | 21.068, 6.340 |
| sphere, the ball's chart turned | refused | 7.412, 3.529 | 7.486, 6.493 | 7.429, 6.399 |
| sphere, a thin rod round the pole | refused | 14.954, 4.002 | 14.954, 4.704 | 14.954, 4.681 |
| torus, donut × rod | 1.377, 36.99 | 1.090, 4.292 | 1.094, 4.344 | 1.091, 4.309 |
| cone, cone × rod | 5.953, 1.193 | 5.927, 1.193 | 5.963, 1.202 | 5.953, 1.193 |
| sphere, ball × donut | refused | 9.902, 5.037 | 9.933, 5.102 | not re-read |
| torus, ball × donut | refused | 6.281, 12.59 | 6.375, 12.88 | not re-read |
| torus, the teapot | refused | 0.162, 6.318 | 1.269, 6.625 | not re-read |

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
- `a_net_round_the_axis_reads_each_parts_own_lever`: a flat ring of 384 controls round the axis, 0.29 from it; on every chart with an axis the azimuth bound is within 1.1 of its sampled speed (measured 1.03) and dominates on both axes.
- `an_uneven_nets_bound_dominates_on_every_asked_span`: a rational quadratic of five spans (one knot doubled) whose speeds and distances from the axis differ by an order between spans, on six charts over seventeen asks; the bound dominates the sampled image and at least 80 of the 102 asks answer.
- `a_span_on_or_ending_at_a_kink_reads_both_sides`: a two-leg polyline, slow then fast; a span of no width on the knot and spans ending on it answer for the fast leg (the curve's derivative at the knot is that side's), and a span short of the knot answers for the slow leg alone.
- `a_net_through_the_axis_refuses`: a segment through the axis refuses `ThroughSingularSet` over the whole, over a hair about the crossing and at the point, and answers clear of it.
- `a_rational_quarter_of_a_parallel_is_bounded_across_its_piece_break`: the quarter on the equator and at 45°, through `chart_pcurve` at the run's ε: the bound answers over the quarter and its middle fifth, dominates, and reads within 1.6 of the sampled azimuth speed (measured √2).

`geom-brep`, `pcurve_cache::speed_net_search` (slow set, 44 s): `a_drawn_nets_bound_dominates_the_chart_maps_derivative_on_every_asked_span`, the reviewers' search in the house harness (`test_utils::fuzz`: seed logged and replayable, the EFFORT dial, `gated_to!`): 120 drawn nets, six charts, about thirty asks each; the bound is at or above the chart map's derivative at 601 points of each answered ask, refuses only at a singular set, and at least 3 in 4 asks answer (93 in 100 do; the whole net's box answers 48 in 100).

`geom`, `curves_speed_upper_bound::each_spans_bound_is_its_own`: `span_speed_upper_bounds` on the uneven net at `Interval`: one entry per nonempty span in ascending order, its ends its own knots; each bound at or above the speed sampled inside its span and within 1.5 of it, at most the whole domain's, which is the largest of them; a span's length bound at most its bound times its width.

Eight mutants against those rows (all rows of `speed_net_rows`, the search, `speed_rows`, and the `geom` row; seed pinned for the search):

| mutant | reds |
|---|---|
| the whole net's control box for every part | the ring, the uneven net, the quarter, through-the-axis, the search (its floor) |
| one part only | the ring, the uneven net, the kink, the search |
| a part's box is its neighbour's (replaces "the control window one off, down") | the kink, through-the-axis, the search, and the older `speed_rows::a_projected_images_bound_dominates_it_on_every_chart` |
| the image's piece breaks not cut at (replaces "the control window one off, up") | the quarter |
| an open overlap (`lo < hi`) | the kink, through-the-axis, the search |
| the last stretch's quotient for the largest | the ring, the uneven net, the search |
| a span's bound paired to another span (`geom`) | `geom`'s `each_spans_bound_is_its_own`, the uneven net, the kink, the search |
| a ruled chart's `v` off the first stretch's speed | the uneven net, the search |

The two window-one-off mutants no longer exist as such: there is no window. What replaces them is a part reading another part's box, and a part not cut where the image's pieces are.

**The overlap is closed, and that is not equivalent to open.** One review showed open and closed agree on spans of nonzero width for the chord rule; the search disagrees pointwise, and so do I now: at a kink the curve's derivative AT the knot is one side's, so a span that ends on a kink and reads only its own side is under the image's speed at its last point (a draw of the search caught exactly that when I tried the open form for nonzero spans). A knot span touched at one point therefore gives a part of no width: its speed over the lever of that point. The kink row holds both that and the zero-width ask.

`mesh`:
- `chords::tests::an_analytic_arm_admits_a_spline_carriers_projected_row` and `…refuses_a_lines_projected_row_and_an_iso_line` (above).
- `reach_probes::a_sphere_face_bounded_by_a_spline_section_meshes` (was `…_refuses_in_the_chord_pass`): the wall pose's ∩ and ∪ mesh at four δ, and every section half-edge on the sphere face has a bound at or above its sampled speed and within 1.1 of it on both axes. This is what `a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose` asked.
- `quadric_pair_sections`: `a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin` and `a_ball_and_a_rod_against_a_donut_build_on_periodic_loops` answer `Meshed` at four δ where they pinned the refusal; `Meshed` there now also holds winding and sampled distance.
- `spline_section_trims` (new, seven rows, each a pair's six ops built once and read at four δ through `reach_probes::got`: closed, wound, the body's volume enclosed, within δ): the ball inside and outside the wall, the turned ball (a whole loop round the pole axis: the image that read `ThroughPole`), a thin rod by and round a ball's pole, cone × rod, cone × ball. In the slow set. They carry no ε stand-down: all seven pass at every ε. Wall clock per row: ε 1e-6, 7 to 13 s; ε 1e-9, 58 to 191 s (the final head, three at once); ε 1e-12, 160 to 1,472 s (160, 469, 517, 625, 831, 1,458, 1,472) and about 6 GB each, so more than two at once is killed by a 16 GB box's memory limit, which is a kill and not a red.
- One sampler: `test_utils::rates::sampled` (the caller states a channel's period), read by `speed_rows`, `speed_net_rows` and the reach row; the ball and the four δ have one home in `reach_probes`. `trimmed.rs`'s older hand-rolled sampler is not this unit's and is left.

The tour: `teapot::wall_probes` asserts the joined pot's mesh closed and wound at the scene's δ 2e-4 where it pinned wall 2's refusal.

### The merge of main, and the teapot's two walls

Main meanwhile pinned teapot wall 3 (the lofted spout ∪ the vessel builds at ε 1e-6 and 1e-9 and does not mesh, on the section edge's projected spline image on the belly's sphere) on the row this change closes. Measured on the merged tree with main's pin left in place, both wall tests panicked "NO LONGER REFUSES": the pot with its spout meshes. So wall 3's mesh pin retires as wall 2's does: `teapot::wall3_probe` asserts at ε 1e-6 and 1e-9 that the joined pot's mesh at δ 2e-4 exists, is closed and is wound (`teapot::joined_pot_meshes`, shared with the handle's), `sphere_trim_unmeshed` is gone, and wall 3's 1e-12 stop in the join is main's and untouched. The scene has two unions, cup ∪ handle and cup ∪ spout; no node joins all three, so a pot with handle AND spout is not measured. The montage still draws both apart (`splice/the-teapots-handle-union-meshes-and-the-montage-draws-it-apart`, filed; `splice/the-teapots-spout-union-builds-and-the-montage-draws-it-apart`, noted): shipping the unions moves rendered frames and is not done here.

### What still refuses

- **A rod's wall 1e-4 m from a ball's pole, the unions, at δ 2e-2** (and 1e-6 m at 2e-2 and 5e-3): `FoldedTriangle` from the trimmed lane's winding census, a triangle of boundary points only. It is not this boundary's: on a scratch merge of PR 7573 (`tesslane/join-split`) the 1e-4 cell meshes at 2e-2 (1006 triangles, closed, wound, 0.452δ). No row here; it waits on that PR.
- **A part of a net whose restricted box reaches the singular set** (`ThroughSingularSet`): a curve through or within rounding of the axis (`a_net_through_the_axis_refuses`). No body was built that reads it (a rod's wall 1e-6 m from the pole meshes; 1e-7 m refuses in the boolean's section), so at the mesh the map to `ThroughPole` is held by the existing conic rows, not by a built body with a net.
- A projected LINE image on an analytic arm; a sphere edge past the arm's per-edge chord budget; `OutsideDomain`, `NetUnbounded`: as before.
- The uniform schedule's cost near a pole is unchanged (58 chords of a half loop where the latitude asks 18; 3,592 of one arc 7.7e-4 m from the axis, 28 s at δ 2e-4): noted on `a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm`.

### The class, swept

The shape: a bound over a span read off a whole net. Swept `speed_upper_bound()`, `domain_hull`/`derivative_domain_hull` and `.control()` folded into a box, hull, lever or floor, over `geom-brep`, `mesh` and `topo` production code:

- `speed.rs`, the whole net's control box as a lever: fixed (this change).
- `speed.rs` `general_speeds` (`derivative_domain_hull` for a sub-range): not this unit; a speed over-bound by the image's fastest stretch, stated in its doc, never a lever.
- `topo` `ring_path.rs` (`metered_sup(span, speed_upper_bound())`), `props/quad_lane.rs` (`speed_upper_bound().to_meters(span)`), `shell.rs`, `offset_derive.rs`; `geom-brep` `extent.rs`, `pcurve_cache.rs`: the whole net's SPEED times a span, an over-bound of a length by at most the ratio of the fastest stretch to the span's own; not a lever, cannot collapse. Not this unit. (Dispositioned from the matching lines, not from reading each caller's use.)
- `spline_incidence.rs` `shadow_box(chart.control())`, `extent.rs` `farthest_pair(net.control())`, `pcurve_cache.rs` `point_hull(image.control())`: enclosures read as upper extents, not as a distance from a singular set. Not this class.
- The pairing of pieces to spans by count: `length_upper_bound` (fixed here, on `speed_pieces_by_span`). The `accel` twins already read `accel_pieces_by_span`; `speed_upper_bound` and `accel_upper_bound` take the flat pieces, which need no pairing.

What the patterns cannot match: a lower bound on a distance read off a box minted elsewhere and passed in (an `Aabb`, a cached hull, `projected.rs`'s piece and part boxes). That gap was not searched.

### Tracker

- `a-sphere-or-torus-face-a-spline-section-bounds-meshes`: corrected in place (it cited four functions not in the tree and an arm that was not missing), `review`.
- `a-torus-face-bounded-by-a-projected-spline-image-has-no-chord-bound`, `a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose`, and the sphere half of `cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`: `review`, with their numbers. A cone face bounded by a spline section meshes too; a cone face bounded by a CONIC section is not touched.
- Filed: `tesslane/a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed` (P3); `splice/the-teapots-handle-union-meshes-and-the-montage-draws-it-apart` (P1); `sectarms/a-ball-across-a-cylinder-wall-scaled-a-hundredfold-passes-5-gb-in-the-boolean` (P2: one reviewer's report, unreproduced by the other, filed as reported).
- Filed and closed in this change: `tesslane/a-coarse-spline-round-a-chart-axis-has-no-speed-bound` (the restriction is its cure; what is left is said there); `splice/the-tours-wall-registry-rows-are-never-run` (main mounted the check; it then caught this branch's umbrella header one row stale, which is fixed).
- `splice/curved-demo-joins-build`: teapot wall 2's stop and wall 3's mesh stop retired from its table and `blocked_on`.

### What ran, on which tree

Head `e9e285cdbf14`, on a merge base with main of `1a07effb9f` (main has moved 292 commits since; not merged again).

On the head itself:
- `geom-brep`, the whole suite with its slow set: 3,267 of 3,269 pass. The two reds are main's (below).
- `geom`, `geom-core`, `test-utils`: 2,166 of 2,171. The five reds are main's (below).
- `topo` `m6_3_chart_completion`: 13 of 13.
- The fast rows of the unit (`speed_net_rows`, `speed_rows`, `each_spans_bound_is_its_own`, `an_analytic_arm*`; 27 rows) at ε 1e-9, 1e-6 and 1e-12: all pass at each.
- `mesh`, the whole suite with its slow set, ε 1e-9: 577 of 577.
- The tour, `walls::` and every `teapot` row (36, the three wall probes among them): 36 of 36. Tour clippy clean.
- `cargo clippy --all-targets --all-features -- -D warnings` over `geom-core`, `geom`, `geom-brep`, `mesh`, `test-utils`: clean. `scripts/run-gates.sh`: exit 0. `work.py lint`: ok. `slow_set.py --selftest`: ok.

On an earlier head of the fix pass (`385c8242b9`; the three commits since change one refusal arm in `net_stretches`, its comparison's spelling, and a census roster line):
- `spline_section_trims` at ε 1e-6 (7 of 7) and ε 1e-12 (7 of 7, two at a time). Not re-run on the head: 49 minutes at 1e-12.
- The eight mutants, each caught by the rows in the table.

Not run: the workspace-wide suite; `sweep`; the ball × donut and teapot rows of the measured table under the restriction ("not re-read").

Seven reds on the head that are main's, each red on `1a07effb9f` alone (a scratch worktree of it, the same seven rows, 0 of 7 pass) and none in a file this change touches:
- `geom-brep` `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`
- `geom-brep` `m5_pr7_ssi::a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall`
- `geom` `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`
- `geom-core` `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
- `geom-core` `sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these`
- `test-utils` `hand_written_impl_census::every_hand_written_walk_is_held_to_its_declaration`
- `geom-core` `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`: red on main for `geom-core/src/lift.rs` and `topo/src/injective.rs`. This change moved `speed.rs`'s count in the same roster (38 reads, 4 asking, to 42 and 6: `net_stretches` asks `is_certified()` of every bound it reads) and its entry says so; with that, the row's remaining difference is main's two files.

**A clippy red of this change's own, cured**: the push before the head (`8ca6a0e4cd`) failed hosted clippy at `speed.rs`, `if !(lo <= hi)` (`neg_cmp_op_on_partial_ord`); I had not run clippy on that commit. It is a `partial_cmp` now: a span clear of the asked one is skipped and ends that do not compare refuse `NetUnbounded` (unreachable past the domain check and `max`/`min`, and said so at the site).
