STRATA REVIEW
PR 9718 `embed/rest-head-strata` @ a3a86a0c8b (unit diff 2b81a56124...a3a86a0c8b). Probe branch: `embed/strata-review-b902f6` (26d8baebc2 probe, cffe3e80f0 mutant switch). No PR opened.

## Verdict: APPROVE-WITH-FIXES
No MAJOR. No wrong `true` found: every stratum bounds from above to points of the face, by inspection, and a randomized closed-form oracle found 0 violations in 1,114 pieces read within. Three MINOR test gaps. Two of them are DEMONSTRATED by mutants that survive every row of the unit: a wrong-`true` circle mutant (M7), and the `plane_feet` fix (M6a/M6b).

## Findings
**MINOR-1 (test gap, DEMONSTRATED). The circle stratum's height term is pinned by no row.**
- M7 replaces `√(h²+k²)` with `|k|` in `off_edge` (`part_distance.rs:1411`). That is a wrong `true` for a piece above or below the arc's plane.
- All 40 rows of the unit stay green. Only my disc/cap probe goes red.
- Every circle piece in `a_piece_is_read_against_an_edge_only_where_its_feet_lie_in_its_span` lies in the circle's plane (h = 0).

**MINOR-2 (test gap, DEMONSTRATED). The `plane_feet` hull rule (`:595`) is pinned by no row.**
- M6a (the old `lo ≤ 0`) and M6b (the hull dropped) both pass all 40 rows, `a_straight_part_beside_a_plane_face_is_read_by_its_projection` included.
- Measured with the ignored `what_the_rests_come_to` row at f64:

| | Pyramid s=1e-3 | Pyramid s=1e-6 |
|---|---|---|
| head | 144 Floor, 10348 cuts | 10314 cuts |
| M6a | 12 `Cuts` + 132 Floor, 58552 cuts | 12 `Cuts`, 58518 cuts |

- The author's claim (twelve apex heads spend `RUN_CUTS`) reproduces. The pyramid row stays green under M6a because its rests still read `Clear`.
- The head-cut counter this PR adds is the instrument that could pin it, and no row asserts it on the pyramid.

**MINOR-3 (test gap). The surface stratum's other arm is unexercised.**
- This is a curved piece, or any piece over a non-plane carrier, placed by itself at reach `d` (`on_surface`, `:1458`).
- No topo row reads it on a cylinder, the only non-plane carrier where it can answer `Inside`: `chart_singular` rules out sphere, torus, spindle and cone.
- M8 (that reach read as 0) survives every row and my probe too. Its cost is small, because the station's distance `off` sets a floor on the reach.

**NOTE-1 (doc or claim only). `plane_feet`'s causal story is not what the mutants show.**
- The PR body, "Built: item 3" and the `plane_feet` doc say the stall came from such a chord being "read as a line with no decided direction … placed `Undecided`".
- M6b reads every projection as a line, the hull never, and gives 144 Floor at 10344 cuts: no stall.
- M6a stalls. It differs from the head only in that band, which suggests the old split (hull at `lo ≤ 0`, line just above it) is what stalls, not the line reading. The mechanism is unverified, and the hull is needed on none of these bodies.

**NOTE-2 (test gap).** M2, `inside_span` taking the brackets' near sides (non-strict), survives every row and my probe. The error is at ulp scale and probably cannot be pinned, but no site says so.

**NOTE-3 (test gap).** The taper rows accept `reached <= 1.01*leave` (near_run_bodies/rows.rs, `the_tapers_head_reaches_its_leave`). A head read up to 1% past its leave is a wrong `true` that passes.

**NOTE-4 (test gap).** The taper with P's chart turned 45° was a diagnosed failure: 5.8e-4 on `Cuts` in the baseline's item (d). It is measured only in the `#[ignore]` row `the_tapers_heads_measured`, and no row pins it.

**NOTE-5 (doc or claim only). The changed double is sound but is not "as the real placement does".**
- The double (`part_distance.rs:2905`) answers `Inside` for any line or point set strictly inside the square.
- It ignores `within`, the stops' certified error and the station. The real `near_region_lifted` answers `Undecided` within the stops' error and `Outside` off the square; the double never answers `Outside`.
- So the double is more generous near the trim, and true geometrically. The row's verdicts at the ends rest on the edge stratum, which is not the double's.

**NOTE-6 (cost).** For pieces concentric with an arc, the circle stratum's mean value is second-order loose, since `ρ̂` is read over the box. On the sphere cap 0 of 500 concentric arcs read within; on the disc, 199 of 500 do, through the surface stratum.

**NOTE-7 (pre-existing).** The vertex stratum reads the stored vertex point, which lies a residual off the carrier, not exactly on the face. The old arms read it the same way. The ε in the level is presumably what absorbs it; no site says so.

## Claims
1. **HELD by inspection.**
   - The straight case is convex at the ends; the curved case takes the enclosure's farthest point.
   - `boundary_of` (clearance.rs:6436) inserts every loop member's `member_point`. A lone vertex, a seam vertex and a null edge's vertex are each a point of the closure (caveat NOTE-7).
   - M1 (the vertex read at the middle) goes red on 9 rows.
2. **HELD.**
   - `inside_span` is strict, and the foot parameter there is within the true span: `Line::param` is the carrier's own parameterization.
   - Line, straight piece: the foot is affine and the norm of `(q−o)×d` is convex. The parallel case is the same.
   - Line, curved piece: both terms are present with `c′(T)` and `T − tm`. M4 and M4b are red on the edge row and my probe (cube top: 404 violations).
   - Circle:
     - `√(h²+k²)` is monotone in two enclosures.
     - Near the axis, `lo(off_axis) ≤ 0 → None`.
     - The sector is read in the arc: the meet under 3.2 (a subset between π and 3.2), the complement above. The circle is right-handed (conic.rs:214).
     - M3 is red only on the edge row. A full rim made of two half arcs makes the sector harmless on bodies.
   - An ellipse or a spline returns `None` at `as_circle()?`.
3. **HELD.**
   - Plane: one exact form, so "both ends" is safe.
   - Cylinder: `|ρ−r|` is exact.
   - Cone forms (the double cone's lines), sphere, torus and spindle never reach `Inside` (`chart_singular`).
   - A spline has no forms.
   - The placed set is every carrier point within `max(d, off)` of the piece, under r/4, so each foot is in it and unique.
   - The plane arm's set is the projection or its hull, which holds every foot. A1 and M5 are red on 6 and 8 rows; M9 is red on 8.
4. **HELD.** The hull of the two end boxes is convex and holds the segment. `by_projection` can now answer `Outside` where it answered `Undecided`, soundly. No row observes this (MINOR-2).
5. **HELD.** `station_near` returns a point only on `Some(In)` at a uv inside root. `hi(separation(enc, mid))` is a sup over boxes, and the distance is 1-Lipschitz.
6. **HELD.** Every removed arm was a sufficient condition for `true`, so removing it loses only `true`s, which costs cuts. A4 (the Lipschitz arm first) survives as reported: the order is cost only.
7. **PARTLY.** Sound, but more generous than `near_region_lifted` and never `Outside` (NOTE-5). The row's doc still holds: M9 turns it red.
8. **HELD.** The counter is `#[cfg(test)]` thread-local in `probe`, with no production state. nextest runs each row in its own process, and `cargo test` threads have their own counters. If `rest_census` ever ran parallel inside, counts would undercount, never cross.
9. **Runs, re-run at this head** (one binary, `STRATA_MUT=<name>`, 40 rows: `part_distance::rows`, `rest_rows::*`, `near_run_bodies::at_f64::rows`, the taper rows, my probes).
   - The author's mutants:
     - A1 (surface arm without the placement): red, 6 rows: `a_piece_is_within_the_level_…`, both probes, both pyramid rows, `oracle::every_rest_of_the_planar_bodies…`.
     - A2 (span check dropped): red, 7 rows: both strata rows, both probes, both `necks_pinch`, `oracle::planar`.
     - A3 ("both ends" on a circle): red only on `a_piece_is_read_against_an_edge_…`.
     - A4 (Lipschitz arm first): survives.
   - Mine:
     - M1 (vertex read at the middle): red, 9 rows: the face row, both probes, the necks' 4, both oracles.
     - M2 (span non-strict): survives.
     - M3 (sector dropped): red, edge row only.
     - M4 (step term dropped, both): red, edge row and the cube probe.
     - M4b (offset step term only): the same two.
     - M5 (`Undecided` as `Inside`): red, 8 rows: the face row, both probes, both turned taper rows, both pyramid rows, `oracle::planar`.
     - M6a and M6b: survive.
     - M7 (circle height dropped): red, disc/cap probe only.
     - M8 (curved placement at reach 0): survives.
     - M9 (flat straight piece's distance read at the middle): red, 8 rows: the heads row, both probes, all 4 taper rows, `oracle::planar`.
     - M10 (straight line piece's foot check dropped): red, 4 rows: both strata rows, the cube probe, `oracle::planar`.
10. **Cost and filings.**
   - Timed at gate settings, `-j 2`:
     - The strata rows: 0.016, 0.045 and 0.016 s (the heads row).
     - The taper rows: 0.058, 0.090, 0.065 and 0.112 s.
     - `walls_parting_…`: 0.376 and 0.383 s. That is over the 0.25 s bar, but the row is in `profile.ci`'s slow set, as `.config/nextest.toml` says. My times sit between the brief's 0.29/0.30 s and the toml comment's 0.57/0.55 s.
   - Head cuts reproduce the body's table exactly (3168, 10348, 10314, 3152, 3176, 5700).
   - The README row is a description that moves with the code, not a design choice, but it describes 9713's code (NOTE in Spec deviations).
   - The libm scope is a conic-gate `Circle::frame` scope (clippy.toml:55). The gate pins every `disallowed_methods` scope by count, which is its intended means, and `off_edge` holds no libm call (`sqrt` and `powi` only).
   - "Built: item 3" and the body: the cut counts hold. NOTE-1 is an unverified mechanism. The EMBEDCORNER 48 bodies and the lens wall were not re-run by me.
- **The known red** (`--test all`): its only failures name `SELF_INTERSECTION_COLLAPSE_MONOTONE` and `SELF_INTERSECTION_COLLAPSE_SIDE`, nothing of this unit's.

## Style
Questions exercised: Q1 (the prose grep `verbatim|re-derived|…` was clean, plus a shape and constant grep), Q2, Q3 (by mutants), Q4 (grep for `foot_on`, "station arm", "chart-box"), Q5, Q6, Q7, and Q8 in part. For Q8 I read `part_distance.rs` lines 1–760 and 980–1570 and the diff's rows, not the whole 3.4k lines.
- **`part_distance.rs:1253` (`Stretch::of`), `:675` (`piece_of`), `:395` (`by_placement`), `:623` (`off_carrier_along`).**
  - Four spellings of "a span's enclosure, middle, derivative, step", each with its own NURBS fallback: `None`, whole space, `?`, and 0 respectively.
  - `Stretch` and `Piece` (`:199`) are near-parallel structs.
  - This is the "fix mints a fresh copy" shape. `sure`
- **`:1478` (`off_surface`) and `:623` (`off_carrier_along`): the same mean-value expression `g + ∇g(box)·c′(T)·(T−tm)`, once from above and once from below.**
  - The step is spelled two ways: `span − from_f64(tm)`, outward, and `Interval::from_bounds(t0 − tm, t1 − tm)`, f64 subtractions that are not rounded outward. The second is pre-existing and arguably a hair unsound for a bound from below.
  - The two should be one home. `likely`
- **`:1358` (`off_edge`), line arm: re-spells the line's foot parameter and offset as `(q−o)×d/|d|`, beside `Line::param_and_offset` (geom curves.rs:964), which is documented as "the one spelling".** The cross-product form serves the derivative, but the straight case could read the line's own. `likely`
- **`:1383` (`off_edge`), circle arm: forms a point's direction about the circle's centre itself (`radial`, `direction_and_length`, cross with `n`), under an `expect(disallowed_methods)` on `Circle::frame`.**
  - It is a new member of the class filed at `work/conic/a-point-direction-read-about-a-circles-centre-…-spell-it-themselves.md`, though it does handle the axis (`None`).
  - Name it in that file, or read through `Conic::azimuth`. `likely`
- **`:1331` `PAST_A_HALF_TURN = 3.2`: a magic angle.** The arcs between π and 3.2 read the meet, which is a subset, so the constant only moves cost. Its doc says why 3.2 suffices, not why the meet branch is right there; the comment at `:1398` does. `unsure`
- **`:1014` `probe`: a third per-thread test instrument in one file, beside `ask_times` and `witness_stats` (`:1882`, `:1935`), each with its own `thread_local` and take/reset idiom.** `head_cuts()` reads and resets in one call, so `report` and `tapers_head` both open with `let _ = head_cuts();`. `likely`
- **`:1177` `piece_within` widened from private to `pub(super)` so a `#[cfg(test)]` door (`clearance.rs:467` `piece_within_of`) can reach it.** A production visibility moved for a test. The `expect(dead_code)` reason, "read by the rest ask … in a follow-up", is still true of it, and of `Stretch`, `off_*`, `on_surface`, `inside_span` and `station_near`: all are reachable only through `within_band_from` → `split`, which is itself dead. `sure`
- **`:1207` the middle arm re-forms `arcs()` and calls `station_near` inside `piece_within`.** The strata and the middle share `off_vertex`/`off_edge` (one home, good), but `station_near` is asked only in the middle arm, every time the strata fail, which is the costliest place. `unsure`
- **`:595` `plane_feet` doc: "the hull … where its length is not decided within a factor of two".** The factor is un-derived: M6b shows no hull is needed on the measured bodies, and M6a shows the old threshold stalls. Nothing pins 0.5 (MINOR-2). `likely`
- **`:2905` the test double re-implements "strictly inside the unit square" by `structure_bracket` on x and y.** It is a parallel, hand-written placement whose contract is documented in a comment (NOTE-5), and nothing keeps it in step with `near_region_lifted`. `likely`
- **near_run_bodies/rows.rs: `polyhedron_restated` and `the_taper_restated` add a `&dyn Fn` hook to two builders for one caller (`the_taper_charted`), which serves only an `#[ignore]` measurement row.** `likely`
- **near_run_bodies/rows.rs: the turned taper row stands down "under ε 1e-9 the posed bodies are not built".** It ran at the default ε here and went red under M5, so the stand-down text and condition should be re-read. `unsure`
- **README `cell_region` row: grows by another clause of the placement's mechanism** (stops cleared by a near run less the reach, one station). It is the Q8 accumulation shape in a design page. `unsure`
- **Class note for the fix pass:** the mean value appears in three readers here (`off_surface`, `off_edge`'s curved line and circle, `off_carrier_along`). Any fix to the step or derivative spelling should sweep all of them. `likely`

## Spec deviations
- **Reported by the author:**
  - The ellipse and spline edges get no stratum, so the lens wall stays `InBand 1.4e-9`. This is consistent with decision item 3 ("a carrier with no closed-form foot keeps the Lipschitz arm and, with item 1, refuses on budget").
  - `plane_feet` changes the placement unit's `by_projection`.
- **Not reported:**
  - The README row describes 9713's placement (`Near`, `near_region_lifted`) from inside 9718. If 9713's running fix pass moves the placement, this row must move with it.
  - The 45° chart-turned taper is measured but not pinned (NOTE-4).
  - `piece_within` is widened for a test door.
  - The `plane_feet` fix has no row (MINOR-2).

## Rubric
- **Idiom and structure: 4.** The strata are small, each documented with the direction of its bound. They share one point-stretch home with the middle arm, but there are four span-enclosure spellings and a duplicated mean value.
- **Test quality: 3.** The rows are two-sided and the oracle rows catch most wrong-`true` mutants. But M7 (wrong `true`), M6a, M6b, M8 and M2 survive, and the taper's upper bound has 1% slack.
- **Doc and comment honesty: 4.** The docs state every bound's direction and set accurately. NOTE-1's mechanism is unverified, and NOTE-5's "as the real placement does" overclaims.

## What I executed / read
- **Executed:**
  - Built at gate env (opt 1, `CARGO_BUILD_JOBS=3`).
  - The unit's 66 rows at the head: green, 306 s.
  - The 17-variant mutant sweep (40 rows each).
  - My oracle probe, `clearance::strata_probe`: cube top 3000, disc 2500 and cap 2500 pieces; 286/396, 653 and 65 read within; 0 violations at the head.
  - The pyramid, neck and tongue census at NONE, M6a and M6b.
  - The timing of the new and edited rows.
  - The known-red roster row.
- **Read only:** the placement (`near_region_lifted`, `NearRun::of`), DESIGN `[topology.tiers]`'s head clauses, the work row (items 1–4, both "Built"), the PR body, and the README, libm gate and nextest edits.
- **Not run:** EMBEDCORNER's 48 bodies, the lens wall, the ε sweep, fmt/clippy/rustdoc, and the full fast set.
- **Wall clock:** about 80 min (05:08–06:28 UTC).
