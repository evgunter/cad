(projected-spline-trims implementer) REPORT 2, part B of B: THE PR BODY, the remaining changed sections, verbatim.

=====
### Rows, each with what breaks it

`geom-brep`, `pcurve_cache::speed_net_rows` (fast, static):
- `a_net_round_the_axis_reads_each_parts_own_lever`: a flat ring of 384 controls round the axis, 0.29 from it; on every chart with an axis the azimuth bound is within 1.1 of its sampled speed and dominates on both axes.
- `an_uneven_nets_bound_dominates_on_every_asked_span`: a rational quadratic of five spans (one knot doubled) whose speeds and distances from the axis differ by an order between spans, on six charts over seventeen asks; the bound dominates and at least 80 of the 102 asks answer.
- `a_span_on_or_ending_at_a_kink_reads_both_sides`: a two-leg polyline, slow then fast; a span of no width on the knot and spans ending on it answer for the fast leg, and a span short of the knot for the slow leg alone.
- `a_net_through_the_axis_refuses`: a segment through the axis refuses `ThroughSingularSet` over the whole, over a hair about the crossing and at the point, and answers clear of it (0.005 s before the halving, 0.014 s with it).
- `a_rational_quarter_of_a_parallel_is_bounded_at_every_turn`: the quarter on the equator, at 45° and on a cylinder's rim, started at fifteen turns (the table's and others), through `chart_pcurve` at the run's ε: within 1.2 of the sampled azimuth speed (measured 1.082 at every turn, `1/cos(π/8)`).
- `a_quarter_round_a_torus_tube_is_bounded_at_every_phase`: the meridian quarter at the same fifteen starts, minor 0.3 and 0.05: within 1.7 of the sampled tube speed (measured 1.27 to 1.56), and dominated on both channels.
- `an_arc_by_a_pole_is_halved_until_each_parts_lever_is_its_own`: a great-circle arc 0.03 from the pole at three turns, within 1.5 (measured 1.16 to 1.21; 66 at a depth of 2).
- `an_arc_two_thousandths_from_a_pole_reads_alike_at_every_turn`: the arc the hosted search drew, written out, at eight of its turns: sound at each, and 1.2 apart at most (measured 1.086; 1.718 at a depth of 6).
- `a_net_along_a_torus_core_circle_refuses_within_its_budget`: a hand-built image of the core circle on its own torus's chart refuses `ThroughSingularSet`, held by the clock: 2 s, against 5 ms within the budget and 18.7 s without it (the restriction count has no reader a test can ask).
- `a_net_beside_a_torus_core_circle_spends_its_budget_and_is_bounded`: the same quarter a thousandth above the core's plane spends its budget (519 restrictions, counted) and still reads a sound bound, its azimuth within 1.2.
- `a_net_at_the_ends_of_the_floats_range_refuses`: controls at ±1e308, and weights 600 orders apart, refuse `NetUnbounded` on every chart.

`geom-brep`, `pcurve_cache::speed_net_search` (slow set; `test_utils::fuzz`, seed varying and replayable):
- `a_drawn_nets_bound_dominates_the_chart_maps_derivative_on_every_asked_span` (42 s): 120 drawn nets, six charts, each image cut into one to six pieces at drawn parameters that are no knot of the net's, about thirty asks; the bound is at or above the chart map's derivative at 601 points of each answered ask, refuses only at a singular set, and at least 19 in 20 asks answer (99 in 100 do: 24,316 of 24,480; 92 in 100 before the halving; 48 in 100 on the whole net's box).
- `a_drawn_arcs_bound_holds_at_every_turn_of_the_chart_frame` (6 s): 400 drawn conic arcs on the sphere and the cylinder at 24 turns each: sound at every turn, and within the halving factor between turns.
- `a_drawn_meridian_arcs_bound_holds_wherever_it_sits_round_the_tube` (9 s): 600 drawn meridian arcs of a torus at 24 placings each: sound on both channels at every placing (this row is the tube lever's soundness holder), and within the halving factor between placings.

`geom`, `curves_speed_upper_bound::each_spans_bound_is_its_own`: `span_speed_upper_bounds` on the uneven net at `Interval`: one entry per nonempty span in ascending order, its ends its own knots; each bound at or above the speed sampled inside its span and within 1.5 of it, at most the whole domain's.

**Mutants** (21, on `a8ea845311`, the commit before the docs and one row of the budget's conditions; search seed 0x5eed), each with every row that reds:

| mutant | reds |
|---|---|
| the whole net's control box for every part | ring, uneven, through-the-axis, quarter, tube quarter, both pole arcs; both spread searches (the nets search was stopped after ten minutes under this mutant) |
| one part only | ring, uneven, kink, through-the-axis, both pole arcs; nets search, arcs search |
| a part's box is its neighbour's | kink, through-the-axis, the arc by a pole, `speed_rows::a_projected_images_bound_dominates_it_on_every_chart`; nets search, arcs search |
| each stretch given the NEXT stretch's levers (the review's spelling) | the nets search ONLY |
| a part reads the first part's restriction | the arc two thousandths from a pole; nets search, arcs search |
| a half reads its parent's range | quarter, tube quarter, both pole arcs; arcs search, meridian search |
| a half reads its sibling's | uneven, through-the-axis, both pole arcs; nets search, arcs search |
| no part halved | quarter, tube quarter, both pole arcs; all three searches |
| no hull lever | quarter, the arc two thousandths from a pole |
| the depth at 2 | both pole arcs; arcs search |
| the depth at 6 | the arc two thousandths from a pole ONLY |
| no tube halving | tube quarter; meridian search |
| the tube halving reads ρ only | tube quarter ONLY |
| no budget | the core-circle row (by its clock) ONLY |
| a span's speed that is not finite or certified is read | the range's-ends row ONLY |
| an open overlap | kink, through-the-axis; nets search |
| the last stretch's quotient for the largest | ring, uneven, both pole arcs; nets search, arcs search |
| a span's bound paired to another span (`geom`) | `geom`'s row, uneven, kink; nets search |
| a ruled chart's `v` off the first stretch's speed | uneven; nets search, arcs search |
| **a restricted control that does not certify is boxed** | **SURVIVES.** No net the constructors admit was found to reach the arm (controls at ±1e308 and weights 600 orders apart refuse at their span's speed first; subnormal weights box soundly). It is kept as the hull lever's premise and says so at the site. |
| **the image's piece breaks not cut at** | **SURVIVES.** With parts halved to depth 20 no row, no search and no cell of the fitted corpus reads the difference (the corpus's 58 bounds are bit-identical without the cuts). It reddened the quarter row before the halving and the arcs search at depth 6. See "For the reviewers". |

A further mutant I proposed and then removed the code for: "halving on the box's ρ upper bound only" survived every row, because a farthest-control bound on ρ changed no bound, only how often a part halves. That refinement is not in the tree, and every number here is the shipped variant's.

**The overlap is closed.** Which statement each form is true of: for the chord rule on a span of nonzero width, open and closed agree. Pointwise, with the derivative at a knot read on the far side, and on an ask of no width, only closed holds: a knot span touched at one point gives a part of no width, its speed over the lever of that point. The documented contract is the pointwise one, and the kink row holds it.

`mesh`:
- `chords::tests::an_analytic_arm_admits_a_spline_carriers_projected_row` and `…refuses_a_lines_projected_row_and_an_iso_line` (the MAJOR, above).
- `reach_probes::a_sphere_face_bounded_by_a_spline_section_meshes` (was `…_refuses_in_the_chord_pass`): the wall pose's ∩ and ∪ mesh at four δ, and every section half-edge on the sphere face has a bound at or above its sampled speed and within 1.1 of it on both axes.
- `quadric_pair_sections`: `a_ball_across_a_cylinder_wall_builds_on_one_loop_and_its_arcs_rejoin` and `a_ball_and_a_rod_against_a_donut_build_on_periodic_loops` answer `Meshed` at four δ where they pinned the refusal.
- `spline_section_trims` (new, seven rows, each a pair's six ops built once and read at four δ: closed, wound, the body's volume enclosed, within δ). All seven run at ε 1e-9 and 1e-6; at ε 1e-12 three run (the turned ball, the ball outside the wall, the cone against a ball) and four stand down at their top saying so, each with what it took when it last passed there (ruled: 94 minutes of rows on every push and a nightly shard past its cap; the schedule is `tesslane/four-section-trim-rows-are-not-run-at-eps-1e-12`, P3). In the slow set, and in a nextest test group of two in the `ci` profile (`section-trims`): a row holds up to 6.5 GB at ε 1e-12, reached inside its booleans, so two at once fit a 16 GB machine and three do not. Per row at ε 1e-12, wall clock as build + `tessellate` + the row's own checks (winding, the enclosed volume, sampled distance), and peak:

  | row | wall | build | tessellate | checks | peak |
  |---|---|---|---|---|---|
  | the turned ball | 171 s | 55 | 9 | 98 | 0.5 GB |
  | the ball outside the wall | 461 s | 110 | 8 | 334 | 6.5 GB |
  | cone × ball | 548 s | 150 | 19 | 360 | 6.3 GB |
  | a thin rod round the pole | 607 s | 157 | 10 | 429 | 3.6 GB |
  | the ball inside the wall | 849 s | 189 | 10 | 640 | 5.3 GB |
  | a thin rod by the pole | 1,482 s | 440 | 14 | 1,012 | 3.4 GB |
  | cone × tilted rod | 1,543 s | 400 | 8 | 1,128 | 4.1 GB |

  So about a quarter of a row is the booleans and three quarters its own checks, and the memory is the booleans'. At ε 1e-9 the same rows take 67 to 229 s (build 19 to 46 s, peaks 0.2 to 0.9 GB); at 1e-6, 7 to 13 s. All seven passed at ε 1e-12 on the final code on 2026-12-05, before the four were stood down there.
- One sampler: `test_utils::rates::sampled`, read by `speed_rows`, `speed_net_rows`, the searches' spread rows and the reach row. Two exceptions, each left: `trimmed.rs`'s older hand-rolled sampler (not this unit's), and `rate_rows.rs`'s `slope`, which is not a sampler of a largest speed but one chord's slope checked against a box per chord. The search's `true_speed` (the chart map's derivative at a point) is a second truth beside the sampled chord slopes and says so. The six charts have one spelling, `rate_rows::charts_about`.

The tour: `teapot::wall_probes` asserts the joined pot's mesh closed and wound at the scene's δ 2e-4 where it pinned wall 2's refusal.

=====
### What still refuses  [ONE bullet replaced; the others unchanged]

- **A part of a net that still reaches the singular set after its halvings** (`ThroughSingularSet`): a curve through or within rounding of the axis (`a_net_through_the_axis_refuses`), or along a torus's core circle (`a_net_along_a_torus_core_circle_refuses_within_its_budget`). [the bullet's remaining sentences, "No body was built that reads it …", unchanged]

### Measured and not cured  [NEW, after "What still refuses"]

- **The lever form's own looseness** (filed P3, `a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed`). With the lever no longer following the frame, what is left on 3,000 minted conic arcs (28,434 asks) is a bound up to 176.7 times the image's azimuth speed and 496 times its second channel's: a short sub-span charged its knot span's whole `sup|C′|` in a channel the carrier barely moves along there (the worst: a sub-span 0.04 of a knot span of a 153° arc of a small circle, azimuth 0.038, bound 6.68). The median is 1.43.
- **The sphere's latitude channel** reads 8.69 times the image's at most over 600 small circles at 24 turns: three spans of 35.7° of a circle whose latitude barely moves (0.065) against a bound of 0.567. The same cause; its spread over turns is 1.285.
- **The cone's azimuth** reads 21.3 times the image's at most on tilted sections near the apex (a 45.5° span of an ellipse tilted 0.89 of the cone's own slope). The same cause; its spread over turns is 1.335.
- **The spread over turns is measured, not proved** (filed P3, with the band and depth tables).
- **Subnormal weights**: a quadratic with weights `5e-324, 1e-323, 5e-324` refuses `ThroughSingularSet` for a curve half a unit from the axis: its restricted controls round to a box that reaches the axis. Sound, and a false cause; not chased (no door mints such weights).
- **The per-span speed table is rebuilt on every ask** where the second order's is memoised (filed P3, `a-nets-speed-table-is-rebuilt-on-every-ask`, with the cost).
- **The booleans at ε 1e-12** hold up to 6.5 GB and take up to 15 times their time at 1e-9 on these pairs (on `sectarms`' ×100 row, with the table; whether that report is this was not checked).

### For the reviewers: two things I decided and one I did not  [NEW]

- **The spread rows' allowance is 2.0** (above): the halving factor, in place of 1.5 and 1.7, which were fitted to the seeds I had run.
- **The budget of restrictions** (512) is an addition the rulings did not ask for: at depth 20 an unguarded part that stays wide costs `2²⁰` restrictions (18.7 s on a hand-built image of a torus's core circle).
- **The image's piece breaks are still cut at, and no row can see it.** The mutant that drops the cut survives every row, both searches at seed 0x5eed and the fitted corpus bit for bit. The cut is NOT removed here (ruled): it is the reviewed design, the mint certifies its sector condition on exactly those pieces, and every measured number here was taken with it. It is scheduled as `tesslane/a-projected-nets-parts-are-cut-at-piece-breaks-no-row-reads` (P4): delete it with the surveys re-run, or find the row that reads it.

=====
### The class, swept  [ONE bullet added after the first; the rest unchanged]

- `speed.rs`, a box in the chart's fixed frame standing for a part's distance from a singular set (the delta review's class): the axis lever reads the hull and halves; the torus's tube lever halves; the origin lever reads the hull in space. Measured on each lever with a family at turns (above); the conic's and the line's levers are closed forms and read no box.

=====
### Tracker

- `a-sphere-or-torus-face-a-spline-section-bounds-meshes`: corrected in place (it cited four functions not in the tree and an arm that was not missing), `review`.
- `a-torus-face-bounded-by-a-projected-spline-image-has-no-chord-bound`, `a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose`, and the sphere half of `cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`: `review`, with their numbers. A cone face bounded by a spline section meshes too; a cone face bounded by a CONIC section is not touched.
- `tesslane/a-coarse-spline-round-a-chart-axis-has-no-speed-bound`: filed and closed in this change. It states the cure as it now is (restriction, hull lever, halving to 20 on both levers, the budget), the turned-quarter table before and after, and the 300-seed worsts. The earlier text of this PR said the restriction "answers each" pose of the quarter; it answered one.
- Filed: `tesslane/the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved` (P3); `tesslane/a-nets-speed-table-is-rebuilt-on-every-ask` (P3); `tesslane/a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed` (P3, with the conic-arc numbers added); `splice/the-teapots-handle-union-meshes-and-the-montage-draws-it-apart` (P1); `sectarms/a-ball-across-a-cylinder-wall-scaled-a-hundredfold-passes-5-gb-in-the-boolean` (P2: retitled, "unreproduced" out, the ε 1e-12 table of both reviewers and this run added).
- Filed, the rulings' schedule rows: `tesslane/four-section-trim-rows-are-not-run-at-eps-1e-12` (P3); `tesslane/a-projected-nets-parts-are-cut-at-piece-breaks-no-row-reads` (P4: the surviving mutant); `tesslane/subnormal-weights-read-through-singular-set-off-the-axis` (P4).
- Filed and closed in this change: `splice/the-tours-wall-registry-rows-are-never-run` (main mounted the check; it then caught this branch's umbrella header one row stale, which is fixed).
- `splice/curved-demo-joins-build`: teapot wall 2's stop and wall 3's mesh stop retired from its table and `blocked_on`.

=====
### What ran, on which tree

Head `70bacbec5e89`: `e9e285cdbf14` (the reviewed head), main merged at `1c22b9c7ec` (441 commits, no conflicts), the delta review's cure and fixes, then main merged again at `56e1786ff6` (two conflicts: the one long `ci` filter line of `.config/nextest.toml`, resolved to main's line with this change's one rename in it, no name main removed brought back; and a tracker row both sides appended to, both sections kept, this change's first), and the stand-down of four rows at ε 1e-12. Earlier pushes went out because the container's stop hook requires a pushed tree (`7a7d591ff3b2` the first merge alone, `c91180539a2c`, `24cb41990c5a`, `7ebb57406d45`); hosted reds on those that were this change's own, each cured here: a `bracket-mid-by-hand` gate red (two midpoints spelled by hand in `speed.rs`, now on `geom::bracket_mid` and `geom::mid_param`), and the turn-spread search red at a seed (the depth, above). Before those, `8ca6a0e4cd` failed hosted clippy (`neg_cmp_op_on_partial_ord`), cured at `e9e285cdbf14`.

On the head's tree after the second merge: clippy over the five crates clean; `scripts/run-gates.sh` exit 0; `work.py lint` ok; `slow_set.py --selftest` ok; no conflict marker in the tree; the unit's rows and three searches (43 pass); `mesh`, the whole suite with its slow set, ε 1e-9: 590 of 590; `spline_section_trims` 7 of 7 at ε 1e-6 and 1e-9, and at 1e-12 the four stood-down rows say so. The three kept rows were NOT re-run at 1e-12 after the second merge, which touches no boolean code; they and the other four passed there on `7d8748d4ff`, as below.

On `7d8748d4ff`, the last commit that touches kernel code before the second merge:
- `geom-brep`, the whole suite with its slow set: 3,275 of 3,277. The two reds are main's (below).
- `geom`, `geom-core`, `test-utils`: 2,169 of 2,174. The five reds are main's (below).
- `topo` `m6_3_chart_completion`: 13 of 13.
- The unit's fast rows (`speed_net_rows`, `speed_rows`, `rate_rows`, `each_spans_bound_is_its_own`, `an_analytic_arm*`; 43 rows) at ε 1e-9, 1e-6 and 1e-12: all pass at each. The three searches at each ε: pass.
- `mesh`, the whole suite with its slow set, ε 1e-9: 577 of 577. No golden, digest or pinned count moved.
- `spline_section_trims` at ε 1e-6: 7 of 7. At ε 1e-12: 7 of 7, two at a time, on this code with a timing print added to the row's helper for the split above (the print taken out again; no other difference).
- The tour, `walls::` and every `teapot` row: 36 of 36 (the three wall probes among them). Tour clippy clean.
- `cargo clippy --all-targets --all-features -- -D warnings` over `geom-core`, `geom`, `geom-brep`, `mesh`, `test-utils`: clean. `scripts/run-gates.sh`: exit 0. `work.py lint`: ok. `slow_set.py --selftest`: ok.

On `a8ea845311`, two commits earlier (the commits since add docs, the row of a part that spends its budget, and config and tracker text; no line of `speed.rs`'s code): the 21 mutants.

Surveys (300 seeds; the band table and the restriction counts) ran on the depth-20 code with a counter added and removed. The fitted corpus's bounds and cells ran on a temporary probe in `mesh`, not shipped.

Not run: the workspace-wide suite; `sweep`; a body with a face bounded by a one-span rational conic edge; the seven main reds on `56e1786ff6` (shown on `1c22b9c7ec`).

Seven reds on `7d8748d4ff` that are main's, each red on `1c22b9c7ec` alone (a scratch worktree of it, the same seven rows, 0 of 7 pass) and none in a file this change touches:
- `geom-brep` `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`
- `geom-brep` `m5_pr7_ssi::a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall`
- `geom` `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`
- `geom-core` `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
- `geom-core` `sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these`
- `test-utils` `hand_written_impl_census::every_hand_written_walk_is_held_to_its_declaration`
- `geom-core` `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`: red on main for `geom-core/src/lift.rs`, `geom-core/src/interval.rs` and `topo/src/injective.rs`. This change's own line in that roster (`speed.rs`, 38 reads of which 4 ask, to 52 and 13) is true of the tree.

END OF THE BODY. Two honest gaps in it to know of: after the second merge I did not re-run geom-brep whole, geom, geom-core or test-utils (only the unit's rows, the searches and mesh whole), so whether the seven main reds are still seven on 56e1786ff6 is not shown; and the through-the-axis row's "0.014 s" is from the final verification run's listing, not a separate timing.
