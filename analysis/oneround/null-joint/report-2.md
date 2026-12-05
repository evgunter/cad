# Null joint, second measurement: the joint as a decided MOVE (ONEROUND)

**Lead: in every set measured, no joint that builds today would refuse or escalate under the state.** Every fuse joint on two point keys reads Zero on the kernel's same-point door and certified today. Every fan re-certifies at the kept point before the mint as it does after.

Sets: the `ci` profile of topo and sweep at ε = 1e-9 (default), 1e-6 and 1e-12; mesh, editor-core, verbs, step-import and pncad at default ε (the same 11 rows as before). Probes on `oneround/null-joint-probe`:
- `topo/src/null_probe.rs` `fuse_pre`/`fuse_post`, called in `fuse.rs` before the mint and after the mint and after the kill.
- `rebind`/`rebind_any`, called at the top of `Body::share_point` and `Body::move_vertices`.
- `geom-brep/tests/null_joint_probe.rs` `null_joint_probe_whole_turn_arc_by_the_box_face`.

Tables: `q123-tables.txt`, `q4a-whole-turn-arc.txt`. Suites: all green except the known 1e-12 row, `sweep` `self_intersection_proves_injectivity::a_flush_union_at_the_session_boxs_wall_holds`. It fails again here at the crossing insertion, before any joint.

## Q1. The distance read against today's pins (MEASURED)
- Door: `boolean/ops.rs` `vertices_meet`'s, i.e. `k_stats::decide_magnitude_reported(Margin::norm3(a − b), Band::linear(tol))`, run detached.
  - It is the right one because it is the vertex-vertex same-point decision `record_classes` runs before `share_points`, which `share_point`'s docs cite as "each pair's gap decided Zero there first". It is the norm of the two stored points' difference, the quantity the move would decide.
  - Zero/definite/undecided map to its `Magnitude::Zero`, `Magnitude::Positive` and `Err(Indeterminate)`.
- Today's reading: the outcome of the placeholder's `mekr`/`mef` (certified, escalated or refused), beside the two endpoint residuals |c(t0)−a| and |c(t1)−b|.
- Joints: 53,232 fuse joints in total, the same count as before. 52,951 are on two keys; 281 are already on one key (`mev_null` copies), which under the state kill and move nothing.

| ε | two-key joints | Zero ∧ certified | any other cell |
|---|---|---|---|
| 1e-9 | 23,884 (topo 5653, sweep 9041, editor-core 8648, mesh 442, verbs 58, pncad 22, step-import 20) | 23,884 | 0 |
| 1e-6 | 14,602 (topo 5607, sweep 8995) | 14,602 | 0 |
| 1e-12 | 14,465 (topo 5446, sweep 9019) | 14,465 | 0 |

- No off-diagonal joint: no definite or undecided verdict anywhere, and no escalated or refused placeholder anywhere.
- `g_family_review_rows::a_far_near_tangent_row_builds_one_body_or_three` (editor-core, 1e-9), 8 joints, all identical:
  - |a−b| = 0.9999894ε. The door decides Zero at margin 9.999894e-10 m against the band's zero edge of 1e-9 m.
  - The placeholder pins read |c(t0)−a| = 0 and |c(t1)−b| = 0.9999894ε, so the same gap reads the same way on both doors. The mint, the kill and the move-first fan (3 edges) are all Ok.
  - Its headroom is 1.06e-5ε (≈1.06e-14 m) on either reading; a joint this close would turn undecided under any change that moved it by 1e-14 m.

## Q2. The fan at the survivor (MEASURED)
- On the 192 joints whose points differ in a bit (topo 4 per ε, sweep 44/42/44 at 1e-9/1e-6/1e-12, editor-core 50), today's kill passes every time: `kev_describing` is Ok on 192/192.
- Move-first: `fuse_pre` calls `Body::certify_rebased_run` on the dead vertex's whole orbit at the kept vertex's point before the `mekr`/`mef`. It is Ok on 192/192, so no joint reads differently before the mint than after.
- Not compared: the margins of the two runs; only their verdicts are compared. The before-run reads the edges' faces as they stand before the `mef` divides one; the after-run (the kill's own re-certification) reads them after.

## Q3. `Body::share_point` / `zip::share_points` (MEASURED, f64 only)
- Rebinds:
  - Calls: topo 233 per ε, sweep 44 per ε, editor-core 45, mesh 2, verbs/step-import/pncad 0: 878 measured.
  - Unmeasured: 9 at a scalar other than f64 (topo, 3 per ε).
  - Rebinds that move a vertex whose old point differs in a bit from `onto`'s:
    - topo 2 per ε: `a_zero_vertex_pair_keeps_the_kept_sides_point::a_zero_corner_kiss_keeps_the_first_operands_point_over_a_lower_key` at **0.433ε (the largest)**, and `vertex_on_edge_records::a_vertex_on_edge_record_stays_before_a_split_moves_past_it_and_meets_it` at 0ε (only the sign of a zero differs).
    - sweep 6 per ε, at 1 ULP: `a_keel_on_a_bores_ruling::` ×2 (6.7e-7ε at 1e-9) and `a_slit_tip_on_a_curved_face_reads_its_full_turn::` ×4 (2.2e-7ε).
    - editor-core 2: `names::emit_topo::a_pairs_flush_line::a_crossing_of_two_flush_edges_running_opposite_ways_reads_each` at 3.1e-7ε.
- Re-certification after (READ): nothing between `share_points` and the gate re-certifies an edge ending at a rebound vertex. In `ops.rs` the first call (~1329, after the zips) is followed by `movefac`; the second, `share_recorded_points` (~5318), is the output stage. The edges meet a re-certification only at `AtRestPolicy::finish`, whose tier 3 re-certifies every edge carrier against its endpoints at a certifying scalar. At a dual (tier 2 alone) nothing re-certifies them.
- What those edges read (MEASURED): each edge's carrier end at the new point is off by at most 0.433ε, at most 6.72e-7ε for the ULP ones.
- Who decided Zero (READ):
  - A seam-tied class (`point_classes`) is decided by nothing of its own; its pairs were certified coincident by the zip's placeholder pins, a band read.
  - A record-tied class (`record_classes`) is decided by its own `vertices_meet` read; a pair apart is refused (`JoinDesync`/`CarryRefused`).
  - The probe did not log which path each differing rebind took. The sweep and editor-core ones are the same tests as the non-bitwise fuse joints (seam path, inferred); the topo 0.433ε one names a vertex-vertex record (record path, inferred).

## Q4
- (a) MEASURED (`EdgeCurve::certify`, no surfaces, as in M4). `EdgeCurveSpec::arc_of_circle(circle, t0, t0+τ)` certifies a whole-turn arc whose start is its end, in all 10 cases:
  - Centres x = 999 (r 0.5, 0.9, 1.0) and x = 998.5 (r 1.0), with t0 = 0 and 1.
  - Starts at x = 999.5, 999.9 and **1000.0 (on the face)**.
  - The stored end is not bitwise its start in any of them; residuals ≤1.2e-13 m. The placeholder at x = 997…1000 certifies too, although its circle reaches x = 1002: this door reads no box.
  - Not measured: a real blend mint at the face, with surfaces, wedge reach and site rows.
- (b) MEASURED from the first run's step-import row, under the exact-frame recogniser. In the 52 tests whose only placeholder mints are the Chord sugar (`assemble.rs` phase A), the only reads of those curves before `adopt.rs` re-describes them are:
  - `Named::of` key scans (`attach.rs` ~2242).
  - `set_edge_curve`'s own reads at phase C (`attach.rs` ~689 names, `euler.rs` ~3796 locus certificate).
  - No geometric read and no site-row walk. Spec-time reads inside the mint (`wedge_reach`, `run_checks`) are uninstrumented, as before. I did not make the scratch carrier-less build: the instrument answers the question.
- (c) MEASURED: across all 11 rows, no `share_point` or `move_vertices` call touches a vertex with a `NullScaffold` edge in its orbit (0 null edges seen).
  - READ: the production callers are `zip::share_points` and `replace_face.rs` ~3917 (offset/shell moves); `attach.rs` ~3214 and `census.rs` call it only from tests.
  - The orbit check skips vertices with no `emanating`.
