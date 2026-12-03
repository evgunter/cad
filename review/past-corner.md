# Review B: PR 8075, past-corner (frozen head `333e53eb0f`)

**Verdict: APPROVE-WITH-FIXES.** The production change is sound by everything I could run. One PR claim
is falsified: M2 is "safe" only because the guard is in place, and nothing pins that guard. The fix is
one row, and the probe below is that row. No MAJOR.

**Executed** (probe branch `embedcorner/review-past-corner-b`, `crates/topo/src/boolean/probe_past_corner_b.rs`):
- `probe_conic_floor_fuzz`, 30,000 random circle and ellipse arcs.
  - It drives the production readers at both scalars: `carrier_touch::arc_clear_of_ball` (f64, the touch
    gate's) and `cell_region::Ball::clear_of_arc_as` (Interval, `Local::of`'s reader).
  - Each answer is checked against a sampled-and-refined true distance.
  - Ratios run 1e-3 to 30, including semi_v > semi_u and 1−1e-6. Spans run from 1e-4 to 2π−ε. Points lie
    near the conic off the arc, near the arc, at the centre, or far. Radii are set at d·(1 ± 1e-7…0.3).
- `probe_m2_exhaustion_then_intrusion`.
- The M2 and M0 mutants, applied and run.
- 168 topo rows matching `carrier_touch|face_reading|junction|touch`.
- The new body row, at head (×3) and under M0.
- One inherited slow row on main.
- CI logs of run 47053764162.

## Claims

1. **The piece walk is a sound floor: HOLDS** (sure).
   - The fuzz found 0 false clears at f64 and 0 at Interval, among 10,934 clears. 6,031 of those came through
     the pieces (the cover alone did not clear), so the new arm was exercised.
   - `sup|c′|` is `Conic::speed_hi`: a circle's `|r|` (conic.rs:1045) and an ellipse's larger semi-axis, a
     true bound everywhere.
   - `bisect::reach` is `metered_sup(|b−a|)·½`.
   - Spans are forward: `Extent::forward` refuses a reversed one, so the pieces cover the arc and not its
     complement.
   - **Premise correction:** `geom::Curve3` has no parabola or hyperbola kind (curves.rs:107), so those
     sub-claims are vacuous.
   - **"A conic on a curved carrier's chart" does not reach this floor.** Every reader passes the edge's 3-D
     certified carrier: `Local::of` at injective.rs:808, `lift_boundary` at cell_region.rs:357, and the
     gate's `curve.carrier()`.
2. **Cover first cannot clear what the pieces would not: HOLDS** (likely).
   - The cover arm is main's code, and the fuzz exercises cover-first with no false clear.
   - The last known false-high cover reading (a circle arc read a turn away,
     `work/onecopy/a-circle-arcs-distance-floor-reads-above-a-box-named-a-turn-away.md`) is closed and pinned
     by `ring_path::arc_floor_rows`.
   - I found no new cover failure.
3. **The three readers need exactly "the patch meets no point of the arc": HOLDS** (likely, by inspection
   plus rows).
   - **The gate:** `ball_clear_at` (face_reading.rs:504) reads "every boundary member clear" as "the disc lies
     wholly in or out of the face". The junction readings (reduce.rs:2531, :2603) read "the rest of the edge
     is past the spread". Both need only a sound floor, and a stronger floor cannot make the gate skip a
     touch unless the floor is wrong, which claim 1 tested.
   - **`cell_region`** and **`Local::of`** read the same floor through the same `Ball`.
   - **Rows run:** the 168 topo rows above (all pass), plus CI's kernel suite (green but for claim 7's row).
4. **The surviving mutants.**
   - **M2: argument FALSIFIED, DEMONSTRATED.** The PR says a wrong answer "would need such a stretch followed
     by an intrusion deeper than the band, which I could not build from one conic against one ball". Here is
     one:
     - The ellipse has semi-axes 1 and 1−1e-4, about its own centre. The span is [0, 1.4] and the ball's
       radius is 1−0.9e-4.
     - The walk is depth-first, earlier half first. The early stretch stays about 5e-5 outside the ball (far
       past the band) and eats all 4,096 pieces. The arc dips 7.1e-6 into the ball only past t ≈ 1.25.
     - At head this reads not clear at both scalars (correct). With M2 applied
       (`matches!(walk, Ok(None) | Err(_))`), `arc_clear_of_ball` **and** `Ball::clear_of_arc_as` read it
       **clear**.
     - The random fuzz under M2 also gives 23 false clears out of 3,000 at each scalar.
     - The production code is right; the guard is load-bearing and no row pins it. It guards the existing
       spiric and spline arms as well.
   - **M4: HOLDS** (likely). An in-band Zero settling a piece still bounds that piece at ≥ radius − band,
     and a middle point read in band stops the walk. So M4 can only drop a feature within the band. The PR's
     downstream argument (the distance arm cannot part such cells) I did not execute.
5. **Nothing certifies that should not: HOLDS** (likely).
   - The measure branch's gate files show 0 `Crosses` before and after.
   - Embedded moves 1928 → 1956 (+4 brick, +24 overrun), matching the body.
   - The tour moves 82 → 82, and the three benches read `Crosses` both times.
   - I did not re-run the census or the tour; I checked the recorded files.
   - The new body row passes locally (dev, about 125 s, three times) and is **red under M0** (26.8 s, at
     band_planar_oblique_fillet.rs:688, the Embedded assertion). So it can fail on the reading it guards.
   - CI ran it green (31 s).
6. **Other programs' ground: HOLDS** (sure).
   - The added loop in `a_cones_circle_legs…` (ruled_region_rows.rs:899-905) asserts exactly the doc's "none
     answers against another": over every differing query, all `Ok` classes agree. `KEPT_CONE` stays 29.
   - The `nextest.toml` entry adds only the new row to the slow-set list.
   - `band_planar_oblique_fillet.rs` gains only that row.
7. **CI: HOLDS** (sure).
   - Run 47053764162, sha `333e53eb0f`. `test (kernel)` failed only on
     `ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation`, at default eps, 1e-12 and
     1e-6.
   - `test (app)`, `lint`, `corrupt input` and the mesh meter are green. `gate ok` fails, following kernel.
   - **Spot-check:** `face_normal::tests::no_source_file_folds_the_bit_by_hand` is red on main `4fbb5459e`.
     It is a source scan that flags `crates/sweep/src/blend/battery.rs`, which this diff does not touch.

## Findings

- **MINOR-1** (DEMONSTRATED): the M2 safety argument in the PR body is false, and the budget-exhaustion
  guard (`containment.rs:1540`, `Ok(None)` only) has no row. Fix: land a row of the
  `probe_m2_exhaustion_then_intrusion` shape beside `a_ball_in_a_short_arcs_annulus…`, and correct the PR
  body.
- **NOTE-1:** the brief's parabola/hyperbola premise is wrong. There is no such `Curve3` kind.
- **NOTE-2** (likely): on a circle the cover's nearest distance is already the arc's own. The open issue
  `work/boxes/arc-distance-floor-picks-its-follow-up-reading-by-kind.md` says so. So the piece walk after a
  circle's non-clear cover can never clear and only spends up to 4,096 evaluations per query. That cost
  lands in `Local::of` for every cell × edge near a circle. Unmeasured.
- **NOTE-3** (sure): two open issues' premises now read stale.
  - `arc-distance-floor-picks-its-follow-up-reading-by-kind` still says the walk follows "a spiric and a
    spline only".
  - `work/splice/the-touch-floor-reads-a-curved-arc-apart-from-the-pieced-arc.md`'s title is scoped to
    "a spiric or spline arc", and its coarse-bound concern now covers conics too.
  - The PR touches neither.
- **NOTE-4:** a local-run hazard, likely. One head run failed like M0. It came after a `main` worktree built
  `topo` into the same `CARGO_TARGET_DIR`, and every later head run passed. Do not share a target dir
  across checkouts when reproducing.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5 and Q7. Q6 I did only through the PR body's mutant table. Q8 I did
not do: I did not read containment.rs end to end, only `arc_distance_floor` through `ArcPieces` (1428-1541)
and its tests.

- **ArcFloor's two variants are now one** (containment.rs:1477-1490, 1499-1503). After this diff,
  `ArcFloor::Conic { cover, pieces }` and `ArcFloor::Ball { ball, pieces }` have the same shape and the same
  `clears`. They differ only in which `cell_region` row name the caller picks. The open `boxes` issue already
  names this kind match as the thing to retire; the diff widens it instead. (Q1, sure.)
- **The row-name match is written twice** (cell_region.rs:271-275 and :386-390). Both read
  `Segment => SEGMENT, Conic{..} => CONIC, Ball{..} => BALL`, and the diff edits both copies in step. Its
  home is the floor itself. Pre-existing, but the diff is the second instance of hand-keeping it. (Q1, sure.)
- **The body row hand-copies `leaning(3.0)`** (band_planar_oblique_fillet.rs:645-652 against :337-348). It
  restates the parallelogram's vertices and brick bounds, with the s = 3 arithmetic done by hand, because
  `leaning` is f64 and on-grid only. It is a third spelling of that fixture in the file. (Q1, likely.)
- **`ArcPieces`' doc omits the budget** (containment.rs:1508-1514). It says what a non-clear floor and a
  non-clear middle do, but not that running out of budget answers "not clear". That behaviour lives only in
  `matches!(walk, Ok(None))`, and MINOR-1 shows it is load-bearing. (Q2/Q3, sure.)
- **The new unit row cannot go red on depth or budget** (containment.rs:2133). Its far ball is 0.6 from an
  arc of length about 1, so it settles within a few halvings. It reds M0 and M1 only. A floor that gave up
  early and said "clear" passes it. (Q3, sure.)
- **One row name now covers two decisions** (cell_region.rs:66). `cell_region_conic_gap` used to record the
  cover's decision alone; it now records the cover's and every piece's. Anything that counts or reads that
  row's stats changes meaning silently. I found no pin on it. (Q4, unsure.)
- **Two doc lines read badly** (carrier_touch.rs:448, cell_region.rs:14-15). The first runs past the wrap
  after the reflow. The second, "any other carrier by its cover's nearest distance, and else piece by
  piece", lost its subject. (Q5, sure, nit.)
- **This PR edits GREEN's red row** (ruled_region_rows.rs:892-910). The assertion is good. But a unit about
  conic floors changing another program's pinned red row (owner left the pin at 29) is scope this PR's title
  does not carry. (Q7, likely.)
- **The PR's own sweep was blind to the cost side.** Its §5 sweep looked for other `distance_range(…).0`
  near-decisions. It did not ask which readers now pay a walk where they paid none: `Local::of` per cell and
  the touch gate per edge, near a circle (NOTE-2). (Q1/Q4, unsure.)
