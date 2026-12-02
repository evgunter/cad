# EMBEDCORNER re-measure on MAIN

Tree: `origin/main` at `cff2be1fe6`, plus this branch's `MEASUREMENT ONLY:`
commits (the harness). Never merged.

## How the question was asked

- **The door.** `tmp_gate` (`crates/topo/src/clearance.rs`), ported from
  `origin/embed/both-stuck-probe` `d06731f949`: under `TMP_GATE`, every
  solid of every body finished at rest is asked `clearance::embedded`
  (strict bound, depth 40, 65,536 pairs) at its own scalar, and the
  verdict printed (`TMPGATE`), never acted on. Adapted: hooked at **both**
  at-rest doors (`AtRestBody::validate` and `validate_assembled`; the
  probe hooked the first only), and each line names its test (the libtest
  thread name).
- **The exit.** Each refusal the walk raises prints `TMPREFUSE` with its
  site in the walk (`refuse`: an `Outcome::Refuse`; `budget`: a split
  past the depth or pair budget), the pair's depth, and the last
  `departure` call's note: which return it took (`BOTH-STUCK`: the
  both-stuck return; `split:unpresented`: a face unpresented;
  `split:unparted`: both presented, no separator parted them), each
  face's presentation (`Of(<zero>)`, `Pair(..)`, or `Structural@<line>` /
  `Local@<line>`, the line of the last such value built), and the cell.
  The site-by-line is the probe's `st(line!())` (`3eba5ca7ca`), applied
  to every `Structural` and `Local` built in `injective.rs`'s production
  code; lines are resolved to their function here. A `Budget(Depth)` with
  no `TMPREFUSE` line is the distance walk's split past depth (a pair not
  near a shared cell), which the harness does not print.
- Release build of the `all` test binaries (31.5 min, cold); each run
  `--exact --nocapture --test-threads=8`. Each finished body is asked as
  often as the op finishes it, so a count below is of asks, not of
  distinct bodies.

## 1. `a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving` — PARTIAL (32 hold, 10 MOVED)

Enumerated as the row's last measurement scoped it: the 42 census rows of
`measure/gate/census-c2a0c41f40.json` (`origin/embed/gate-measure`) in the
row's nine modules with kinds `Plane/Cylinder` or `Cylinder/Plane` and shape
`Uncertified/Departure/Edge` (36 + 5 + 1, which is the row's 42). Every test
passes; the column is the gate's verdict.

| witness | gate asks | exit (pair, depth, departure's return, presentations) |
|---|---|---|
| 30 sweep + 2 editor-core tests (`remeasure-main/row1-*.summ`) | all `Embedded`, both scalars | — |
| `editor-core band_closed_mixed_chain_names::every_edge_of_a_rounded_pocket_fillets_at_its_closed_form` | f64: 9 E, 2 R | `Uncertified{Departure}` plane `1v1` × cylinder `44v1`, edge `89v1`, depth 40, `split:unparted`, plane `Of(Curve(run))`, cylinder `Of(Side)`, near 1 edge + 1 vertex |
| `band_closed_mixed_chain::a_rounded_plate_filleted_all_round_removes_pappuss_volume_at_interval` | Interval: 4 E, 4 R | (2) `Budget(Pairs)` plane `5v1` × cyl `29v1` at depth 37, unparted, plane `Of(Side)` / cyl `Of(Side)`, edge only; (2) `Uncertified{Departure}` plane × cyl, depth 40, unparted, plane `Of(Curve(run))` / cyl `Of(Side)`, at a vertex |
| `band_closed_mixed_chain_shapes::a_lattice_drawn_pockets_mouth_off_the_origin_fillets_whole` | f64 16 E; Interval 12 E, 2 R | `Uncertified{Departure}` plane × cyl, depth 40, unparted, `Of(Side)` / `Of(Side)`, edge only |
| `band_closed_mixed_chain_shapes::a_lattice_drawn_rounded_plate_fillets_whole` | f64 10 E; Interval 4 E, 4 R | unparted at depth 40: `Of(Side)`/`Of(Side)` on an edge (2); `Of(Curve(run))`/`Of(Side)` at a vertex (2) |
| `band_closed_mixed_chain_shapes::turned_and_moved_rounded_rectangles_chamfer_whole` | f64 20 E; Interval 8 E, 8 R | (6) cyl `3v1` `Of(None)` × plane `10v1` `Pair(Side,Point)`, depth 40, unparted, at a vertex; (2) `Budget(Depth)` of the distance walk |
| `band_mixed_rim_shared_supports::an_outline_through_a_disc_of_a_few_arcs_fillets_at_pappus` | f64 10 E; Interval 4 E, 4 R | `Budget(Pairs)` at depth 37, unparted, `Of(Side)`/`Of(Side)`, edge only |
| `band_open_mixed_chain::an_l_plates_rounded_corner_run_fillets_whole_at_interval` | Interval 6 E, 2 R | plane `Pair(Point,Side)` × cyl `Of(Side)`, depth 40, unparted, at a vertex |
| `band_open_mixed_chain_shapes::a_turned_l_plates_run_builds_at_interval` | Interval 4 R | (2) plane `Pair(Point,Side)` × cyl `Of(None)`, depth 40, unparted, at a vertex; (2) `Budget(Depth)` of the distance walk |
| `band_open_mixed_chain_shapes::two_arcs_in_one_run_build` | f64 30 E; Interval 2 E, 2 R | `Budget(Pairs)` depth 38, unparted, `Of(Side)`/`Of(Side)`, edge only |
| `band_open_mixed_chain_shapes::a_compound_corner_of_two_arcs_builds` | f64 14 E, 12 R | plane `1v1` × **torus** `16v1`, edge `32v1`, depth 40, `split:unpresented`: plane `Structural` at `beside_curve`'s unread-corner arm, torus `Of(Side)` — row 4's cause, not this row's |

**Cause.** The row's cause — `leaves_line` spending its halvings at the
tangent vertex and refusing `Local` — describes no exit on main: no refusing
cell has a face `Local` at `leaves_line`, and no refusal is `departure`'s
both-stuck return. At `f64` every witness but two certifies. The ten that
refuse exit with both faces presented and no separator parting them
(`departure`'s piece-pair loop, `planes_through` / `graph_of` under
`sign_on`): at the vertex with the plane read as the run through it
(`Of(Curve(run))`) or as two corner pieces (`Pair`), or along the line edge
alone with both faces `Of(Side)`; nine of the ten only at `Interval`. The
compound corner is row 4's.
