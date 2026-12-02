# EMBEDCORNER curve-corner: census and tour, before and after

MEASUREMENT ONLY. Never merges.

- **Before**: `embedcorner/reach-preamble` at `bc0b84677f` plus this
  branch's harness commit `4d852c29fb`.
- **After**: the same merged with `embedcorner/curve-corner` at
  `2b4656ba1e` (`1d895f266a`).
- **Harness** (`4d852c29fb`): `origin/embedcorner/remeasure-main`'s census
  door ported onto the base. Under `TMP_GATE` every solid of every body
  finished at rest (`AtRestBody::validate`, the one at-rest door on this
  base) is asked `clearance::embedded` at its own scalar (depth 40, 65,536
  pairs), the verdict printed (`TMPGATE`) and never acted on; every
  refusal prints its site and depth and `departure`'s last exit with both
  presentations (`TMPREFUSE`). The per-line stamps of `Structural`/`Local`
  are dropped: on this base `Structural` carries its `Stuck` locus, which
  is printed.
- Release builds, runs `--exact --nocapture`. Lists:
  `curve-corner/sweep-tests.txt` (row 1's 39 sweep tests, the barrel, the
  tangent-joint rows, the lune rows), `curve-corner/editor-core-tests.txt`
  (row 1's 3). Summaries `curve-corner/{before,after}-*.summ`.
- **Tour**: `demos/tour`, `cargo run --release --example embed_walk`,
  ε 1e-9, `WALK` lines in `curve-corner/tour-{before,after}.txt`.

## What moved

| test | before | after |
|---|---|---|
| `band_closed_mixed_chain_shapes::a_four_arc_barrel_fillets_whole` | f64 3 E, 2 R (plane `1v1` × torus `15v1` across `29v1`, depth 40, `split:unpresented`, plane `Structural(Vertices([20v1]))`, torus `Of(Side)`); Interval 2 E, 2 R (same pair and exit) | f64 5 E; Interval 2 E, 2 R: cylinder `3v1` × cylinder `4v1` across `14v1`, depth 40, `split:unparted`, `Of(Side)` / `Of(None)` on a rectangle 2.8e-14 wide at `u = 2π` |
| `band_open_mixed_chain_shapes::a_compound_corner_of_two_arcs_builds` | f64 14 E, 12 R (plane `1v1` × torus `16v1` across `32v1`, depth 40, `split:unpresented`, plane `Structural(Vertices([21v1]))`) | f64 26 E |
| `self_intersection_proves_injectivity::a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints` | f64 19 E | f64 24 E (the barrel added to the row) |
| `self_intersection_proves_injectivity::a_four_arc_barrel_is_embedded_at_its_tangent_joints_in_every_pose` | (new) | f64 6 E; Interval 1 E, 1 R (the walls' pair) — through the door, the row's own asks are not at-rest finishes |

Everything else in the two lists reads the same verdicts, counts and
exits before and after: the other 38 of row 1's 39 sweep tests (the
compound corner is the 39th), row 1's 3 editor-core tests, the
`Interval` tangent-joint row, the lune row. (`a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval`
is not on this base.)

**Tour**: 82 of 85 hold before and after, every `WALK` line identical
(the three `Crosses` are the benches).

## The mutant

`graph_read`'s `apart(other.of((x, y)), &on.others, ..)` guard removed
(the next edge read with no test that its other runs are apart from `R`),
`cargo test --release -p topo --lib`, the three `a_curved_next_edge*`
rows (`curve-corner/mutant-run.out`): `a_curved_next_edge_that_comes_back_into_r`
**FAILED**, the cell presented `Of((0.66, 1.04), (-0.18, 0.1))`; the
positive and periodic rows pass. Reverted.

## Re-taken on the fix-pass head (PR 8028's review)

- **Before**: base `2c713e9227` (the base's fix pass) plus the harness
  commit, cherry-picked (`56f710f1f8`, a local branch).
- **After**: this branch merged with `embedcorner/curve-corner` at
  `5b8a24096b` (`07f78604d4`): the fix pass's code.
- Summaries in `curve-corner/retake/`.

The same four lines move, the same way, as on the first measurement:
the barrel f64 3 E 2 R → 5 E (Interval 2 E 2 R, now at the walls' seam
`3v1 × 4v1` across `14v1` where it was the plane × torus corner), the
compound corner 14 E 12 R → 26 E, the tangent-joint row 19 → 24 asks
(the barrel added). Every other line of the 42 plane × cylinder tests,
the editor-core three, the `Interval` tangent-joint row and the lune row
is identical. The "before" is identical to the first measurement's
before. Tour: 82 of 85 before and after, every `WALK` line identical.
