PR 9718 at 6ec1163e24, read as `git diff origin/main...6ec1163e24`. Probe branch `embed/strata-review-7a4c3c` (254ab77d7b, pushed; the fix head merged in with its tree taken whole, not for merging).

No MAJOR, no MINOR. The new premise check is a bound from above on every carrier I could put to it, and nothing uncertified comes out small.

## 1. My findings
- M1 (the curved piece's foot step unpinned): **closed**. With `t = line.param(s.mid)` alone, `a_piece_is_read_against_an_edge_only_where_its_feet_lie_in_its_span` and `a_piece_is_within_the_level_of_a_face_where_one_stratum_decides_it` go red.
- M2 (`inside_span`'s strictness): **closed**. Brackets read at their near sides: the edge row goes red (its wide-ended spans).
- M3 (the hull rule): **closed**. The old rule (`lo(length) <= 0`): both `every_rest_of_the_slotted_pyramid_clears_at_every_slot_width` rows go red, on their heads' stops. Factor one, see 5. Those two rows are in the slow set, so the old rule is caught per PR only where the diff selects them.
- M4 (brackets, not the vertices' error): **closed another way, and it holds**. The text moved, not the code. The span read is the stored curve's own (`curve.params()` lifted), so a foot past the far side of a bracket is a point of the stored edge whatever the vertex's error. Downstream takes the foot only for a distance from above: `farthest_from_edge` returns a number, `piece_within` compares it to the level, and no placement or side is read from it. It is a point of the face's closure in the same sense a stored vertex is, to the level's ε, which `farthest_from_vertex`'s doc now says.
- N1 (the double): **closed**. The heads row reads the engine's region door on the described cube's top; no double is left.
- N2 (a reach lost on the lens section): **my finding was wrong, and the fix pass says why**: the baseline's 2.1e-8 is a parameter, a chord of 1.1e-8 at radius 0.53. The arithmetic holds; I did not re-run the lens wall.
- N3: the 45° taper is now inside `the_tapers_head_reaches_where_its_edge_leaves_the_level`. **Closed.** EMBEDCORNER's 48 bodies stay a measurement, as before.
- N4, N5: the toml's times are measured alone now. Here: `walls_parting` 0.47 and 0.53 s, `every_carrier_floor_…` 0.195 s (the toml says 0.28 s and holds it in the slow set).
- Other items, by reading: 5 (the drum row exists and reach-as-zero turns eight rows red), 11 (`Stretch` is the one home of enclosure, middle, rate and step; `forms_along` of the mean value), 12 (the `farthest_from_*` names, `within_by_surface`, `is_plane` read from the surface), 13 (`param_and_offset` in the straight case with the reason at the site; `head_cuts_of` scoped; `piece_within` private again; `exact_segment`). Done as asked.

## 2. The new soundness code
- **Each form is at least the distance.** Plane, sphere, cylinder: the form is the signed distance. Ring torus: `√((ρ−R)² + h²) − r`, exact on and off the axis. Cone: each whole line's distance is at least the double cone's (a point with ρ ≥ 0 is no nearer a line's far half than its mirror's near half), so the least of the two greatest magnitudes bounds the greatest of the least. That is a distance to the double cone, not to one nappe; it does not matter today because `near_region_lifted` leaves a cone, a sphere and a torus undecided before the premise is read (`chart_singular`, then `one_disc_radius`), so the premise decides on a plane and a cylinder only.
- **Probe, DEMONSTRATED sound**: `probe_a_pieces_farthest_from_its_carrier_is_from_above`, the rows' own five carriers and 85 pieces (chords through the axis, the centre, the apex, the torus's spine), each whole and in sub-windows of 1/4, 1/32, 1/512 and 1/16384, plus boxes of five widths about its points: 14 450 readings a carrier, 72 250 in all, never under the sampled greatest distance. Finite on 14 250 to 14 450 of them, within twice the truth on about 13 800.
- **Uncertified values.** `hi` reads `+∞` for poison and for a bracket that is not ordered, so `NaN` never comes out: `structure_bracket` needs `lo <= hi`. A direction over a box holding the axis is a quotient by an interval holding zero, which the backend returns unbounded, so the form's high end is `+∞`. Probe `probe_a_farthest_that_does_not_certify_is_no_small_bound`, on each carrier: a NaN coordinate, all NaN, an unbounded coordinate, an infinite one, a turned bracket, a NaN span end or start, an unbounded span, a span of turned ends: every one `Some(inf)`. The frame's origin reads its true distance (0, 0.7, 0.7, 0, 0.7). On one form of a cone going infinite the other still bounds, since each form bounds alone.
- NOTE (BY-INSPECTION): it answers `Some(inf)` where the old check answered `None`. `within_by_surface` and `by_projection` hand that same number to `Near` as `within`, and `inf > inf` is false, so the premise passes. The set is still undecided, by `within.partial_cmp(&quarter) != Some(Less)` three lines on (an infinite reach is not under a plane's infinite quarter). Sound, but held by that line and not by the premise.
- NOTE: a span whose ends are turned (`a > b`) is read as the same segment over a plane (`Some(1.248)`, a true bound for it) and as `inf` on the other carriers. No caller builds one.
- **The step.** `Interval::from_bounds(t0, t1) − middle(t)` is interval subtraction, outward, over the window `(place(a).0, place(b).1)`. The rate is the carrier's derivative over that same window; a spline's is hulled over every knot span the window meets (`span_deriv`), and `None` there leaves the set undecided. Dropping the step (mutant) turns five committed rows red, among them `a_straight_part_beside_a_plane_face_is_read_by_its_projection` and `the_projection_clears_only_what_its_premises_hold`.
- **`forms_along` both ways.** `off_carrier_along` takes `least_magnitude` (certified ends, zero where not) and the least over forms; `farthest_from_carrier` takes `hi(|g|)` and the least over forms. Each is the right end. Reading `lo` in place of `hi` (mutant) turns `cell_region::margin_rows::a_set_about_a_piece_that_leaves_the_carrier_is_undecided` red; dropping the premise in `near_region_lifted` turns the same row red.

## 3. The hull's mechanism
The new account is true as far as I traced it. On the pyramid at f64, chords with a low end above zero and at most half the high end, first 400 of them:
- under the old rule 386 are placed `Undecided`, 246 of them with `lo/hi` under 1e-6 (for example `lo 8.4e-22, hi 1.53e-15`);
- under the new rule the same chords are hulls and all 400 are decided (102 `Inside`, 298 `Outside`);
- with no hull at all the pyramid row passes, as the table says.
NOTE (doc): the text gives the low ends as 1e-24 to 5e-23; the first ones I traced run 4.9e-23 to 8.4e-22. The mechanism does not turn on it.

## 4. The tests' shape
None can pass empty that I found.
- The taper rows assert the head's stop is `Some(Floor)` (a missing head is red), the reach in `0.9·leave ..= leave + 8ε·leave/level` (1.6e-7 of the leave), and at most 400 cuts against a measured 313 to 353.
- The pyramid rows assert every head's stop and 12 000 cuts against about 10 300; one head on its budget adds some 4 000.
- The heads row bounds the half circle's heads by the leave plus `8ε` of parameter, and reads the real placement.

## 5. Mutants (all behind `STRATA_MUTANT` on the probe branch)
- near sides (6): the edge row.
- foot step (9): the edge row, the face row.
- **factor one, always the hull (11)**: the face row, all four taper rows, both pyramid rows. Seven rows.
- old rule (12): both pyramid rows.
- reach read as 0 (14): the face row, the heads row, four taper rows, both pyramid rows.
- premise dropped (15): the margin row above.
- mean's step dropped (16): the edge row, the face row, the two projection rows, both `the_necks_pinch_…`.
- `lo` for `hi` (17): the margin row above.

The pyramid's 1.2 s to 5 s: the surface stratum places every piece it reads, a near run per stop of the wall for each, where the head before read a cell. Here 4.99 s and 4.63 s alone.

## Ran
Gate profile, opt 1. At the head unmodified: the unit's fast rows 38/38; the pyramid pair, the `walls_parting` pair and `every_carrier_floor_…` serially. On the probe branch: the two probes; the eight mutants over `part_distance near_run_bodies rest_rows margin_rows cell_region` (40 rows) and over the pyramid, `walls_parting` and `necks_pinch` pairs; three traced pyramid runs (old rule, head, no hull); the rustdoc step, clean. Read only: the work row, `fix-strata.md`, `cell_region.rs`. Not run: tests/all, sweep, other ε, EMBEDCORNER, the lens wall, hosted CI.
Time: 30 minutes by this container's clock, two cold builds among them.
