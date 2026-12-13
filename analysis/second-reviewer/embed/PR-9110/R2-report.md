
## REVIEW — PR 9110

REVIEW — PR 9110 `embed/corner-order-up` @ 79b73784fd (base 3b6b60477e), FULL (claims + style lane)
Probe branch: `embed/corner-order-up-review-b6b71a` (3fade838d4; no PR). Two probe rows + the mutant/instrument scripts (review/corner-order-up/).

## Verdict: APPROVE-WITH-FIXES
No MAJOR. The order-two argument is sound at the site, the witness reproduces, and every author mutant I re-ran goes red on the rows the body names. The fixes are three unguarded parts of the reading (MINOR, each a surviving mutant) and stale reader docs and row text.

## MINOR
M1 (test gap, DEMONSTRATED). No committed row levers the depth through a chart speed ≠ 1: every order-two row is on a unit-speed plane or a radius-1 cylinder. Mutant `no_speed` (metres_per_unit := 1.0 in leaves_line, leaves_curve and leaving) survives all 5064 topo rows. My probe `review_probe_the_depth_is_levered_by_the_charts_speed` (topo, presentation_rows) kills it. It uses a radius-1000 cylinder, held U: a chart depth of 0.5z/1000 is conceded and 0.5z is not. It is green on head. Only leaves_line's lever is now guarded; `speed[0].max(speed[1])` in leaving and leaves_curve is still guarded by no row.
M2 (test gap, DEMONSTRATED). The far corner's `line_away.map(|w| -w)` (present_line_corner → FarCorner::leaves) is guarded by no row. Mutant `far_not_negated` survives all 5064 topo rows. Under it, a far corner reads a horn (tier 3's, outside the contract) and drops a real straight angle. I did not show it certifying an invalid body, so this is not a MAJOR. No row reads order two at a FarCorner at all.
M3 (test gap, DEMONSTRATED). `leaving`'s horn guard (the `column_advance(da) == Some(toward(…))` onward test) is guarded by no row. Mutant `onward_dropped_leaving` (→ `.is_some()`) survives all 5064 rows. The PR's horn mutants cover leaves_line ("horn guard dropped") and leaves_curve ("onward guard dropped") only. With the mutant, a straight edge running back over the curve's own columns can be read `Leaves::Face` and reach graph_read's fold-back arm (`stays_behind` admits exactly that direction). I did not trace whether that arm then presents a wrong region.
M4 (doc, BY-INSPECTION). The three readers' own docs still describe first order only, and are now false for the order-two arm:
  - leaving (injective.rs:11756-11768): "The rate's sign alone is read … held against no band and multiplied by no length … no length of the cell's or the edge's is left in the reading."
  - leaves_curve (~11920): "Both rates are read by their signs alone … neither the piece's width nor the chart's speed multiplies them."
  - leaves_line (13854-13870): "strictly grows … neither the piece's width nor reach's speed multiplies the rate". Its new `line_away` parameter is undocumented.
  The order-two arm reads a depth levered by speed against the band and is documented only in inline comments. Brief item 11 asks for "the doc of every touched reader": these three are untouched.
M5 (doc/claim). The unit row's "Built and measured" section is false or superseded on head:
  - "a general image and a projected net read no box at a point". The committed row `the_rate_box_at_a_point_lies_in_the_box_of_every_piece_holding_it` `unwrap`s `rate_box(x, x)` for both, and the PR body says both read one.
  - Witness "21 splits … 8 walks". The PR body says 50 splits on head.
  - Reach: "9 Refused → Embedded … both rows turn green". The PR body says main now certifies those with the reading off.
  The section is dated, but it sits on the merged row as the unit's record.
M6 (doc). rate_rows.rs `second_forms` doc: "the harmonic, rim and iso line of [`closed_forms`]". The filter keeps Harmonic and IsoLine only; this is a leftover from the arc-rim form that was taken out.

## NOTE
N1 (BY-INSPECTION, not falsifying). In leaving and leaves_curve the rate at the vertex is `h_b′ − slope_v·h_a′`. Here `slope_v` is g′ at the read curve's own vertex parameter (`jet.at_vertex`, th.t), not at the other edge's end column. The two differ by the on_vertex gap, so the "rate" is an enclosure of η′(0) only up to |g″|·gap·|h_a′|. Its effect on the depth is second order in the gap (≪ ε). `slope` (over ts) would be a true enclosure. leaves_line has no such term.
N2. Two of my mutants survive and are only defences:
  - `rate_not_zero_check` (side_at_order_two's "rate holds zero" test dropped). Taylor with r = max|rate| bounds the depth whatever the rate's sign, and a decided-negative vertex rate is already Reflex before order two is asked. The guard is the contract's scope, and no row pins it.
  - `sign_check_dropped_curve` (leaves_curve's `s == s_v`). τ_a(th.t) lies in τ_a(ts) whenever th.t ∈ ts, which graph_read checks.
N3. I did not build the "depth_within sums on_vertex" mutant. No order-two row has a non-zero vertex gap (each fixture's vertex is exact), so it cannot go red. It is also strictly more conservative, so it cannot certify. The contract's "not summed" is therefore pinned by nothing.
N4. Census text. `side_at_order_two` reads `rate.lo()/hi()` before any `is_certified()` of the rate. The ask is depth_within's, later, which refuses an uncertified rate, so this is harmless. "Behind the depth's ask" is true of the decision, not of the read order.
N5. Filing bands. `an-arc-rims-second-derivative-has-no-reader` says no reader's verdict depends on it: by work/README's bands that is P4 (code improvement, no wrong answer), not P3. For `a-periodic-charts-g1-corner…` the measurement says no body is presented by lifting the guard: P3 vs P4 is unsure. I did not re-measure that filing's counts (28,180 / 58 denials).
N6. The tour walk was not re-run: it is a separate cold build of demos/tour and my box time went to mutants and sweep. The head's hosted "demos (tour + wild)" check is `skipped`. Gate verified: head 79b73784fd has `gate ok` success, plus test (kernel), lint and slow set success (gh api check-runs).

## Claims
1 HELD.
  - Taylor bound: side_at_order_two/depth_within compute η ≥ η(0) + r·s + b·s²/2 with min −r²/(2b).
  - r: the rate at the vertex's own parameter, a point read; depth_within takes max(|lo|,|hi|).
  - b: the least of the bend enclosure over the whole piece from t_v (`second_rate(·, t)` over the piece; `bend.lo()`/`−bend.hi()`, the conservative end).
  - s: in the edge's parameter t, the same parameter as both derivatives (×away, so even). Units: chart height in params, so the depth is parametrization-free. The lever is rect_jet's speed sup over R (held axis for the line; max of the two for the graph).
  - Sign: even in s. The far corner's negation is correct (M2: unpinned). Plane corner: 1−2vx / 2vx−1, correct.
  - η(0) is on_vertex's, conceded beside and not summed (N3).
  - Monotone column advance keeps every Taylor interval inside ts's columns, so g′, g″ over ts are valid there.
  - I found no input that reads "from the first edge" with a crossing past ε (N1 aside).
2 HELD.
  - `second_rate_box`: Harmonic = harmonic_span_box(0, −pa, −pb, 0), the rate's own enclosure shape; IsoLine [0,0]; every other kind NoClosedForm.
  - `ChartCurve::second_rate` → whole_line → bend/graph_jet hold zero → None, so no projected/general/fitted/spiric/arc-rim box reaches side_at_order_two.
  - Frame: `f.linear`; `in_frame` rewrites a harmonic coefficient-wise with frame None, so nothing is applied twice.
  - Isotonicity is not load-bearing: the vertex read is its own enclosure.
  - Tightness bound: w·sup|f‴| is the right scale for an exact range. It is red when the box degrades (harmonic_sign_flipped → the tight row red), with the weaknesses in Style S10.
3 HELD.
  - Horn: line `along`, curve/leaving onward.
  - Both: guarded in leaves_curve and leaving. It cannot reach leaves_line, because reading_in returns only Curve/Conic for Both (11086).
  - Off-vertex: walk_from_vertex asks order_two only where end.pick((a,z)) == t_v.
  - Lens: `c.lens` gives None. Quadrant: None. present_wall: the parallel's d_v ≡ 0, so it never passes onward.
  - `onward`: the same expression in leaving (on d_a) and leaves_curve (on h_a′·away over the piece). leaves_line's `along` is a different spelling at the point t_v (Style S2). It admits no more, since Taylor holds regardless.
4 HELD on the rows: the rim-tangent row is red under face_side_flipped and harmonic_sign_flipped; horn and cusp rows red under their guards; the depth row red under depth_dropped, bend_far_end and second_is_rate.
  - Bodies of my own (sweep probe `review_probe_straight_angle_bodies_read_embedded`): a slot (bend onto), an L plate with a rounded reflex corner (bend away), a plate with a rounded-rect hole (bend away), and the L plate filleted at 0.05.
  - Each at f64 and Interval (filleted: f64), as built, turned about a generic axis and 100 units out: every one Embedded, with the reading on and off (REVIEW_O2_OFF).
  - 516 walks let through (398 line, 118 leaving); worst depth 6e−29 m, least bend ≥ 0.023.
  - I could NOT build an invalid body through public construction, because profile validation refuses self-crossing loops. Invalid bodies are covered only at presentation level (the author's rows + M1's probe).
5 HELD.
  - Reading on (REVIEW_O2_LOG): PASS. 8 walks let through, all leaves_line; rate [−1e−323, 1e−323], least bend 0.09996, depth [0, 6e−323] m, lever 1.
  - Reading off: red at band_turn_overrun_fillet_model.rs:577, "2v1 against 12v1 alone: Refused(Uncertified { … shared: Edge(20v1), arm: Departure })", as the row's doc says.
  - Valid at the corner by my measure: the bend is onto the face and the depth is ~0. The 24 bend-away reads beside it (least 0.063/0.090) were not let through.
6 HELD on my spot-check (opt 0, alone, on vs REVIEW_O2_OFF; every row PASS both ways):
  | row | let through on | lines / leaving / curve | max depth | least bend |
  | a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints | 1,907 | 640 / 25 / 1,242 | 5e−28 m | ≥ 0.041 |
  | a_four_arc_barrel_holds_at_both_scalars_in_every_pose | 8,406 | curve only | 4e−26 m | ≥ 0.022 |
  | an_l_plates_filleted_run_is_embedded_in_every_pose | 216 | line only | 5e−28 m | — |
  | every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose | 3,321 | 408 / 2,913 / — | 2e−26 m | ≥ 0.14 |
  | the witness | see 5 | | | |
  | my probe | see 4 | | | |
  | rounded_polygons_fillet_whole | 0 | — | — | — |
  | an_s_run_of_a_convex_and_a_reflex_arc_builds | 0 | — | — | — |
  The last two rows ask no walk this reading reaches.
  - Every let-through decides on a bend ≥ 0.02 with a depth ~1e−26 m, on a body valid by construction, and no verdict moves. A wrong reading there would have to sign a bend that is ≥ 0.02 off zero, so none is near a boundary.
  - I did not re-run the 7927 count or the 19,400-walk sweep census.
7 HELD. face_side_flipped turns all six re-stated/twin rows red, plus the_floor_beside…, the circle row and 9 others (16 total). off_leaving reds the twin `…one_run_with_it_where_the_arc_bends_off_its_side` (its arc-shared half goes through leaving). off_curve reds the circle row. Each twin exercises its branch.
8 Mutants (topo 5064 rows, `--profile ci`, opt 0; definitions in review/corner-order-up/mutate.py):
  - depth_dropped (depth_within → Some): red, 3 rows (a_depth_past_the_band…, order_two::rows, my probe).
  - bend_at_vertex (leaves_line bend at at(t_v)): red, a_bend_that_turns_over_inside_the_piece_is_not_read.
  - face_side_flipped (side_at_order_two's signs swapped): red, 16 rows.
  - horn_guard_dropped (leaves_line `along` → true): red, a_straight_angle_off_a_line….
  - off_line: red, 6 rows (the PR's 5 + my probe).
  - off_leaving: red, 1 row.
  - off_curve: red, 1 row.
  - OWN bend_far_end (least bend → bend at the piece's far end, leaves_line): red, a_depth_past_the_band….
  - OWN no_speed: SURVIVES all committed rows; red only on my probe (M1).
  - OWN far_not_negated: SURVIVES (M2).
  - OWN second_is_rate (second_rate reads rate_box): red, 8 rows.
  - OWN onward_dropped_curve: red, the cusp row.
  - OWN onward_dropped_leaving: SURVIVES (M3).
  - OWN both_guard_dropped (curve + leaving): red, a_corner_of_two_shared_arcs….
  - OWN rate_not_zero_check: SURVIVES (N2, defence).
  - OWN sign_check_dropped_curve: SURVIVES (N2, defence).
  - harmonic_sign_flipped (geom-brep `zero − pa` → `pa`; topo + geom-brep 7928 rows): red, 17 rows incl. a_second_rate_box_holds…_and_is_tight.
  - depth_within summing on_vertex: not built (N3).
  - Every mutant was reverted and the tree diffed clean after.
9 HELD. The census `--run-ignored all --ignore-default-filter` gives 5/5 PASS on head (+ my probe), injective.rs 377/160 and order_two.rs 2/2. Read by eye:
  - graph_jet asks all four before τ_a's sign;
  - line_away asks `d.is_certified()`;
  - the horn `along.is_certified()`;
  - bend's `is_certified()` precedes its sign;
  - the rate's ends are read before its ask (N4).
10 HELD.
  - My sweep: every `SELF_INTERSECTION_CORNER(_DEPARTS)` and `SELF_INTERSECTION_COLUMN` site and every `interval_sign_as`/`enclosure_sign_as` in a corner reader (present_plane ×3, alone_run, corner_lean, chord_on, present_vertex_corner, curves_corner_in, present_curves_corner, straight_through, plus the three readers). It matches the body's list.
  - chord_on, which the body did not list, is a lens gate (are the edge's ends on the line), not a side read.
  - Blind spot: like the body's, mine finds only sign reads at named sites. The reading's own new sign reads (bend, τ_a, line_away, along) are at NO named site (Style S3).
11 PARTLY FALSIFIED.
  - The module's eighth concession is true, the list counts eight, and the umbrella sentence covers it.
  - side_at_order_two's and depth_within's docs are true.
  - The three readers' docs are stale (M4).
  - The unit row and rate_rows doc are wrong (M5, M6).
  - Filings: the arc-rim filing's facts check (IsoArc has `iso`, so `straight` routes it to leaving). The G1 filing was not re-measured. Bands: N5.

## Style
Questions exercised: Q1 (prose + constant greps over the diff; manual compare of the three readers), Q2 (grep; one hit), Q3 (mutants + reading the rows), Q4/Q5 (reader docs, unit row, rate_rows docs), Q6 (deviations below), Q7, Q8 (partial, see "not read").
S1 injective.rs:9560 `ChartCurve::second_rate` is rate_from's lap-and-hull fold (9525-9552) copied with the row call swapped; `raw` (9449) is a third copy. The census text admits it ("as `rate` does"). — sure
S2 injective.rs:11803, 11995-11998, 13911-13915. The straight-angle guard has three spellings:
  - leaving: `column_advance(da) == Some(toward(rising != (th.end == End::Start)))`;
  - leaves_curve: `column_advance(ha*away) == Some(onward)` over the piece;
  - leaves_line: a raw `along.hi() < 0.0` at the point t_v, through no decision site.
  `onward` is also re-derived in leaving and leaves_curve though graph_read already holds it (14708). One reading, three readers, three guards. — sure
S3 injective.rs:10431-10437, 10459-10467, 12302-12312, 13913. The bend's sign, τ_a's sign, line_away and the horn's `along` are read by raw `lo() > 0.0`, while every first-order sign in the same readers goes through `enclosure_sign_as(x, SITE)`. The contract's "decided one sign, off its enclosure" has a named site only for the depth. The PR's class sweep keys on those sites, so it is blind to exactly these reads: the fix minting the shape its sweep cannot see. — likely
S4 injective.rs:10483-10508 vs 11993-12006. η′/η″ over the graph is written twice: bends_off_graph for a straight edge, and leaves_curve's closure for a curve. The straight case is the curve case with h″ = 0, h′ = d. — likely
S5 injective.rs:10454 `graph_jet` returns `(slope, second, sign: f64)`. Both callers call it twice (piece, vertex), zip the results and discard fields; leaves_curve shares `advance` between closures through a `Cell`. The control flow is hard to check by eye. — unsure
S6 injective.rs:9975 present_wall builds a `Jet` and threads it into leaves_graph. Its other edge is a parallel (d_v ≡ 0), so leaving's onward guard never passes there: dead plumbing. `Jet`'s doc (10475) names only leaving and leaves_curve. — likely
S7 order_two.rs:1-16, 28-47. It is corner-free, as claimed, but its doc frames the body's tangency ("two cells leave … along one tangent ray") while this caller is the proof's. It does not state that the caller must take `first` at the shared point and must have checked it holds zero; only the module prose implies it. `metres_per_unit == 0` is accepted and concedes any depth. — unsure
S8 injective.rs:10408-10418. From side_at_order_two's doc alone a reader cannot check the bound: r²/(2b), the direction (r at the vertex, b least over the piece) and the units live in order_two.rs. The doc also does not say that `rate` is a point read while `bend` is over the piece. — likely
S9 injective.rs:10413 and 14252. Unwrapped doc lines in side_at_order_two's and walk_from_vertex's docs (fmt does not reflow). — sure
S10 rate_rows.rs (tight row). `widest` is the max over pieces but is compared to the span-global steepest f‴, so one piece's degraded box hides under another's steepness. f64 box widths are never measured. For the iso line, steepest = 0, so the ratio is a raw width ≤ 1.5: a [−0.7, 0.7] iso box stays green. — likely
S11 injective.rs:11975-12006. Order two in leaves_curve calls `advances` (a side effect) after side_at_order_two inside a `&&` chain; correctness relies on the evaluation order. — unsure
S12 work/embed/an-arc-rims-…md. 60 lines spelling a closed form that no code carries (g″, s″, the Möbius D); a filing that is mostly a recipe for deleted code. — unsure
Class note: S1 and S4 are one class, a formula copied per reader rather than one home. Look next at rate_from/raw/second_rate and at lens_leaves' second-order reading (main's) against side_at_order_two.

## Spec deviations
Author-reported:
  - IsoArc has no second-rate form (the row asked for one). Filed, and justified: no reader.
  - "Bend away → one-run reading where it exists" is delivered as "the walk answers what it answered for an unread piece". This is equivalent via run_from_line / curve_onward.
  - The periodic-chart lean guard was left in place. Filed.
Not reported:
  - M1–M3: three parts of the reading pinned by no row.
  - The contract's "not summed" pinned by no row (N3).

## Rubric
- Idiom and structure: 3. The reading is one function, but it sits behind three guard spellings, off-funnel sign reads and a copied lap fold (S1–S4).
- Test quality: 3. Targeted rows with twins, and 12 of 17 mutants red; but the speed lever, far-corner negation and leaving's horn guard go unpinned, and the tightness row is weak (S10).
- Doc and comment honesty: 3. Module concession and helper docs are true; three reader docs, the unit row and rate_rows doc are stale (M4–M6).

## Executed vs read
Executed:
  - topo + geom-brep `--profile ci` on head + probe: 7928/7928.
  - 17 mutants (above).
  - geom-core census.
  - Witness on/off.
  - 6 sweep rows + my body probe, on/off with instrumentation (REVIEW_O2_OFF/LOG, scripts on the probe branch).
  - check-runs for head.
Read in full:
  - side_at_order_two, order_two.rs, graph_jet, Jet, bends_off_graph;
  - leaving, leaves_curve, leaves_line, walk_from_vertex;
  - present_line_corner's line_away region, present_plane_corner's two calls, graph_read's corner branch, present_wall's corner branch;
  - second_rate, second_rate_box;
  - every added or re-stated row;
  - the unit row, the 2 filings, DESIGN [topology.tiers] (straight-angle paragraph).
Not read:
  - the rest of injective.rs (58k lines; Q8 not met);
  - lens_leaves;
  - present_plane's corner leans;
  - the 19,400-walk sweep census;
  - the tour.
Wall clock: ~1h55 (07:34–09:28 UTC).
