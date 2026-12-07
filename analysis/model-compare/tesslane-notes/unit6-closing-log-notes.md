# Unit 6 closing: coupling notes for other programs' logs (W2, lane's list 15:10Z, verified against the diff by me 15:1xZ)
# One appended line each, at closing, on the unit's branch. Date 2026-12-07. All these programs were `ready` (no orchestrator) at 15:1xZ.

pydoor, bind:
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) Six `mesh::TessellateError` variants retire with the curved lane: `UnsupportedCurvedDomain`, `UnsupportedCurvedShape`, `MeridianFreeCurvedFace`, `SingleColumnCurvedFace`, `WrapStripTurn`, `LiftedColumnOff`. Their tags come out of `crates/pncad-py/src/tags.rs`, `pncad.pyi`, `src/py/mesh.rs`, `src/tests.rs` and `tests/test_binding_census.py` in the same PR; a row here that names one of the six names a tag that no longer exists.

ciw:
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) Beside the `walk.rs` → `boundary.rs` line above: `scripts/gates/bit-identity-debug-only.sh` loses its `curved.rs` row (the file is gone) and re-points the fan census at `boundary.rs`; `loop-boundary-discards.sh`, `bare-rounding-sites.tsv` and `display-payload-only.counts` are re-pointed and re-counted for the same move. `crates/geom-core/tests/sym_rule_f_rows.rs`'s copysign table drops `walk.rs`.

exch, importgate, export (step-import pins):
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) Pins on this ground moved with the curved mesh lane's retirement: `crates/step-import/tests/wrap_tip_review_witnesses.rs`'s pole-graze row asserts a mesh that passes `check_mesh` where it pinned a refusal, and `tests/poleguard.rs` with `fixtures/poleguard/gen_poleguard.py` carry the counts the chart lane gives. `split_iso_side.rs` and `tier_gate.rs` changed in comments only.

green:
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) `.config/nextest.toml`'s slow set changed with the unit: entries follow the rows it renamed or moved, the K stream row leaves the set (0.10 s alone), and three `sweep` rows enter it (`m5_pr12_fix_pass::f1_…hexagon`, `pinch_faces_tessellate::a_face_through_two_vertices_on_one_point_tessellates`, `m5_pr12_fix_pass::the_oblique_corners_mesh`: over 0.25 s on main too, brought under the bar by a text edit to their files).

charttail:
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) `crates/topo/src/pcurves/lift_agreement_rows.rs`: `LISTED` goes 5 → 4, the pinned exception (`mesh::walk`'s `unwrap_tie`) retiring with the curved lane; its doc now names the two places in `mesh` that still move a lifted polygon point (`trimmed::on_their_rows`, `trimmed::one_location_per_branch`), which `work/tesslane/a-singular-vertexs-chart-point-is-moved-by-the-mesh.md` is the row for.

origin:
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) `crates/topo/src/live.rs`'s census of readers names `mesh/src/boundary.rs` where it named `mesh/src/walk.rs` (`edge_curve`); the file was renamed, the reader is the same.

ovoid:
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) `demos/tour/src/lily.rs`: two lines of text say "chart lane" where they said "trimmed lane" (a comment and a panic message); no scene or pin changed.

## Classes from the delta reads (added 17:07Z; for the unit's log entry)
- A PR-body sentence that states a universal ("nothing is dropped", "no face is greater") from the faces the lane happened to print: twice in this unit (the first body's "no face is greater anywhere", then F16's paragraph, false for the thin-lemon wedges at δ 3). A reviewer's own differential found both.
- The fix for a second home (F9) left the decision's match written twice (`route_of`, `FaceLattice::of`): half-fix, caught by both delta reads.
- A census join keyed on test names hides ported and renamed rows (≈5,300 base-only keys compared to nothing) until a reviewer ran the join.
- An accepted refusal with no bound on where (`k_slab`): a stand-down that cannot go red off the measured cell.
- A fix report said a sentence was fixed that the tree still holds (`geom-brep/src/props/curved.rs` ~282): the lane's explanation is owed (E4).
