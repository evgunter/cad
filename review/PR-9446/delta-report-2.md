# PR 9446 (loop-stops): second delta read

Frozen head: `3361a6a1ca605445373d0058ab7b97fa35963e3f`, reviewed detached in its own worktree.
The unit's base is `git merge-base origin/main 3361a6a1ca` = `ce93c607ba`. My last read was at
`5f67e2fe47` (`report.md` on this branch, delta section at its top). This read covers the
design round's pass (`56ac2c0209`, `7ccc4f63be`, `2efd44d64f`, `3361a6a1ca`) and whatever it
touches. The unit's diff against its base is 56 files.

## VERDICT: APPROVE-WITH-FIXES

**Both MAJORs are fixed, and both fixes are demonstrated** by my own probes, re-run against
the new run and door API. No new MAJOR.

Three MINORs remain open and unscheduled. The lane names them open, and no row is filed for
them under `work/`. They are the fixes:
- **MINOR 3**: mutant F1X no longer turns the re-pinned envelope pin red.
- **MINOR 4**: the stall story claims a fall that the in-band arm never measures.
- **MINOR 5**: step-import's gap reads an upper bound and refuses a definite `EvidenceMiss`.

Each can be fixed, or filed with a schedule (style lane Q6). Two NOTEs below bear on the
door's rule. They are not blocking.

## 1. Earlier findings, checked in code

| finding | status | evidence |
|---|---|---|
| MAJOR 1: a repeated iterate taken as a foot | **fixed** (DEMONSTRATED) | Every production consumer of `project`/`project_from_seed` now goes through `stopped_foot::{foot, foot_on}` or reads `run.best` as an upper bound (list in §3). The run carries no "settled" state, and `Repeat` is a stop like any other. My three rows: the cubic's `project` reads the end `t = −2` at 2.314 m, accepted as an edge foot (`Edge(−2.313)`, the true nearest point). The on-curve point seeded at `lo` stops `Repeat` at `t = −1.204`, 0.738 m off, and both `foot` and `foot_on` refuse it. The parabola's 2-cycle stops `Repeat` and is refused. Battery, head only: 4 curves, 3721 points off the curve × 5 seeds (74 420 runs). The door accepts 67 708. None is an edge foot where the distance still falls inward (finite difference, 0). On the curve, 4 × 3999 points × 4 seeds: `foot_on` accepts 56 228 and refuses 7 756, and **0** of the accepted sit more than 1e-6 off their parameter (the first pass's head: 7 621). |
| MAJOR 2: a new refusal 100–400 m out | **fixed** (DEMONSTRATED) | Bump patch, 361 points × 8 offsets (0 … 0.1 m along the normal) × shifts 0 / 100 / 400 / 1000 / 3000 m: **every** run is a foot at the band, and none lands at a wrong `(u, v)` (the first pass: 0–1 of 361 at 100 and 400 m). `branch_at` with the seed 1e-6 m off the strip: a branch at 0 / 10 / 100 / **300** m (the first pass refused at 300 m). My far pose (700 m, 2500 m) still reads 2 arcs. |
| MINOR 3: F1X survives the envelope re-pin | **not fixed** | The seed is still `0xbb3d…`, and nothing new pins F1X. The stale doc at `projected.rs:282–284` still cites "1.237e-12, a torus spline at seed `0xe36d1e24280147a5`". |
| MINOR 4: the stall story over-claims | **not fixed** | `STEP_BUDGET_STALL_RECOURSE` is unchanged (`ssi.rs:2489`). `stopped_falling` still reads any two in-band rounds as a stall (`refine.rs:158`). |
| MINOR 5: `gap_to`'s upper bound gives a definite miss | **not fixed** | `spline_gap` = `run.best.distance`, decided at `STEP_EDGE_ON_DESCRIPTION` through `agree_at`. Past the band that is `EvidenceMiss`, definite. The doc now says so ("any other reading refuses, as a run with no iterate does"). Accurate, but it is not (iv)'s undecided ending. |
| MINOR 6: the cycle and best-iterate rules unpinned | **fixed** (executed) | Lane mutant `best-last`: red on `projection_policy::tests::the_best_iterate_reads_least_far_from_a_foot`. `best-least-distance`: red on that row and on `curves_projection::projection_onto_a_circle_matches_the_closed_form`. My own **O1** (the edge's sign flipped at the low end): red on `stopped_foot_rows::a_curve_end_where_the_distance_falls_inward_is_no_foot`. It survives the 779 `geom` rows, so the edge sign is held in geom-brep alone. My own **O2** (the door reads the distance only, never the along-residual): 4 red: `an_arcs_centre_answers_its_radius`, `the_saddles_edge_foot_is_stationary_along_the_edge`, `a_point_a_micron_off_a_surface_300_m_out_ends_at_its_foot`, `implicit_chart_section::branch_at_answers_the_arc_its_seed_settles_on`. I did not re-plant `no-repeat-stop`, `no-zero-stop` or `repeat-settles`; the lane reports each red. |
| MINOR 9: `STEP_SPLINE_FOOT` can't go red | **fixed** (executed) | Over step-import's whole suite (519): **T1**, `spline_param` takes `run.best` unread: 2 red. **T2**, `foot` in place of `foot_on`: 2 red. **T3**, `spline_end_param` takes `run.best` unread: 2 red. Each time the two rows are `wild::wild_refusals_are_typed_and_name_their_class` and `tier_gate::every_corpus_import_passes_the_shared_gate`. TAIL_TURBINE.stp's refusal moves from "edge #217 … end reads at or before its start" to "entity #170 … end does not project". So the gate gates, but one corpus file's refusal message is its only guard. No row states the gate's contract. NOTE, **sure**. |
| NOTE 7: the crossing hold | unchanged | Still pinned by the crossing row. The hold still fires at every line below C5. |
| NOTE 8: `placed_foot` | unchanged | It still takes `run.best` raw (`edge_nurbs.rs:3431`). Certified downstream by limb 1 and limb 2, as before. |

## 2. The door's rule (ask 2)

The rule reads: every free along-residual decides Zero, every edge's fall Zero or Negative,
or the distance decides Zero. I tried to make it accept a point that is no foot.

- **Interior maxima: accepted** (DEMONSTRATED, the filed row).
  - Of the 67 708 off-curve feet, **2 847** are interior maxima (`|C′|² + C″·r < 0`). By
    seed `[lo, hi, sweep, 0, 1]`: `[9, 4, 1, 822, 2011]`.
  - **9 744** are not the least distance (wrong branch): `[2456, 2059, 36, 2173, 3020]`.
  - The parabola from `(0, 3)` seeded at its vertex stops `Zero` at `t = 0`, distance 3, a
    maximum (`f″ = −2`), and the door reads it as a foot. `project()` from the sweep goes to
    the end at 2.236 instead.
  - So `project()` rarely lands on one (1 maximum and 36 wrong branches in 14 884 sweep-seeded
    runs); explicit seeds do.
- **Surface saddles: accepted** (DEMONSTRATED). The degree-2 patch of `z = x² − y²` over
  `[−1, 1]²`, the point `(0, 0, 1)` seeded at `(0, 0)`: the run stops `Zero` at the saddle,
  distance 1, `along = [Free(0), Free(0)]`. `foot` accepts it, `foot_on` refuses it.
  `project()` goes to `(−0.707, 0)` at 0.866 instead. The filed row's statement names
  maxima, not saddles (NOTE, **sure**).
- **Mis-signed edges: none found** (executed). The finite-difference check over 67 708 feet
  found 0. The sign algebra in `Along::at` is right at both ends: at `lo` the fall is
  `−C′·r/|C′|`, positive where the distance falls inward. O1 shows that only geom-brep's
  rows hold it.
- **NOTE A. On a skewed chart, the per-coordinate reading is not the tangential residual.**
  `stopped_foot::stationary`, `geom::surfaces::projection::iterate_at`. Confidence: **likely**.
  - The door reads `S_u·r/|S_u|` and `S_v·r/|S_v|` each against the band. Where `S_u` and
    `S_v` meet at angle θ, the in-plane residual can be as large as `ε/sin θ` with both reads
    Zero.
  - Demonstrated on a planar patch with θ = 1e-3 rad and a point 1e-6 m above it. I built the
    run from the projector's own definitions, as `spline_face::end_state` builds one. An
    iterate **9.0e-7 m** from the true foot reads along `(1.1e-16, 9.0e-10)`, and the door
    accepts it as a `Foot` at band 1e-9.
  - The projector itself converges to the exact foot here. So this reaches a consumer only
    through a run that stopped on a skewed chart with such an iterate as its best. It moves
    only `Foot` holders (seeds and normals); `FootOn` also requires the distance.
  - The design round's "along-curve residual within ε" is a per-parameter rule. Whether it
    should be the residual in the tangent plane is a question for the record, not a fix here.
- **The band is the caller's at every call site** (read).
  - `nurbs_lane_surface_foot`: the caller's `band` argument.
  - `ssi_seed_foot`: `lane.band`.
  - `spline_face_end_foot`: `isolate`'s band.
  - `ssi_on_locus_foot`: the certificate's band.
  - `step_spline_end`: `Band::linear(tol)`, the run's, as `STEP_AT_DOMAIN_END` beside it
    reads.
  - `STEP_SPLINE_FOOT`: `file.band()` through `running_with` and `runs_along`, and the
    `band` handed to `rooted` and `build_vertices` for `span_on`, `root_on` and
    `settled_foot`.
- `foot_on` amounts to "the distance decides Zero": `stationary` short-circuits on it. That
  is sound for cutting (any point within ε of `p` is a place to cut), so the edge and free
  readings are dead code on the `foot_on` path. NOTE, **sure** (Style).

## 3. Holders (ask 3)

- **`FootOn`**: `step-import` `spline_end_param` (`step_spline_end`), and `spline_param`
  (`STEP_SPLINE_FOOT`). Through `param_at`, `spline_param` serves `running_with`'s sense,
  `span_on`, `root_on`'s seeds and `settled_foot` → `footed`; it also serves `runs_along`.
  Every one of these cuts or orients on the parameter, and every one holds `FootOn`.
- **`Foot`**:
  - `certify::NurbsLane::certified_surface_foot`. It is **unwrapped to a bare
    `SurfaceProjection`** by `into_iterate`, and its consumers are `admit_stored`, which
    decides `foot.distance`, and `dihedral_side::normal_at` → `foot_normal`, which reads a
    normal and then `chart_point_normal`'s `Apart`/`Undecided` on the distance.
  - `ssi::handle::foot` (branch seeds; the settle re-certifies).
  - `curve_face::spline_face::end_state` (a seed; `holds_an_end` is a Krawczyk reach).
  - `ssi::certify` limb 1. A refused run's best gets the straddle; an accepted `Foot` has its
    distance decided outright.
- **Raw `run.best`, outside the door**:
  - `edge_nurbs::placed_foot` (structure for the image, including `crossings`' side test;
    certified by limb 1 and limb 2).
  - Limb 1's refused arm (the straddle).
  - The image-miss tell (Zero only, unlogged).
  - `step-import` `spline_gap` (upper bound).
  - `knot_split` `feet` (evidence that only keeps a knot), the box centre (an enclosure gap),
    `side_at` and `on` (each `≤ band.escalate()` on the iterate's own distance).
  - `topo` `ring_path::spline_wall::foot` (`paths` decides each foot at
    `split_ring_path_wall_foot`; `has_foot` asks existence only).
  - `dihedral_side`'s refused arm (`FootUndecided` where the distance is in band).
- **No site that cuts, splits or decides a side holds a bare `Foot` unchecked.** The sides
  decided on raw iterates (`knot_split::side_at`, `edge_nurbs::crossings`) are re-checked:
  by an escalate filter there and a certificate downstream. The one place the type leaks is
  `NurbsLane::surface_foot`, a public lane fn: it returns a bare `SurfaceProjection`, so a
  future caller cannot tell a `Foot` from a `FootOn` (Style).

## 4. The unnamed pass→fail at 1e-9 (ask 4)

It is `topo` `face_reading_rows::a_lines_crossing_of_a_spline_chart_on_far_knots_is_unstored`:
a **re-pinned expectation**, not a defect and not flake.
- I restored main's assertion (`Err(StoreRefusal::Unadmitted(_))` alone) on the head: the row
  goes **red**. The head refuses `NoFoot` (a variant main already has). As shipped, the row
  passes.
- The hosted kernel job's default-ε fast set on the frozen head (14 282 rows) shows one red,
  `geom-core` `enclosure_mints::every_variant_of_held_is_a_named_mint`. That row is main's,
  filed by another program at `work/splice/held-gained-located-and-the-named-mints-test-was-not-told.md`
  ("reproduced it on main"). I did not re-run it myself.
- Every other job is green or skipped. Demos (tour + wild) were skipped again, though the
  public API changed (`ProjectionRun*`, `Along`, the door). I did not rebuild the demos this
  time. NOTE: owed before merge, **likely** clean (the lane reports clippy clean on both).

## 5. Newly refusing (ask 5)

- The far-knot row's admission is **exactly two refusals**, `Unadmitted(_) | NoFoot`, in
  both places. No `Ok` passes, so it is no window for a wrong answer.
- **NOTE B. The class is wider than "knots at 1e10".** Confidence: **sure** (demonstrated).
  A unit-speed segment with knots `[K, K + 4]`:
  - head: a foot at every offset (0, 1e-6, 1e-3, 1 m) for `K` ≤ 1e7, and **refused at every
    offset, including a point on the segment**, for `K` = 1e8 and 1e10;
  - base (`ce93c607`): `Ok` at every `K`, with distances 4.8e-9 m (1e8) and 8.4e-7 m (1e10)
    for the on-segment point.

  The along-residual's granularity is `ulp(t)·|C′|`, so the class is "a knot *offset* large
  against the span's length". That is still not geometry anyone writes naturally (a
  parameter offset 1e8 times the span), so I agree with the lane's judgement. The body
  should state the class by its condition, not by one pose.
- My batteries found no other new refusal against base:
  - on the curve, refused runs are 7 756 on both trees;
  - off the curve, 6 712 on head against 6 805 on base;
  - the offset battery and `branch_at` find feet everywhere.

## 6. The two filed rows (ask 7)

Leaving both rows out is **safe**: no consumer the unit routes through the door depends on
either beyond what it did on base.
- **Interior maxima.**
  - The `Foot` holders that read a parameter as "nearest" are seeds (`handle::foot`,
    `end_state`), which re-certify, and normals (`dihedral_side`), which re-decide the
    distance.
  - Limb 1 decides an accepted `Foot`'s distance outright. A maximum's distance is an upper
    bound, so a definite miss there is (iv)'s gap. That gap predates the unit: the cosine
    settled maxima the same way. The row says so.
  - Its statement is true and measured. It should also name surface saddles (NOTE, above).
  - Its front matter carries no `priority` or `cost` (the lint passes; most rows carry both).
- **`Net::foot`.** No door consumer reads it. Its statement is true: 12 steps, a stop at
  `1e-12 ×` the domain width, the residual `p − q` formed in world coordinates, read without
  the door.

## 7. What the pass introduced (ask 8)

- **No `f64` rounding bound** in the unit's diff against its base. The added lines that do
  read one are main's: `line_quadric.rs`'s `off <= 1e-12` and `f64::EPSILON * t.abs()`, and
  `transform.rs`. Those files are not in the unit's 56-file diff.
- No `geom_core::running` door was touched. The projector holds no tolerance:
  `PROJECT_EPS_COSINE` is gone, and the only comparisons are exact (`tn == t`, `at == lo`,
  `speed == 0.0`).
- **Nothing main deleted came back.** For each of the 27 touched files that main changed since
  `065417abc`, I blamed every line the unit's diff deletes at `ce93c607`. The one line written
  by a main commit is `mutants.rs`'s `SITES` length, which correctly grows 55 → 56 for the
  unit's `crossing-unheld`, with main's sites kept.
- Local forming clones the whole net (`map_points`) once per projection. The lane's times are
  about flat, so this is a cost to watch, not a finding (Style).

## Style (questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7; Q8 on `stopped_foot.rs` and both projectors' iteration bodies whole)

- `stopped_foot.rs` `foot_on` / `stationary` (Q7). `foot_on` runs `stationary` and then
  `stopped_within` on the same distance. `stationary`'s first disjunct already is
  `stopped_within`, so on that path the along readings never decide. One rule spelled as two
  checks. **sure**
- `certify.rs` `certified_surface_foot` → `NurbsLane::surface_foot` (Q7, Q5). The `Foot` is
  unwrapped to `SurfaceProjection` at a public seam, so the type distinction the door builds
  ends one call later. The module doc's "a caller that cuts holds a `FootOn`" holds today by
  reading the callers, not by the type. **sure**
- `curve_face/spline_face.rs` `end_state` (Q1). It rebuilds a `SurfaceProjectionRun` field by
  field to take bracket middles: a hand copy of the run type's shape, which must change with
  it. **likely**
- `geom/src/curves/projection.rs` and `surfaces/projection.rs` (Q1). The along residual is
  computed twice per iterate: once at `f64` for `Held` ranking, once at `T` in `iterate_at`.
  The two use different zero-speed rules (`speed == 0.0` at `f64`, `mid(c1.norm()) == 0.0`
  at `T`). That agrees today because `mid` is the identity at `f64`. **likely**
- `projection_policy.rs` `MUTANT_SITES` and `pcurve_cache/mutants.rs` `SITES` (Q1). Two
  compile-time mutant registries under two environment variables (`PROJECT_MUTANT`,
  `PCERT_RADIAL_PAIR_MUTANT`), one in `geom` and one in `geom-brep`. The door's hooks ask
  `geom`'s. **unsure** whether that is a deliberate per-crate split.
- `projection_policy.rs` `Held` (Q7). It keeps two 32-slot arrays (`held`, `seen`), because
  NaN-distance iterates are seen but not held. A single array with a held flag would carry
  the same facts. **unsure**
- `envelope_lemma_fuzz/projected.rs:282–284` (Q4). The stale seed and measurement in the doc
  (carried from the first report; still there). **sure**
- `work/oneround/a-curve-projections-foot-can-be-an-interior-maximum-of-the-distance.md`
  (Q5). The id says "curve", the title says "a projection's", and the body covers both halves
  but not saddles. **sure**
- The `wild` / `tier_gate` corpus rows as the only guard of `STEP_SPLINE_FOOT` and
  `step_spline_end` (Q3). They go red on a moved refusal message in one file. A row stating
  "a stopped spline foot off the point is no parameter" would pin the contract directly.
  **likely**
- `Along::at` (Q2, Q4). It decides "edge" by exact equality with the domain end. Correct,
  because the clamp returns the end exactly. On a closed curve, an iterate clamped at `lo`
  whose foot lies across the seam reads an edge foot. Periodic wraparound is a designed
  absence, as on base. **unsure**

## Rubric

- **Idiom and structure: 4.** The `Run` / `Iterate` traits and one door are a clean seam.
  `ProjectionStop` now says only why a run ended. There is a little duplication: the run
  rebuilt in `end_state`, the double residual, two mutant registries.
- **Test quality: 4.** Every mutant I planted or re-planted goes red on some row (O1, O2,
  best-last, best-least-distance, T1–T3). The door's edge sign is held only in geom-brep, and
  the step-import gate only by one corpus file's message.
- **Doc and comment honesty: 4.** "A stop says why the run ended and establishes nothing about
  where" is exactly right. Still off: the stale fuzz doc, the far-knot class stated by one
  pose, and the maxima row's silence on saddles.

## Executed / read

Executed on `3361a6a1ca` unless marked:
- Probes rebuilt on the door API (liftable source in the session's probe dir, summarized
  above):
  - my three MAJOR 1 rows;
  - the curve battery (74 420 off-curve runs, 63 984 on-curve);
  - the surface offset battery (5 shifts × 8 offsets × 361);
  - `branch_at` at 4 shifts and the far pose at 2 shifts;
  - the saddle and the parabola maximum;
  - the skewed-chart door;
  - knot magnitude at 6 offsets, head and base.
- The far-knot row on head with main's assertion: red. As shipped: pass.
- Mutants:
  - O1 and O2 (mine), and `best-last` and `best-least-distance` (the lane's), each over the
    779 `geom` rows plus 27 geom-brep rows;
  - T1, T2, T3 over step-import's 519.
- Hosted run 50421710388, read by job and by the kernel log. Closure 50421710407 green.

Read: the pass's diff in `geom`, `geom-brep`, `step-import` and `topo`; every projection
consumer (§3); both filed rows; and the base-file blame check (§7).

Not done:
- the four-ε full re-counts;
- the demos rebuild;
- re-planting `no-repeat-stop`, `no-zero-stop`, `repeat-settles`, `world-residual`,
  `clamped-edge-step` and `along-is-step`.
