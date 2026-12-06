# The measurement lane's results, as delivered (embed/corner-run-probe @ 8544713ca0)

Four messages from the measurement lane, verbatim, in order. Gate `test` env. The lane is an implementer session, not a designer.

## (corner-run) RESULT 1 —

(corner-run) RESULT 1 — facts of "the box corner leaning square", both orders give the same keys. Gate `test` env (opt 1, test bin opt 0); test run 15.1 s. Logging only.
Faces: 2v1 PLANE y=0, normal +y (sense true; chart has no stored rows). 9v1 CYLINDER r=0.1, axis -x, origin (1.0,-0.1,0.9). 12v1 CYLINDER r=0.1, axis -y, origin (0.1,-0.75,0.9), u_ref +z — 12v1 is a cylinder, not a torus. Line 21v1 lies between 2v1 and 9v1 (so 9v1 is the face across 21v1 from 2v1).
Edges: 20v1 CIRCLE; on 12v1 a Harmonic row that is a coordinate line, iso held V at v=-0.75 (a parallel), u from pi/2 to pi/2+5.236e-7. On 2v1 there is no stored row (the plane's chart curve is computed).
8v3 ELLIPSE; Harmonic non-iso rows on both 9v1 and 12v1; on 12v1 it runs from (u,v)=(pi/2,-0.75) at t=0 (=14v1) to (~0,-0.65) at t=pi/2.
21v1 LINE; on 9v1 a Harmonic iso held U (a ruling); on 2v1 no stored row.
** The 5.2e-7 rad is NOT a dihedral. It is the angular SPAN of circle arc 20v1 (params -1.5707968504..-1.5707963268): the arc is 0.1 x 5.24e-7 = 5.2e-8 m long. The dihedral along 20v1 between plane 2v1 (normal y) and cylinder 12v1 (axis along y, so its normal is radial and perpendicular to y) is pi/2 exactly: a square cut-off. The reader is right. (My numeric crease logger has no row on the plane side, so this was read from the carriers by hand.)
Straight angle at 14v1 confirmed on 12v1's chart: 20v1 leaves 14v1 along +u, 8v3 along -u (chart d1 = (-1, 0)). In 8v3's rise off v=-0.75 (f64 one-sided differences): d1_v ~ 0 (2.5e-5, 2.5e-8, 2.5e-11, ~0 at h=1e-1..1e-4; this is the O(h^2) error of the formula), d2_v = 0.0994, 0.09999, 0.1000, 0.1000, 0.1000, 0.1000, 0.111, then noise at h<=1e-7. That matches v(t) = -0.65 - 0.1 cos t, i.e. rate 0.1 sin t and second 0.1 cos t. Chart speeds: u 0.1 m/rad, v 1 m/unit.
Today's table entry for the corner (12v1, 14v1, read=20v1, other=8v3): Reading::Line(harmonic path, Reflex::Unread). That is the Cylinder arm of reading_in: the line is iso and not full, so `line(e)` holds; the other edge is a single use with a harmonic row, so `Surface::Cylinder if straight || harmonic || projected => Unread`. present_line_corner refuses Local (56/56 calls in the pair run), Unread passes that through, and the corner ends Err(Local). From 8v3's side, (12v1, 14v1, read=8v3, other=20v1) takes Reading::Curve (14 times in the door run).
Verdicts under S0 (switch off). Pair 2v1x12v1 alone: Refused Uncertified{2v1,12v1, Edge 20v1, arm Departure}, receipt candidates 3, splits 88, certified 0, refused 1, abandoned 3, in both orders. Whole body: Refused Uncertified{2v1, 9v1, Edge 21v1, Departure} in both orders (the decision-1 pair is the one that fires first under S0).
Next: R switch (CR_RUN=1, cylinder harmonic/projected -> OneRun) x S0/S1 x both orders, traced with NRG_AG.

## (corner-run) RESULT 2 — (R) tried

(corner-run) RESULT 2 — (R) tried. Switch CR_RUN=1: the Cylinder arm of reading_in gives Reflex::OneRun (not Unread) when the other edge is not straight and its row is harmonic or projected. Gate test env, ~16 s per run.
Verdicts are the SAME with the switch off and on, in both orders, under S0 and S1:
- Pair 2v1x12v1 alone: Refused Uncertified{2v1,12v1,Edge 20v1,Departure}, candidates 3, splits 88, certified 0.
- Body: S0 Refused Uncertified{2v1,9v1,Edge 21v1,Departure}; S1 Refused Uncertified{2v1,12v1,Edge 20v1,Departure}.
Traced (S1, CR_RUN=1, pair run; S0 is the same). Corner (12v1, 14v1, read 20v1, other 8v3): Line(harmonic, OneRun). present_line_corner refuses Local (leaves_line Unread, 112 walks), so run_from_line runs. reads_curve(8v3) is TRUE, so the run reaches present_curved(8v3, OnShared::Run). It refuses Local in all 56 calls:
- column V: graph_read's monotone_run returns None (56/56).
- column U (the run's natural column, and periodic): 50/56 refuse at step 2 `clear(rb, far)`, because beside_of finds local vertex 13v1, which is neither an end of 8v3 nor admitted (far is None for a Run corner). 3/56 refuse at monotone_run. In 3/56 the cell is clear of 13v1 and line_onward succeeds, but the run's grown R refuses at the run arm's `!beside.is_empty()` with beside = [25v1].
WHY: on 12v1, 20v1 is the arc u in [pi/2, pi/2+5.24e-7], only 5.2e-8 m long. Its far end 13v1 and the ruling 25v1 (12v1|plane 6v1, at u=pi/2+5.24e-7) are within 5.2e-8 m of 14v1, so every cell the sweep reaches holds them, or holds 25v1 in reach. The smallest 12v1 cells reached are 0.0123 rad x 1.46e-3 (about 1.2 mm); the plane's are about 1 mm. The plane side px is Err(Local) in all 70 first_order calls too. The pair ends on CellBudget::Depth (clearance.rs, split -> Depth -> Uncertified with the cell's arm and shared). It is not a decision.
Outcome class, the same for EACH order: (c)/(d). The run is NOT presented on 12v1's chart. With the table switch on, the gate is neither reads_curve nor periodic u. It is the run arm's step-2 clearing: a far vertex 13v1 / wall 25v1 of the 5.2e-8 m line 20v1 is in reach, at every depth the budget allows. graph_of is never reached: no cell has both presentations Ok. (b) is not reached.
Note for M: the line reading refuses as well, at leaves_line (vertex rate zero). Whether its own R then clears 13v1/25v1 is what the next switch shows. Building the second-order switch (CR_M) now, with your item-1 logging.

## (corner-run) RESULT 2b + item 1

(corner-run) RESULT 2b + item 1 — (M) switch CR_M=1. In leaves_line, the walk's piece holding the vertex, if the first order leaves it undecided, is let through when the signed least second derivative over the piece is > 0. That derivative is an f64 estimate: central differences, delta 1e-6, of the enclosed rate's midpoint, 9 samples per piece.
Pair 2v1x12v1 alone, with CR_M=1: EMBEDDED in both orders, under S0 and under S1, with CR_RUN 0 and 1 alike. Receipt: candidates 3, splits 21, certified 2, refused 0, abandoned 0 (it was splits 88 and refused). Corner (12v1,14v1) is presented "Ok by the line", i.e. present_line_corner. The line reading's own R holds the far end 13v1 of the 5.2e-8 m arc where the run arm's R does not. With CR_M on, the run is never reached.
Body with CR_M=1:
- S0: unchanged. Refused Uncertified{2v1,9v1,Edge 21v1,Departure}, both orders (the first-order pair).
- S1: the 2v1x12v1 refusal is gone. NEXT refusal, both orders: Refused Budget{stop: Depth{max_cell_depth: 40}, a: 6v1, b: 9v1}. This comes from the distance sweep (clearance.rs, the split-budget refusal of a pair that is not touching). It is not an injectivity arm: 6v1 and 9v1 share no edge or vertex, and certify_pair is never called on them. Traced one step by hand from the carriers (exact rational arithmetic on the f64 data): 14v1 = (-4.712e-7, 0, 0.9) lies on plane 6v1's carrier, to 1.4e-14 m. 6v1 is the leaning end plane through 13v1. Arc 20v1 is tangent to line 19v1 (6v1|2v1) at 13v1 and runs on 5.2e-8 m to 14v1. So cylinder 9v1 (at 14v1) comes within about 5.2e-8 m of face 6v1 (past 19v1's end), and 40 halvings do not part them. "About 5.2e-8 m" is my estimate from the geometry, not a measured distance.
Item-1 numbers, leaves_line on 12v1's corner at 14v1 (S1, CR_M off, every vertex piece of the walk). Held axis V, lever = 1 m per chart unit:
- rate(t_v) enclosure = [-5e-324, 5e-324] at every width. There is no second scalar: the body is f64.
- signed least second (f64 est.) = 0.09997 (w 2.45e-2), 0.099992 (1.23e-2), 0.099998 (6.1e-3), 0.1000 for w <= 3e-3 down to 1.46e-9 (25 widths).
- depth rate^2/(2*least) = (5e-324)^2/0.2 = 0 in f64 (underflow), so 0 m through the speed. The true bound is below 1e-600 m, i.e. nothing.
- The first order is undecided at every width: rise straddles zero, as before.
Committing and pushing, then step 3 (reach and safety).

## (corner-run) FINAL. Branch

(corner-run) FINAL. Branch embed/corner-run-probe @ 8544713ca0, pushed; probes/corner-run/README.md holds every command and raw reading.
1. Does the run present the corner on the cylinder? NO. With CR_RUN=1 the corner takes Line(harmonic, OneRun) and run_from_line runs, but present_curved(8v3, Run) is Local at every cell. Arc 20v1 is 5.2e-8 m long, so its far end 13v1 and the ruling 25v1 are always in reach (RESULT 2).
2. Does the witness then certify? NO, under either switch. CR_RUN changes nothing. With CR_M the pair 2v1x12v1 certifies (both orders, S0 and S1), presented by the LINE reading. The body then refuses: S0 still on 2v1x9v1 (the first-order pair); S1 on Budget Depth 40, 6v1x9v1, a distance-sweep stop on a pair sharing nothing, gap 52 eps (below).
3. Did a must-refuse pin turn Embedded? NO: no body pinned must-refuse moves under either switch. Loudly though: under CR_RUN two must-NOT-READ presentation pins now present (by the run), listed under step 3.

Switches. NRG_S selects S0/S1/S2 (env, read by nrg_s() in injective.rs; unset = S0). Mine: CR_RUN, CR_M, CR_V (logging), CR_FACTS, CR_DIST.
CORRECTION to RESULT 2b: the first CR_M build signed the second derivative by sigma*away. It should be sigma alone, since the height is ½h''(t−t_v)². At 14v1 away = +1, so 2b stands; I re-ran it after the fix, identical. Everything below uses the fixed build.

STEP 3 (gate test env; S0 unless named)
CR_RUN=1 vs off:
- Witness test, 7 bodies x 2 orders: no verdict moves, under S0 or S1. leaning prism −0.5's receipt changes 436 -> 435 splits.
- 11 rows of band_turn_overrun_fillet_model.rs + band_turn_overrun_verdict.rs: all pass, as off. The verdict file never asks the embedding door.
- topo ci, filter corner|reflex|presentation|run_ (588 tests): off = 2 failures, both present at the probe base (second_order_rows::the_sagitta_is_levered_at_the_run_handed_in, tied_rows::an_end_with_no_run_is_never_read_at_second_order). On adds 2, both pinned Local and both now presented by the run:
  * presentation_rows::a_curve_tangent_to_a_rim_at_the_corner_is_not_read_by_the_line -> Of((0.95,1.05),(0.45,0.50025)). This is a curve tangent at the corner standing on the rim's OTHER side (reflex by second order).
  * presentation_rows::a_curve_that_rises_back_across_the_rim_is_not_read_by_the_line -> Of((0.95,2.0),(0.3,0.55)).
  Both pins say "Red if leaves_line admits ...", i.e. they pin the LINE reading. The run's argument claims any angle. Whether the run's region is sound here is not something I measured.
  * presentation_rows::…ruling_corner (the row the embedchart issue says to re-pin) did NOT move.
CR_M=1 vs off:
- Witness test: under S0 nothing moves. Under S1 only the square moves (-> Budget 6v1x9v1). 11 rows: all pass.
- Walks let through by the second-order sign, per run: 18. Of these, 14 are door walks on 4 distinct bodies (bracket y=0 2+2, bracket y=1 1+1, leaning prism −0.5 2+2, the square 2+2) and 4 are the square's pair-alone runs. All at their bodies' vertex 14v1; the only verdict that moves is the square's.
- topo: +3, each a reading-identity pin. The corner is now presented by the line where the pin names the run:
  * a_line_tangent_to_the_arc_at_the_corner_is_read_with_it_as_one_run ("a run, the line shared")
  * a_planes_line_edge_is_read_through_its_corner_with_an_arc ("the tangent join at (1,0) is one run")
  * the_graph_runs_on_along_an_arc_the_cell_reaches_at_the_vertex_alone ("the floor is read by the run")
  In each the curve leaves onto the face side by second order. The must-not-read tangent pin (curve on the other side) stays Local under the fixed CR_M.

6v1 x 9v1 (S1 + CR_M), measured:
- Band eps = 1e-9. 6v1 (leaning end plane) has vertices 1v1, 13v1, 12v1, 5v1; 9v1 (fillet cylinder) has 14v1, 10v1, 9v1, 15v1. They share no vertex and no edge. 13v1 = (−4.71238871e-7, 0, 0.8999999476401225), 14v1 = (−4.71238884e-7, 0, 0.9).
- The least distance between the faces as trimmed lies in [5.23598775e-8, 5.2359878e-8] m, about 52 eps: outside eps..10 eps, so the body is clear and not ambiguous. How: lower bound by z, since 9v1 has z = 0.9 + 0.1 cos u with u in [0, pi/2] from its rows, so z >= 0.9, and planar 6v1 has z <= its largest vertex z, 0.8999999476; upper bound = |14v1 − 13v1|, attained. f64 data; rounding about 1e-16.
- clearance::min_separation(6v1, 9v1) does not bracket it: lo 0, hi 1.43e-3, refused 13.
- Deepest cell pair, depth 40: 6v1 cell box x[−4.71238871e-7, −4.70778676e-7] y[−1.46e-3, 1.8e-15] z[0.89912104, 0.89999995]; 9v1 cell u(pi/2, 1.5831) v(0.99902, 1.0000002), box x[−4.71238885e-7, 9.76e-4] y[−7.5e-6, 0] z[0.89877, 0.9]. Box separation [0, 2.146e-3]. The boxes overlap on every axis. Each cell is about 1 mm against a 5.2e-8 m gap: depth 40 is spread over both faces, and the gap needs cells about 1e-8 m, well past the budget. The 9v1 cell holds 14v1 and the 6v1 cell holds 13v1's neighbourhood; no cell holds the gap's two sides apart. Neither clears (lower bound 0) nor convicts (nothing found within 0).
- Part reading: the two asks of embed/near-run (70b377e947, clearance.rs ~1985, part_distance::ask) are already on this branch through the base merge. They run only when `!sh.is_empty()`. 6v1x9v1 shares nothing, so they are never asked, and they only ever refuse in any case. The closest approach is part to part: 9v1's 14v1/21v1 (y=0, z=0.9) against 6v1's 13v1/25v1 (z=0.8999999476), a closed-form 52 eps gap between two boundary parts. A boundary-part distance would read it directly; the box walk cannot within budget. I see no main reading that answers a non-sharing pair other than the walk.
So the witness is evidence for two things: (i) the straight-angle corner is answered at second order (depth 0 m), not by the run; and (ii) the same 5.2e-8 m sliver arc 20v1 leaves a 52 eps near-miss between non-adjacent faces that the cell walk cannot part.
Holding.
