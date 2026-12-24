# Review `q` of PR 10675 at `24c96acb5853b07d231479e817556b1ed21b423f`

**Verdict: APPROVE-WITH-FIXES.** Finding 1 has to be fixed before the merge. The movement bound, the wave's closed forms and the sense are right, and no body came out wrong. The closing section, though, is not the curve that the join mints, and there the reader answers the wrong turn where main refused.

Row pushed: `scalar/review-wall-turn-q`, commit `5e25358c4dc57b5263a531f01d2790860dce5cc4`. It adds one row to `boolean/join.rs`, red at the frozen head.

## Findings

**1. MAJOR, DEMONSTRATED (red row; `sure` of the defect, `likely` that no finished body reaches it). The closing is laid through the run's end and not on its section plane, so an island can be read the other way, and the join then builds on that.**

`chord_join::chart_island_region` drops the plane's point (`(_, normal)`), and `loop_winding::wall::unrolled` starts the closing wave at `from`, the run's last vertex. Main used the plane's own height (`k = n·(origin − centre)/n_a`). A vertex that stands `d` off the plane moves the *whole* arc by `d/across` along the wall. A chord's certificate pins only the arc's ends to the vertices, so it does not notice: near its end a steep arc is within ε of the vertex, while at its top it is `ε·√(1 + slope²)` away.

Row `folded_run_rows::a_walls_island_is_closed_on_the_section_plane_itself`: unit wall, ε 1e-9, a run along one steep section closed on the plane of another.

| half width, slope at the ends | ends off the plane | minted arc under the run, at its top | read | the join |
|---|---|---|---|---|
| 0.01, 30 | 0.008ε | 12.0ε | counterclockwise (wrong) | `Ok` |
| 0.01, 10 | 0.008ε | 4.0ε | counterclockwise (wrong) | `Ok` |
| 0.1, 12 | 0.080ε | 4.8ε | counterclockwise (wrong) | `Ok` |

- The third column is measured on the curve that `segment_curve` returns, not on my formula.
- On main the same fixture refuses (`JoinDesync`, a zero area). So this is a new wrong answer, not an old one.
- At the reader alone it is the same at ε 1e-6, 1e-9 and 1e-12. In the cases of slope 10 and up the true loop kept its turn under the six movements I tried (one by the area's slope, five random).
- **Cause confirmed.** With the closing started at the plane's height over `from`'s azimuth, the row goes green and so do all 34 of `wall_rows` and `folded_run_rows`. `a_thin_plug_met_with_its_pipe_is_the_plug` and `a_thin_bar_turned_about_two_axes…` pass too. The change is one more field on `WallClosing::Section`. The gap to the vertex is then a chord of the side, which `Region` already handles.
- **Reach.** To be misread, the run has to lie between the two arcs, so within `d` of the section plane all along. That needs another face within ε of the plane over the island's length, and the kernel's coincidence and thinness gates should refuse such operands first. I found none through the public Booleans (claim 6), including 60 slabs that cut a chip with a shallow or steep section, some moved by 0.9ε. That is a search and an argument, not a proof, and nothing in the code states the premise.
- The docs say what is not so: `chart_island_region` ("The closing chord is the section of the face by `closure`", "The exact closure is load-bearing") and `WallClosing::Section` (`v = k − …`, with a `k` that nothing reads).

**2. MINOR, DEMONSTRATED (mutants that stay green; `sure`).** Unpinned in `wall_rows`, `folded_run_rows`:
- *Sides run from vertex to vertex.* Taking the image's ends instead leaves all green. Every fixture's vertices are exactly its images' ends, so the promise is never asked of a loop whose vertices, or whose closing, stand off. That is why finding 1 was not seen.
- *`dropped`.* Passing 0 in place of the count leaves all green. The spur row reads only `measure()`, never the `π·ε²` it adds.
- *The anchor `at`.* Setting its azimuth or its height to 0 leaves all green. `area_and_length` already subtracts the first point. The PR's table says that dropping the anchor's azimuth reddens "five and more", so that mutant was a different one: say which, or drop the claim that the anchor keeps digits.

**3. MINOR, DEMONSTRATED (`sure`): the promise row does not cover what its doc says.** "The points of each stand up to ε off the wall" is true of where they are moved *from*. The reader is given an island exactly on the wall. The row should give the reader vertices and a closing plane that stand off, which is the case the module docs claim.

**4. NOTE, DEMONSTRATED (`sure`): the later refusal is vaguer than the one it replaces.** Mine reads: "the Boolean's result is not a finished body, so no body is returned: a solid's volume could not be computed to check that it is not inside-out: a face's contribution is undecided". It names no face, ring or size. The old one named the ring's turn, but `SelfCheck::RingWinding` ends as a kernel defect, which was wrong of these bodies. So it is no worse in kind, and still nothing to act on. It belongs to unit 6: worth a line on the row.

**5. NOTE, BY-INSPECTION (`sure`): `WallRegion::turn`'s doc** says that the quoted distance is "up to `ε/R` of itself short". It is `1 − √(1 − 2ε/R)`, which is more than that, and 0.55 against 0.4 at `R = 2.5ε`, a wall that the rows read.

**6. NOTE, BY-INSPECTION (`unsure`): "within ε of the wall" for a vertex.** I found an edge held to ε of its surface and a vertex to ε of its edge's end. Together those give 2ε, and then `c` would be `√(1 − 4ε/R)`. I did not establish whether something holds a vertex to its wall directly. It can matter only on walls a few tens of ε in radius. One sentence should say what holds it.

**7. NOTE (`sure`): one gate is red**, `system-libm-calls`, as the body discloses.

## Claims

1. **The bound: held**, given its premise (finding 6). My derivation: a point at `ρ` moved by `a` across the axis turns by at most `asin(a/ρ)`, and `R·asin(a/ρ) ≤ R·a/√(ρ² − a²) ≤ a/√(1 − 2ε/R)` for `ρ ≥ R − ε`, `a < ε`. The movement is a homotopy whose every stage obeys it, so the point's half carries over. The area's half asks only that a loop with no clear point lies within ε of itself on the layout, which is the planar statement there, so it carries over too. Halving the constant (`1 − ε/R`) reddens two rows.
2. **No island is read wrong: falsified** at the join's lane by finding 1. Not by any body.
3. **The curves are the wall's: held for the edges, falsified for the closing** (finding 1). I re-derived `term` and `length_hi`. A port to `f64` against 50 digits, 4,000 random waves, `1/across` from 1e-3 to 1e7: the bulge over the length is off by at most 3e-16 m, and the length bound agrees with a fine polygon to 3 figures. `eval` is off by at most 5e-14 m up to `1/across` = 1e4 and 1.5e-12 m at 1e6 to 1e7, past ε only at ε 1e-12 on a section that steep, at `f64`. I did not run my own sums at `Interval`; the PR's rows do.
4. **`flat_run_turn`'s second question: held, by inspection.** It is asked only where every edge left is a line, a ruling here, so the run stands at one azimuth. The closing is laid between the azimuths of the run's ends, so a near-tangent plane's far arc does not enter. The new sections in `a_walls_run_past_a_vertex_…` cover it, and pass.
5. **The sense is folded once: held.** The row on both senses passes. End to end, 200 lines of feet and plugs on a block's bore (a reversed wall) agree with main, 140 of them good to the volume or rightly empty.
6. **Refused and now read is right to the end: held on what I built.** See the table. No wrong volume, no failed tier, no panic, no new defect.
7. **What cannot come here: not brought, not proven.** A fitted image: refused before (`Lift::decided`, the spline guard) or by `NoClosedForm`. `R ≤ 2ε`: a radius is decided positive on the band where a surface is made, so past 10ε; I tried none. A run round the whole wall: I built none, and the author's row on it is honest.
8. **The promise row can fail: held, with finding 3.** It reddens at full size, at half the constant and with the length's rate dropped.
9. **What was deleted had no other subject: held.** `v_du_rows` had two rows, and both subjects are held in `wall_rows`. `topo-v-var` is named nowhere in code now. The desync on a zero area still stands for the path-read arms, where it belongs.
10. **The text: held.** DESIGN's sentence describes the code and rules nothing new. "Laid out so much narrower round the axis" is a means and could be marked as one. The audit and `RingRun`'s docs are right.

## Bodies, base against head, by volume

Feet and plugs of random bars (triangle, strip, skew quad; 11ε to 0.1R by 20ε to 0.6R; tilted about two axes up to 1.2 rad; on and off the seam; R from 1e-5 to 1), a third unmoved and the rest moved by 0.3ε or 0.9ε before they meet the wall again, six operations each. A line is one operation, or one foot or plug that could not be made.

| set | lines on both | changed | what they became |
|---|---|---|---|
| pipe, ε 1e-9, first 96 bars | 700 | 20 | 11 good, 8 volume not computed, 1 refused at a corner overlap |
| pipe, ε 1e-9, more | 256 | 0 | |
| pipe, ε 1e-6 | 227 | 5 | 4 good, 1 refused at a corner overlap |
| pipe, ε 1e-12 | 220 | 0 | |
| bore | 200 | 0 | |
| chips cut by a slab | 350 | 0 | |

All 25 changes start from main's "which way a ring run of the section winds is undecided". No answer that stood on main changed. The runs were cut at a time limit, so the last bars of some sets are missing. In the first set 35 lines refuse with `JoinDesync` ("a germ plane's normal has no decided length") on both trees, which is `work/lever/a-germ-planes-normal-is-levered-from-its-stored-origin.md`.

## Style

Questions exercised: Q1 to Q8.

- **(matters most) Q2, `boolean/join.rs` `flat_run_turn`.** Ten lines of comment argue why the two attempts agree on a wall, resting on how `chart_island_region` lays the closing, in another file. Nothing links the two, and finding 1's fix touches exactly that premise. `sure`
- **(matters most) Q5/Q4, stale after the closing moved.** `wall.rs` `WallClosing::Section`, `chord_join.rs` `chart_island_region`, and `boolean/join.rs` at "closes along its section plane on its chart" all state the plane's own section. `sure`
- **Q7, `chart_island_region`'s `(_, normal)`.** A caller passes a plane and half is dropped without a word. A type that carries the plane whole would have kept finding 1 out. `likely`
- **Q1, `Wave`.** It is a second home for a harmonic image's value, length and area, beside `geom_brep`'s `Pcurve` and the cylinder's Green form in `props`. The reasons (its own start, the kept digits) are real, but `props` has the same conditioning problem, so the shared thing may want one home. `unsure`
- **Q7, `LoopTurnWhy::Narrow`.** A reason, a lever, a subject, a decision and an ending for a wall that the PR says cannot be made. An unreachable case may be enough. `unsure`
- **Q3, `a_closing_of_no_length_refuses`.** Its name says "refuses", and its assertion also takes `Ok(Positive)`. `sure`
- **Q6, two measurements with no register**: 176 readings, and 171 against 95 µs. Nothing computes with them, so a dated note is enough. `likely`
- **Q8, `boolean/join.rs` `RingRunTurn`'s doc** has one line left long by the edit. `sure`

## Executed

- At the head: `topo` lib rows of `loop_winding`, `boolean::join`, `chord_join`, `ring_path`, `refusal_routes`: 331 run, 328 passed. The three: my row; `every_withdrawn_tolerance_stays_withdrawn`, red on the base too; and `ring_path`'s slow `a_torus_path_crosses_an_island_by_the_oracle_parity`, which I stopped by hand.
- `a_short_sections_bulge_keeps_its_digits`, which the body says was not run since its change: passes at the head.
- `sweep`: all of `verbs_germarms` (`a_thin_bar_turned_about_two_axes…` among them), the thin plug row and `a_bar_tangent_to_a_pipe…`: 18 run, 18 passed. Wider `sweep` filters were stopped part way with no failure.
- 15 mutants of `wall.rs` against `wall_rows` and `folded_run_rows`: 11 red, 4 green (finding 2, the anchor counted twice).
- Not run: the whole suites, `geom-brep`, `editor-core`, clippy, the gates, the demos, and any reading of the cost. The author's 176 readings were not repeated; the bodies above are my own.

## Deviations

- Scaled round the axis only: better than what was first proposed, and right.
- `v_du_rows.rs` and `topo-v-var` deleted: fine.
- No body of 5ε: agreed, thin operands refused before the island in my runs too.
- *Silent*: the plane's point is no longer read. The body says "the closing section stays exact". It owes finding 1's fix.
- The run round the whole wall, and the path reader's refusals of thin prisms: both filed.
