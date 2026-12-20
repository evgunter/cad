# R1 delta, PR 9652 (flat cone), on 57d388b5ed

Received 2026-12-20T21:25:58Z from `session_018u3gVG3GJ2W9F9ZoAChBRj`. Verbatim:

9652 DELTA OPEN — on 57d388b5ed. No MAJOR and no regression found; one MINOR test gap and two doc items remain. Nothing here is a soundness finding.
Probes: `embed/flat-cone-review-eb4fbd-delta` @ dbc0283732 (57d388b5ed + env-switched mutants on the one door + my two crossing probes; not for merge). Wall clock 1 h 05 min (20:22Z–21:27Z). Line numbers are 57d388b5ed's.

**Not covered:** the branch has moved to 8a1b28f052 (76b4287b20, the flat-cone row at 100ε, and a main merge). I checked the head you named. `a_flat_cone_on_its_base_holds_in_every_pose` is red on it as you said (`SliverJoin … contact_touch` at the revolve, self_intersection…rs:741) and is out of this verdict.

## Remaining
- **MINOR (test gap, DEMONSTRATED): the centred meet that is left is unpinned.** The fix removed the meet on the framed path (rates_on 19379). The one that remains, box ∩ world-centred on a C¹ spline (19390), is now reached by `rates_on`, `tied_read` and `plane_side`. Mutant `no_meet` (19379 returning the direct reading always): 0 red on the topo+sweep fast sets (8535) and `half_bodies…` green. Before this PR the cone rows of `rates_on_rows` pinned that form; their fixtures now read framed, so the PR took the pins away from the code it kept. Fix-list item 1.1's two choices (pin it or remove it) are both still open for this arm.
- **MINOR (doc): stale sentences the pass left.** injective.rs:19466-19467 "[`the_centred_rate_decides…`] is the row that goes red with the form off"; 19719-19721 "if the guard is inverted (the cone rows above then lose their centred form)" — the cone rows read no centred form now. The two rows `rates_on_rows::the_centred_rate_holds_the_rate_on_every_term` and `…the_centred_rate_decides_a_ruling_near_a_graze_where_the_box_does_not` keep "centred" in their names for a reading with none in it (their docs were corrected).
- **MINOR (doc, yours): the PR body is still the first one.** It says "the framed direct reading meets the framed centred one", "`Presented::jet_along`", "Only the geom row kills [leg-sign]", and "the leg-sign mutant survives b[oth]" in Review; fix-list 3.6's four statements are not in it. Its tour paragraph is new (0 to +3% alone); I did not re-time the tour.
- NOTE (by inspection, sound, not in a row): on a spline chart `curving` and `cornered` now take their speed divisors from `p.jet()` (the net's `rect_jet`, 2321, 2371) where they read `along_twice` (the jet at the intervals), under a curved ψ too. `cornered`'s direct mixed term on a spline is in the four-sites row; this is not.
- NOTE: `jet_on`'s new guard `(x, y) != (self.x, self.y)` (4052) changes what a flat presentation on a spline reads (the net's whole line, where the base re-entered its own `OnceCell`). No row names it.
- Style, `likely`: `dotted_first` hands back `xx`/`yy` as the whole line dotted with `n` (4141) and relies on its three callers not reading them; the type lets them. Style, `unsure`: the cache key (4088-4104) leaves out `n`'s decoration, so two directions with equal bounds and different decorations share an entry.

## Fix list, item by item
- 0 main, `map_scalar` → `walked`: done; fast sets build and pass.
- 1.1 framed meet: removed with its second call (19379-19381). See the first MINOR for the arm that stays.
- 1.2 routed sites: **closed.** `injective::framed_rows` (5 rows, 5–8 ms each alone). `world`: all five red, with the lens row. Per site, each switch reddens exactly its own row: `world_curving` → `curving_reads_a_turned_cylinders_side_in_its_frame`; `world_cornered` → `cornered_reads_a_turned_spheres_corner_in_its_frame`; `world_corner` → `a_corners_sine_at_a_turned_pole_is_read_in_its_frame`; `world_rates` → `a_tied_sides_departure_is_read_in_its_frame` and the lens row; `world_monotone` → `monotone_reads_a_turned_cylinders_cell_in_its_frame`.
- 1.3 body row: **closed.** `half_bodies_of_revolution_hold_in_every_pose`, slow set, 4.6 s alone (4.9 s in a run). Red under `leg_sign`, `cos_sin` and `no_cross`; green under `world`, `ends`, `transposed` (not its job). `leg_sign` also reddens 19 fast rows, `cos_sin` 9.
- 1.4 meridian row renamed `a_side_on_a_meridian_reads_a_plane_through_it_as_zero`, doc says what it pins. I did not re-run `onside`.
- 1.5 lens asserts `Some(Ok(Sign::Positive))`; 0.169 s alone (was 0.190). 1.6 fuzz is interval disjointness against `Surface::<Interval>::jet`·n with no slack; red under `leg_sign`, `cos_sin`, `ends`, `no_cross`. 1.7 `gated_to` names the four files. 1.8 the world-looseness assertion is gone from `along.rs`; the lens doc states the pose-free reading.
- 2.1 one door (`Presented::dotted`/`dotted_first`/`dotted_to`) at all five sites; 2.2 named `Partials`; 2.3 one chain rule, `Map::chained` (`transposed` there: 48 red); 2.4 the world second partials are read only under a curved ψ.
- 2.5 cache: **no defect found.** `cache_check` (every hit recomputed and compared bit for bit, panic on a difference): clean over the topo+sweep fast sets and `half_bodies…`. `no_cache`: same verdicts.
- 3.1 on_side row: P4, E, with its reason and the three-row measurement. 3.2 retitled to analytic charts. 3.3 done but for the two sentences above. 3.4 all six points are in `jet_along`'s doc; its code is unchanged from d74ad080b3, so my first review's fuzz result carries. 3.5 the route sentence is in the rates row.

## Regressions looked for
- geom+topo+sweep fast sets at 57d388b5ed: **9291 of 9291 pass**, no row ≥ 1 s. I built no base at 338105c262 for a name-by-name compare; with zero reds there is nothing to compare.
- Crossings: my sphere probe (−0.05, −0.01) and torus probe (+0.05, +0.01), 3 poses × 2 scalars: all `Crossed`, with receipts identical to the first review's (same discharged and split counts), 13 s and 48 s. The author's tipped-cone row: green, 35 s.
- The two lens-walled rows moved to the slow set (cb0166ec17): main's doing, not this pass's. Alone, direct binary, three runs: main 338105c262 0.38 / 0.54 s; this head 0.37 / 0.51 s; they were 0.26 / 0.27 s at b33772d2e6.

## Executed vs read
- Executed: one instrumented gate build of 57d388b5ed; the fast sets; the slow rows named above; 14 switch runs (`cache_check`, `no_cache`, `world`, five `world_<site>`, `no_meet`, `leg_sign`, `cos_sin`, `ends`, `no_cross`, `transposed`), each over the topo+sweep fast sets, geom's `surfaces::along`, and `half_bodies…`; alone timings; a sweep build of main's merge base for the lens-walled timing.
- Read: the PR's whole diff of `injective.rs` against main (889 lines), `along.rs`, the lens row, the five row files, nextest.toml's change, the fix brief, the PR body. Not run: `onside`, the tour, fmt/clippy/run-gates, hosted CI.
