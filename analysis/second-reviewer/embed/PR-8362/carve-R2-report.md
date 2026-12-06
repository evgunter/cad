
## CARVE-OUT CHECK: PR 8633

CARVE-OUT CHECK: PR 8633 `embed/harmonic-corner` @ e5f697931e (unit `a0dccd2383...e5f697931e`). Probe branch: `embed/joint-lift-review-c1caeb-carve` @ 813f33349e (a5 and a7 env-gated, `JL_MUT`). No PR.

Verdict: APPROVE-WITH-FIXES. There is one fix, and the gate's clippy is red on it.

MINOR-1 (DEMONSTRATED, sure; class: doc and lint). `crates/sweep/tests/the_lift_reads_one_held_line.rs:165-177` holds an orphaned copy of the meet row's old doc. It is truncated mid-sentence (`/// Red under … ("no`), followed by a blank line, then the new doc. The gate's lint fails on it: `cargo clippy -p sweep --test all -- -D warnings` gives `error: empty line after doc comment` at line 176 (`clippy::empty_line_after_doc_comments`). The hosted lint job was still queued when I looked. The orphan also states "The runs break exactly where the kinds say a run does not go on", the one sentence on the head that leans on the centre (claim 2). It came in at e8266f7dfe.

Claims:
1. Held, by diff.
   - `lift.rs`, `quad_lane.rs`, `geom-core` and `geom-brep` have no diff from main. `Lift::runs` is main's.
   - The `chart_region.rs` and `replace_face.rs` hunks are byte-equal to 42a1aecdf4's.
   - `joint_point_rows.rs` gains one row, the topo meet row cut to `joint_point`/`exit_point`, which is A3's cut.
   - No `joints`, `LiftJoints`, `JointWhole`, `JointKind` or `surface` appears in the code or rows.
2. Held, apart from MINOR-1.
   - The centre's names appear only in the certificate row's "waits here" section and in the held-runs row. The held-runs row stays open and points at `embed/joint-lift`, which is right now that `HeldRun`'s doc is main's (still false; the row says so).
   - The PR body names the centre only as what waits.
3. Held. The pole-slit row asserts the twin's own readings (all PositiveArea) and then each face against them, at 5, 6 and 10 periods.
   - a5 goes red on: geom-brep `a_harmonic_holds_a_coordinate_line_only_by_structure`, topo `only_an_image_on_a_coordinate_line_enters_at_its_joint`, `joint_point_rows::a_harmonic_row_meets_a_harmonic_column_at_the_meet`, the pole-slit row, and the sweep meet row.
   - a7 goes red on: the chart_region row and the pole-slit row.
   This matches the body; the body omits the geom-brep row under a5, which is main's.
   - Unmutated, all 78 selected rows are green, the two controls included (r2_flush, mate5 half-period tie).
4. Held.
   - The vertex figure now states its population and that no guard holds it (3348 vertices, 746 moved, ≤3.55e-15 at the pole-slit seat; one far peg at 6.5e-11). That is in the body, the charttail note and the pole-slit doc ("8 ulp").
   - The SKIPPED arm is deleted, so a pose that fails to build fails the row.
   - The sweep reds are named by ε in the body.
   - The stale "one verdict", "certified at Interval", "8.9e-16" and "4 ulp" are gone from the unit's files.
5. From my delta report, open and belonging here: nothing beyond MINOR-1.
   - NOTE (unsure): the far peg's 6.5e-11 move, `mate5_cyl_eps_rung::a_far_peg…`, is an image end materially off its joint, replaced silently by the meet, with no check anywhere. It is disclosed, and its verdict holds.
   - MINOR-2 to MINOR-4 of my delta report belong to the centre and are carried on the certificate row.

Executed:
- the gate-profile build of topo, sweep and geom-brep (15 min);
- a5 and a7 against the joint-point, pole-slit, chart_region, iso-image and control rows and the sweep meet row (slow);
- clippy on sweep's test target.
Read only: the work rows, the PR body, the certificate row's "waits" section.
Wall-clock: about 30 min (21:17 to 21:47 UTC). My harness does not show tokens.
