# The acceptance against main's tip, on the merged head (T19)

PR 7262's head with main `f8553c3ebf` merged in (`879fc4727e`), against
`f8553c3ebf`. Each side was built with the recorder (the scratch patch
that counts every `k_stats` decision by test, row, lane and outcome, and,
on the head, each straddle and each missing bound from above at
`decide_past_a_zero`), with `CAD_FUZZ_SEED=0x2` on both sides, under
nextest's `ci` profile:

| ε | crates | base | head |
|---|---|---|---|
| 1e-9 | geom-brep, topo, sweep | 10,166 pass | 10,191 pass |
| 1e-12 | geom-brep, topo | 7,142 pass, 1 fail | 7,164 pass, 2 fail |

At 1e-12 both sides fail
`pcurve_cache::ruling_reading_rows::a_true_ruling_keeps_the_closed_form_on_both_nappes`,
which is main's. The head also failed its own straddle row
(`wedge_reach::tests::a_wedge_in_band_at_its_vertices_and_past_it_at_its_faces_straddles`),
whose tilt was a fixed 3e-8 and so stood past the zero band at the
vertices' reach at 1e-12. It is now 30ε (`90a5c3dde6`) and passes at
1e-6, 1e-9 and 1e-12.

## What moves, per test, in the tests both sides ran

**No reading is newly refused.** No test both sides ran meets a straddle
or a missing bound from above. Every straddle and every missing bound is
read in the PR's own new rows. No test both sides ran has more refusals
on the head.

**No Positive or Negative count falls** in any test outside the four
proptest tests below. Decision by decision, what moves (counts over the
tests both sides ran):

- `dihedral_wedge`: Zeros 288,947 → 573,337 at 1e-9 (7,635 → 14,824 at
  1e-12), each a Zero asked again at the bound from above. Its Positive
  and Negative counts and its escalations do not move.
- The same for `bool_rider_wall_side` (Zeros 38 → 76; 1 → 2 at 1e-12),
  `bool_touch_sheets_part` (2 → 4) and `pcurve_singular_turn` (310 → 620
  at both ε; at 1e-9 its Positives and Negatives also rise by 4 each,
  inside a cover read, below).
- The PR's two new rows:
  - `reach_fold_binds`: at 1e-9 Positive 279,262, Negative 9,647, Zero 64,
    undecided 8; at 1e-12 495, 7,609, 37 and 8.
  - `cover_holds_point`: at 1e-9 Zero 155,554, Positive 4, undecided 4;
    at 1e-12 9,733, 4 and 4.
  - The Positives (a vertex definitely off a surface's cover) are in tier
    3's two datum fixtures (`tier3_tests::datums_inside_their_conventions_draw_no_datum_verdict`,
    `check_1_names_the_analytic_datum_that_describes_no_locus`) and in
    `splitting::finish::smooth_arm_rows::an_opposed_wall_whose_bend_is_in_band_refuses_at_the_bend`
    (2). All the undecided readings are in
    `smooth_arm_rows::a_refused_pairing_ends_as_the_pairing_decision`.
    That fixture swaps a face's neighbour for a cylinder after the body
    is built and reads it in bands 0.75 to 0.999 wide.
  - An undecided `reach_fold_binds` reads the cover and takes the nearer
    of the two bounds from above. An undecided `cover_holds_point` keeps
    the vertex as held. So neither serves or refuses anything.
- **A cover read's own decisions**, in 10 tests where the head reads a
  cover (the lift run again inside `sphere_window`, the surface's cover):
  - `ring_torus_convention` and `torus_tube_positive` (7 torus tests);
  - the `bool_sphere_*`, `cover_sphere_*`, `pcurve_*` and `props_sphere_*`
    rows (`review_pr12_probes::probe_f_skinny_triangle_refusal_boundary`);
  - `chart_singularity_at_vertex` and the cone `pcurve_*` rows (both
    `split_tangent_edge_curved` grazes).

  Each only rises: more readings of the same decisions, none flipped.
- **Proptest's draws**: `carrier_endpoint_{start,end}`,
  `curve_pair_span_end_{chord,side}`, `interval_span_{forward,winding}`
  and `period_near_mark` move both ways. All the moves are in
  `validate::tests::{random_op_sequences_stay_tier1_valid_at_every_step,
  random_sequences_then_teardown_validate_vacuously, prisms_validate_cleanly,
  ngon_pillows_validate_cleanly}`. Those are proptest's, which draws its
  own cases (not `CAD_FUZZ_SEED`'s), and they read no reach on the head.
  At 1e-12 they are the only moves outside the PR's two new rows.
