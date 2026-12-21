STRATA REVIEW
PR 9718 at a3a86a0c8b (base 2b81a56124). Probe branch: `embed/strata-review-7a4c3c` (ccd4081f09, pushed; not for merging).

**Verdict: APPROVE-WITH-FIXES.** No wrong `true` found: none by reading, none in about 84 000 seeded random readings against closed-form distances. The fixes owed are test gaps (three mutants survive, one of them a soundness-bearing term) and claims that outrun their pins.

## MAJOR
None.

## MINOR
M1. **The foot parameter's step term in the curved-against-a-line case is pinned by no row** (test gap; DEMONSTRATED). Mutant: `off_edge`'s `t = line.param(s.mid)` with `+ s.d1.dot(d)/d.dot(d) * s.step` dropped. All 34 fast rows of the unit, both `walls_parting_shallowly_…`, both `the_necks_pinch_…`, both pyramid rows and the planar oracle stay green. Under it my probe reads a wrong `true`: an arc across the end of the cube top's edge read within 1e-3 with a point 1.068e-3 off, and `off_edge` read 7.19e-3 where the truth is 7.44e-3. The edge row's one curved piece (the touching arc) sits in the middle of the span, so its feet's range is never the deciding thing.
M2. **`inside_span`'s strictness is pinned by no row** (test gap; DEMONSTRATED as a surviving mutant). Mutant: the brackets' near sides `(a.0, b.1)` and `<=`. Green everywhere above, and in my probes too: every span in the rows, and every `f64` body's span, is a point interval, so the two sides of a bracket are one number. No row gives a span a bracket with width.
M3. **The `plane_feet` hull rule is pinned on one side only, and the defect the PR says it fixes is pinned by nothing** (test gap; DEMONSTRATED). Mutants: (a) the old rule `lo(length) <= 0.0`; (b) no hull at all. Both green on every row above. Under (a) the pyramid rows pass in 13.8 s and 15.6 s against 4.1 s and 4.2 s here: the twelve heads spend their budget and no row reads a head's stop or its cuts there. Only "always the hull" (factor of one) goes red (six rows). Under (b) even `a_straight_part_beside_a_plane_face_is_read_by_its_projection` stays green, so no row holds a piece square to the plane.
M4. **Design item 3 says an edge's feet lie in its span "past the end vertices' error"; the code reads "past the end vertices' brackets"** (contract; BY-INSPECTION). At `f64` a bracket has no width, so the margin is zero. I found no wrong `true` from it (the edge as stored is the span, and the level's ε covers the model's error), but it is a deviation from the decided text that the PR body restates in its own words and does not flag.

## NOTE
N1. **The heads row's double is more generous than the placement within about 2ε of the trim** (doc or claim). Probe: a segment of the cube top's plane `m` inside its edge `y = 0`: the placement answers `Undecided` at m = 1e-13 … 1e-9 and `Inside` from 2e-9; the double answers `Inside` for any m > 0. It also ignores `near.within` and the station. The row's three pieces never come that close, so its assertions are unaffected; "as the real placement does on a whole square" is true only past the stop's error.
N2. **A reach was lost against a carrier with no closed foot, and the body does not say so** (doc or claim). The work row's own tables: the lens section's edge against the other plane stopped at 2.1e-8 before (baseline (a)) and at 1.1e-8 after. `foot_on` gave the middle arm a point of an ellipse edge; nothing does now. The design sanctions it and the verdict is the same (`InBand 1.4e-9`), but "still reads `InBand`" reads as no change.
N3. **Measured claims with no guard** (doc or claim): the 48 EMBEDCORNER bodies (156 → 0 `InBand`), the lens wall, the cuts table, and the taper with `P`'s chart turned 45° (only the ignored `the_tapers_heads_measured` reads it, and it asserts nothing). I re-ran that measurement: 313, 314, 313 cuts at both scalars, as reported. I did not re-run EMBEDCORNER or the lens wall.
N4. **`nextest.toml` and the lane disagree on `walls_parting_shallowly_…`**: the toml says 0.57 s and 0.55 s "two at a time", the lane 0.29 s and 0.30 s. Alone on this box, three runs: f64 0.43, 0.43, 0.50; Interval 0.51, 0.48, 0.49. In the slow set either way.
N5. `every_carrier_floor_is_a_distance_from_below_across_its_singular_sets`, a row the diff does not edit in a file it does, ran alone at 0.197, 0.210, 0.241 s here: under the 0.25 s bar by its fastest, with little room.

## The claims
1. **Held.** `off_vertex`: ends for a straight piece (convex), `hi` of the interval norm over the enclosure for a curved one; poison reads `+∞`. Probe: 60 000 pieces, never under the sampled truth. The boundary's vertices are every loop member's point, seam, lone and null-edge alike: all points of the closure, to the model's ε.
2. **Held.** Line, straight: ends inside and the greater end distance. Parallel pieces are the same case. Line, curved: both mean-value terms are there (`c′·d/d·d` and `c′×d`), each times `step`, each enclosed; M1 says the first is unpinned. Circle: `√(h² + (ρ − r)²)` of two enclosures is from above; `lo(off_axis) <= 0` returns `None`, and a poisoned length reads 0 there, so `None`; the sector is read on the enclosure's radial box against the span's inner ends, the meet under 3.2 rad (a subset of the sector for any turn under a full one), the complement's union past it (sound since 3.2 > π). Probe: 11 817 line and 21 982 circle readings, worst shortfall 4.5e-17, including spans swapped, turns in 3.0 to 3.3 and a full turn, and pieces beside the axis. Only `as_line` and `as_circle` reach `Some`.
3. **Held, resting on the placement.** `off_surface` is from above (the least over forms of each form's greatest magnitude bounds the greatest of the least). A cone's two lines are a distance by the mirror argument, but cone, sphere and torus charts are singular, so the placement leaves them `Undecided`, and a spline has no form: the stratum decides on a plane and a cylinder only. A piece placed by itself at reach `d` holds every foot (each is within `d` of its point); `d ≤ level` is far under a quarter of any reach, so the foot is the one in the set. Probes on the cube's top and a seamless drum's wall, 4000 pieces at each of three levels (1.1e-8, 1e-5, 1e-3): 1655, 1894, 2219 and 1569, 1887, 2245 read within, none with a sampled point past the level.
4. **Held; one question answered yes.** The hull of the two projected ends holds the segment (a box is convex), and the placement reads every carrier point within the station's distance of it, a superset. It can move `by_projection` from `Undecided` to `Outside` (and to `Inside`, which it reads as `None`), soundly. I did not find a committed body where it does; M3 says no row would notice.
5. **Held.** The station is taken only at `Some(In)` from the point door, inside the root cell; `OnEdge`, `OnVertex` and `None` give nothing. The reach is `hi` of the interval norm of enclosure less middle.
6. **Held as to wrong `true`; cost: N2**, and a straight piece across an edge's end is now cut to the vertex's reach instead of read by its clamped feet.
7. **Held with N1.** The row still pins what its doc says; the curved piece is `Undecided` in the double as in the placement.
8. **Held.** `probe` is a `#[cfg(test)]` module with a `thread_local!` `Cell`; the one production-path line is `#[cfg(test)] probe::head_cut()`. No global state outside test builds. A reader resets then reads on its own thread.
9. **Partly falsified: M1, M2, M3.** Mutants, by the rows that go red (fast unit rows + `walls_parting`, `necks_pinch`; my probes aside):
   - surface arm without the placement: `a_piece_is_within_the_level_of_a_face_where_one_stratum_decides_it`;
   - span check dropped (line): that row and `a_piece_is_read_against_an_edge_only_where_its_feet_lie_in_its_span`;
   - both ends on a circle: the edge row;
   - middle arm first: none (as reported);
   - `off_vertex` by the middle: the face row, `the_cubes_rests_hold_…`, `the_necks_rests_…` ×2, `the_necks_pinch_…` ×2;
   - `inside_span` near sides: none;
   - sector check dropped: the edge row;
   - offset's step term dropped: the edge row; foot parameter's step term dropped: none;
   - `Undecided` as `Inside`: the face row, `the_turned_tapers_head_…` ×2;
   - factor one: the face row, the projection row, all four taper rows; old rule: none; no hull: none.
10. Cost: new rows are under 0.11 s alone (taper 0.06 to 0.11, the strata rows and the heads row under 0.05). README: a description of code that is at the base (the placement), not a design choice; it belongs to 9713's diff and will drift if that fix pass moves the code. `system-libm-scopes.counts`: the new scope is `off_edge`'s function-wide `expect(clippy::disallowed_methods)` for the conic gate (the circle's stored centre), with its owed work row; it is the kind the count admits, and it also covers the function's `sqrt` and `powi`, which are exact. "Built: item 3" and the body: see N2, N3.

## Style
Exercised: Q1 (prose sweep and a data sweep over the two files), Q2 (not blamed), Q3 (by mutants), Q4 (the removed arms' citers), Q5, Q6, Q7. Q8 partly: I read about two thirds of `part_distance.rs`, not all 3451 lines.
- `part_distance.rs:1296,1358,1478` against `:101,128,623`. `off_vertex`, `off_edge`, `off_surface` bound the greatest distance from above; `off_level`, `off_flat`, `off_carrier_along` in the same file bound the least from below. One prefix, two directions; only the docs tell them apart. `sure`.
- `part_distance.rs:1430`. `on_surface` answers a bool where its two siblings answer a distance, and its name reads as "lies on the surface". `likely`.
- `part_distance.rs:588` against `:1540`. `plane_feet` spells the plane projection by hand; `foot_uv` in the same file reads `Surface::foot`, which is that projection (`Line::square_foot`). `likely`.
- `part_distance.rs:565-569` against `:1539-1543`, and `:489`, `:512`, `:1851`. `chart_point(..).ok()?`, the singular check and `place_mid` of both coordinates is spelled five times; `by_projection`, which this diff rewrote, kept its own copy beside `foot_uv`. `sure`.
- `part_distance.rs:1253` against `:629-644` and `:680-688`. `Stretch::of` and `piece_of` with `off_carrier_along` each build the enclosure, the middle, the derivative over the span and the step, and each apply `g + ∇g·c′·step` to `signed_forms`, one for a floor and one for a ceiling. Two homes for one mean value. `likely`.
- `part_distance.rs:1362-1374,1383-1386`. The line's offset and the circle's height and radial part are written out where `geom` has `Line::param_and_offset`, `height_and_distance` and the conic's `height_of`. The mean value needs the cross form, so I could not tell how much could be shared. `unsure`.
- `part_distance.rs:1014-1030` against `:1615-1637`. Two ways to count in a test build in one file: the wholeness search's `Tally` twin types, and a `thread_local!` counter behind a `#[cfg(test)]` statement in the reading's body. `likely`.
- `part_distance.rs:1331`. `PAST_A_HALF_TURN = 3.2` is a bare number whose only argument is "a little more than π"; the turns between π and 3.2 are read by a rule that leaves part of the sector unread. `likely`.
- `part_distance.rs:1478`. `off_surface` takes `flat`, which is a fact of the `surface` it is also handed. `sure`.
- `part_distance.rs:974-1516`. The same seven-line `expect(dead_code, reason = "read by the rest ask, wired …")` is repeated on fifteen items, an `impl` block among them. True of each (the lint would be unfulfilled otherwise), and the wiring has a row. `likely`.
- `part_distance.rs:1177`, `clearance.rs:467`. `piece_within` went `pub(super)` only so a test-build door can call it. `sure`.
- `part_distance.rs:2894-2930`. The double is thirty lines of placement written a second time in a test, with its own rule for "inside"; N1 is where it has already drifted. `sure`.
- `part_distance.rs:3252`, `:2847`, `cell_region.rs:908`. Three spellings of "the line over the chord from a to b" in rows. `sure`.
- `near_run_bodies/rows.rs:1226-1245,1347-1369`. `the_taper_charted` exists only for an ignored test that asserts nothing; the body's 45° claim rests on it. `sure`.
- `near_run_bodies/rows.rs:1318-1322`. `cuts <= 1024` against a measured 313: the bar is three times the measurement, so the row cannot see the cost double. `likely`.
- `rest_rows/rows.rs:385-387`. `let _ = head_cuts()` to reset, then a second call to read: a read that clears is easy to misuse, and both callers repeat the pair. `likely`.
- `part_distance.rs:3298-3301`. `(off..=1.001 * off).contains(&d)` and the `4.0 * truth` bars are tight enough to go red on a loosened bound; good. The chord row asserts only `d >= sagitta`, so it cannot see the bound degrade upward. `likely`.
- `crates/topo/README.md:60`. One table cell is now about 250 words. `sure`.
- `nextest.toml:1569`. "two at a time" is a cost measured another way than the header's rule (alone). `sure`.
Class: the rows pin each arm where it answers and seldom where its guard is the deciding thing (M1, M2, M3). I would look next at the circle arm's `off_axis` guard and the `b − a < PAST_A_HALF_TURN` branch, neither of which a committed row turns.

## Spec deviations
Reported by the author: none named as such. Not reported: M4 (brackets, not the vertices' error); the middle arm reads a line's or circle's foot only in its span, where item 3 says "the Lipschitz arm stays" (it lost the ellipse's point, N2).

## Rubric
- Idiom and structure: 4. One reading per stratum, shared with the middle arm through `Stretch::point`; the from-above family shares a prefix with the from-below one.
- Test quality: 3. Tight two-sided bars on the distances; three guard mutants survive, one bearing on soundness.
- Doc and comment honesty: 4. Docs state direction and set; "still reads" and the double's "as the real placement does" say a little more than was measured.

## Executed and read
Executed, gate profile (opt 1, CI's `CARGO_PROFILE_*`): the unit's fast rows at the head, 34/34; the same with my probes at ε 1e-9, 1e-6, 1e-12, 38/38 each; three serial timing passes and three of the slow pair; 13 mutants behind `STRATA_MUTANT` (1 surface without placement, 2 span dropped, 3 both ends on a circle, 4 middle first, 5 vertex by the middle, 6 near sides, 7 sector dropped, 8 offset step, 9 foot step, 10 `Undecided` as `Inside`, 11 factor one, 12 old rule, 13 no hull), each over the fast rows and the slow pair plus `necks_pinch`, and 6, 9, 12, 13 over the pyramid rows and the planar oracle; `the_tapers_heads_measured`. Probes (in `part_distance::strata_review`): `probe_an_edges_and_a_vertexs_reading_is_from_above`, `probe_a_piece_read_within_the_cubes_top_is_within_it`, `probe_a_piece_read_within_a_drums_wall_is_within_it`, `probe_the_double_against_the_placement`.
The known red, on the probe branch: `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` fails naming `SELF_INTERSECTION_COLLAPSE_MONOTONE` and `SELF_INTERSECTION_COLLAPSE_SIDE` in `injective.rs` and nothing else. That build (the library outside tests) printed no dead-code warning. The rustdoc step on the probe branch is clean.
Read only: `cell_region::near_region_lifted`, the region memo, `rest_reads`, DESIGN `[topology.tiers]`, the work row, the PR body (no comments on it). Not run: the slow sets whole, EMBEDCORNER, the lens wall, hosted CI.
Stray files: my first mutant launch wrote `/mut1.log` at the filesystem root of this container; I could not remove it.
Wall clock: 36 minutes by this container's clock.
