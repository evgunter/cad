STAGE 1 REPORT — a-sphere-or-torus-face-a-spline-section-bounds-meshes (branch tesslane/projected-spline-trims, head d7c959eb7b, confirmed with `git ls-remote`). Nothing built past measuring; stopped.

1. WHAT I BUILT TO MEASURE (throwaway, does not ship)
- `mesh::pst_probe` (a mode switch read in `chords::chart_image` and `FaceLattice::speeds`): Off = shipped; Lift = admit a projected NET image and read today's `Pcurve::speed_bound`; Sampled = admit it and size chords from the image's sampled per-axis speed (certifies nothing; it forces a sane count).
- `geom_brep::pcurve_cache::speed_probe`: per image, today's bound, a 20 000-point sample of the chart map's own derivative at the carrier, and candidate bounds in plain f64 box arithmetic (not outward-rounded: looseness and cost only).
- `crates/mesh/tests/pst_probe.rs` and `demos/tour/tests/pst_probe.rs` (ignored tests). Release profile (debug did not finish one body in 9 min). `crates/mesh/src/trimmed.rs` is untouched.

2. THE FIRST THING THE SPEC HAS WRONG
- **Neither arm needs anything past the chord pass, with one exception (below).** With a sane chord count every sphere, torus and cone face of the corpus meshes closed (`check_mesh`) and wound (`check_winding`), the sphere and torus faces within δ by sampled distance, at δ 2e-2, 5e-3, 1e-3, 2e-4, with no change to the trimmed lane. `trimmed::takes_sphere_arm`, `trim_frontier`, `has_trim_carrier` and `chords::sphere_image`, which the unit and its rows cite, do not exist in the tree; the only gate is `chords::chart_image`.
- "Lifting the refusal alone refuses at the chord budget" holds only where the loop's control box straddles the chart axis. Elsewhere the face already meshes on today's bound (over-chorded in v up to 8.6x).
- On a torus the next stop is not a budget: `UnsupportedCurve` ("through its chart's singular set"). On a sphere a whole-loop edge reads `SphereTrimShape{ThroughPole}` for an image 0.09 m to 0.25 m from the pole axis: a mis-typed refusal.
- The row's 1.4487e12 reads 2.510e13 today (the lever is rounding noise, 7.6e-14).

3. WHERE EACH BODY STOPS WITH THE REFUSAL LIFTED (ε 1e-9; same at every δ; "ok" = meshed closed and wound at all four δ)
| body (ops) | Lift | Sampled |
| cyl × ball, centre on the wall (6) | ∪,A∖B: ChordBudget; ∩,B∖A: ThroughPole | ok 6/6 |
| cyl × ball, centre inside (6) | meshes 6/6 | ok |
| cyl × ball, centre outside (6) | meshes 6/6 | ok |
| cyl × ball r 0.25, chart turned 0.9 (6) | ThroughPole 6/6 | ok 6/6 |
| ball × donut turned 0.7 (6) | sphere face first: ThroughPole; torus face first: UnsupportedCurve(singular set) | ok 6/6 |
| donut × rod (∪,∩,∖) | meshes 3/3 | ok |
| thin rod by a ball's pole, gap 1e-2, 1e-4, 1e-6 (6 each) | meshes 6/6 each, but → | ok, but: gap 1e-4, both unions, δ 2e-2 ONLY: `FoldedTriangle` on the sphere face |
| thin rod round a ball's pole (6) | ∪,B∖A mesh; ∩,A∖B (whole loop): ThroughPole | ok 6/6 |
| teapot, vessel ∪ handle (tour, δ to 2e-4) | UnsupportedCurve(singular set), torus face | ok: 256 / 484 / 1838 / 8000 tris |
| cone × rod, tilted (6) | meshes 6/6 | ok |
| cone × ball (6) | ThroughPole (the sphere face) | ok 6/6 |
- ε 1e-6: cyl×ball wall, turned, ball×donut, donut×rod: identical outcomes, ok at all δ.
- ε 1e-12: cyl×ball wall: Lift ThroughPole 6/6 (a finer fit there, 2937 controls); Sampled ok 6/6 with the SAME triangle counts as ε 1e-9 (356/1114/4608/21328). Ball×donut at 1e-12: Lift as at 1e-9, Sampled ok 6/6, same counts (5480 at 5e-3, 128456 at 2e-4). Donut×rod at 1e-12 had not built its first op after 21 min and was stopped (the boolean, upstream of the mesh): NOT measured there. The cyl×ball wall body took 25 min at 1e-12, nearly all in the booleans, so cyl×ball turned was not run there.
- **The one stop past the chord pass**: the gap-1e-4 pose's union (a sphere face holed by a loop passing ρ 7.7e-3 m from the pole axis, its edge asking 352 chords) refuses `FoldedTriangle { face }` at δ 2e-2, in Lift and Sampled alike, and meshes at 5e-3, 1e-3, 2e-4; gap 1e-2 and gap 1e-6 mesh at 2e-2. Typed refusal, no wrong mesh. Its cause is NOT measured (I have the payload, not the raising site's reason); PR 7573 carries a fold cure in `trimmed.rs` that I did not merge, so whether this is that fold is open.
- Gap 1e-9 by the pole does not build (boolean `Escalated`, upstream).
- Seam and tangency: the wall pose's loop is cut at both operands' seams, and every closed loop is tangent to a parallel and a meridian; no stop came from either.

4. THE SPEED BOUND: CAUSE AND CANDIDATES
Cause (measured): `speed::net_levers` boxes the WHOLE net's control points, whatever span is asked. A section loop that winds round the chart axis (or, on a torus, whose box holds a point of the core circle) has a box reaching the singular set: lever 7.6e-14 (rounding) or exactly 0. No weight is involved (every net is polynomial) and `sup|C'|` is not the problem: the whole-net bound equals the sampled carrier speed to four figures on every image. The fitted loops are dense: most edges read 160 to 2937 controls (the smallest, a cone×rod arc, 19).
Per image, (s_u, s_v), δ 5e-3, ε 1e-9:
| image | today | sampled | per-span window: lever / chart-map | image-piece clipped box |
| sphere, cyl×ball wall | 2.5e13 or refused | 21.07, 6.320 | 21.08, 6.418 / 21.10, 6.383 | 21.07, 6.340 |
| sphere, turned | refused | 7.412, 3.529 | 7.486, 6.493 / 7.589, 3.645 | 7.429, 6.399 |
| sphere, ball×donut | refused | 9.902, 5.037 | 9.933, 5.102 / 9.953, 5.108 | 9.906, 5.050 |
| torus, ball×donut | refused | 6.281, 12.59 | 6.375, 12.88 / 6.477, 12.80 | 6.309, 12.66 |
| torus, donut×rod | 1.377, 36.99 | 1.090, 4.292 | 1.094, 4.374 / 1.101, 4.311 | 1.091, 4.314 |
| torus, teapot | refused | 0.1623, 6.318 | 1.269, 6.625 / 0.1655, 7.020 | 1.264, 6.378 |
| sphere, pole gap 1e-6 | 1127, 4.364 | 1127, 2.909 | 1134, 2.982 / 1130, 4.547 | 1127, 2.916 |
| cone, cone×rod | 5.953, 1.193 | 5.927, 1.193 | 5.963, 1.202 / 5.930, 1.202 | 5.953, 1.193 |
Candidates:
 a. **Per-span window** (each knot span the edge's span overlaps: the box of its own p+1 controls, the hull of its own p hodograph coefficients). Two readings off the same boxes: "lever" (`sup|C'|_span / lever_span`, today's form per span) and "chart-map" (the chart map's derivative, e.g. `u' = (x·y' − y·x')/ρ²`, evaluated on the two boxes). Per axis the smaller of the two is within 0.1 % to 5 % of sampled on every image above (worst: teapot torus v, 6.625 against 6.318). Cost 3 to 190 µs per edge side in f64; it reads controls by index and restricts nothing. Certifiable as it stands: a span's curve lies in its window's hull and its derivative in its hodograph window's hull, both exact f64 controls, the arithmetic in `Interval` as `net_levers` does today; a rational net reads its span's `QuotientPiece::sup_norm` (`geom_core::spline::derivative::speed_pieces`, which `length_upper_bound` already reads per span).
 b. The image's own pieces clipped to the span (`ProjectedImage::frame_box_clipped`, what `chart_box` reads): up to 1.7 % tighter than (a) in lever form, but it restricts the net per piece (blossoming), which is only certified at `Interval`, and still reads the whole `|C'|` where the carrier crosses the gradient (1.8x on the turned sphere's v, 7.8x on the teapot torus's u).
 c. Subdividing each span 2 to 64 ways with the chart-map form: converges to sampled (cuts 8: 6.320 against 6.320) at 0.5 ms to 90 ms per edge side; from the window it buys at most the 0.1 % to 5 % above. Adaptive halving of the worst parts: 1 to 3 ms, same answer as cuts 1.
 d. Not measured as a count: the per-part bounds also give a chart LENGTH bound (Σ bound × Δt): 3.18 against sup × span = 10.5 on the wall pose's u; using it needs a non-uniform schedule, which is not this unit.
None reads ε, none samples.

5. PAST THE CHORD PASS (Sampled mode, sphere/torus face triangles : worst sampled deviation)
| face | δ 2e-2 | 5e-3 | 1e-3 | 2e-4 | the rectangle lane's whole operand |
| sphere r 0.3, cyl×ball wall ∪ | 236 : 0.45δ | 872 : 0.47δ | 4064 : 0.49δ | 20120 : 0.49δ | 156 / 600 / 2970 / 14640, 0.80 to 0.99δ |
| sphere r 0.5, ball×donut ∪ | 523 : 0.44δ | 1957 : 0.48δ | 9423 : 0.49δ | 46978 : 0.49δ | 224 / 960 / 4970 / 24648 |
| torus band, ball×donut ∪ | 595 : 0.19δ | 2209 : 0.24δ | 10443 : 0.23δ | 51508 : 0.23δ | 350 / 1274 / 6104 / 29768 per band, 0.25 to 0.66δ |
| torus, donut×rod ∪ | 638 : 0.31δ | 2448 : 0.32δ | 11694 : 0.33δ | 58154 : 0.33δ | as above |
The chart lane's faces carry about twice the rectangle lane's triangles for most of the same face: its worst deviation lands at 0.5δ where the rectangle lane's lands at δ, consistent with `UNPROVED_HEADROOM` (read off the numbers, not traced). That is the lane's existing debt, not this boundary's; PR 7615 is the one that moves it. No certificate, walk or admission refusal on any face; one fold (section 3). Worst sampled deviation on any sphere or torus face 0.66δ (cone faces were checked closed and wound, their deviation not sampled; the teapot likewise).
Chord counts: the uniform schedule is as fine everywhere as at the image's nearest approach to the pole: 58 chords for the wall pose's half loop where v alone asks 18; 3592 for the gap-1e-6 pose (ρ 7.7e-4 m), whose union then carries 8256 sphere triangles at δ 5e-3 and takes 28 s at 2e-4. That is how a tilted circle near a pole already behaves, and the per-edge budget (2^16) still ends it.

6. WHAT THE CHANGE WOULD TOUCH
- `crates/geom-brep/src/pcurve_cache/speed.rs`: the net arm of `projected_speeds` (`net_levers`, `carrier_speed`'s net arm) reads per overlapped span instead of the whole net. Signature of `Pcurve::speed_bound` unchanged. Possibly one accessor in `geom` for a span's speed sup (today private `speed_pieces`).
- Readers of `Pcurve::speed_bound`: ONE in production, `mesh::chords::FaceLattice::speeds`. Tests: `speed_rows`, `topo/tests/m6_3_chart_completion.rs`, a row in `mesh::trimmed`'s tests. The new bound is never above today's (a span's window is inside the whole box, a span's speed under the whole net's), and no production path reads a projected net's bound today (`chart_image` refuses it on analytic arms, `spline_image` on spline arms), so no existing mesh can move from the geom-brep half; conic and line arms are not touched.
- `crates/mesh/src/chords.rs`: `chart_image` admits a net carrier. `trimmed.rs`: nothing. Tests: `quadric_pair_sections` and `reach_probes` rows flip to `Meshed`; tour wall 2 un-pins.

7. WHAT STAYS REFUSED
- A projected LINE image on an analytic arm (`chart_image`; not met in the corpus).
- A net whose span window truly reaches the pole axis or the torus core: `ThroughSingularSet` (typed `ThroughPole` on a singular chart). With per-span boxes this is a real near-pole image or a coarse net; a coarse net (a few spans round the axis) would want (c)'s subdivision, and no corpus body has one.
- A sphere edge asking more than 2^16 chords (`ChordBudget`), about ρ 4e-5 m from the pole axis on the 0.3 m ball at δ 5e-3 (from s_u ≈ |C'|/ρ; not run).
- `OutsideDomain`, `NetUnbounded` as today.
- The gap-1e-4 union at δ 2e-2 (`FoldedTriangle`), until its cause is read.

8. RECOMMENDATION
Build (a), taking per axis the smaller of its lever and chart-map readings, in `Interval`, and admit the net in `chart_image`. Nothing in the trimmed lane. It is the smallest certified change, it is tight to 5 % on every measured image, and the cone's projected-spline half comes with it for free (cone×rod meshes today with the refusal lifted alone; the cone × conic half is not touched). I would NOT build subdivision now: on these fitted sections it buys at most 5 %.
What would change this: a requirement to mesh coarse spline carriers on these charts (then add (c) behind the window, halving a span only while its window reaches the singular set); or a ruling that the lever form alone is wanted for simplicity (then accept 1.8x on v where the carrier crosses the gradient, and 7.8x on the teapot torus's u, which is still only 2 chords there).
Owed before or in stage 2: the fold's cause, read at its raising site on a tree with PR 7573 merged if it has landed.
Open for your ruling: (i) lever-only or min(lever, chart-map); (ii) whether a net image whose span window reaches a torus's singular set keeps `UnsupportedCurve` or gets a typed variant; (iii) whether rows should also pin the 2x triangle count against the rectangle lane or leave it to PR 7615.
