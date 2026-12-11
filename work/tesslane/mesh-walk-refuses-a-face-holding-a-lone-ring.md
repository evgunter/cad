---
id: mesh-walk-refuses-a-face-holding-a-lone-ring
kind: issue
title: mesh's loop walk refuses a whole face holding a lone-vertex ring as EmptyLoop, though the ring bounds no area (topo's FaceView::area_loops reads past it)
status: open
opened: 2026-11-23
priority: P2
cost: M
---

Found by WALKS' face-region unit (PR 7474). Topo now reads a lone-vertex
ring as a point on the boundary that bounds no area
(`crates/topo/src/live.rs` module docs, `FaceView::area_loops`), and
`Body::face_lift` lifts a face's outline and its cycle rings alone.
`crates/mesh/src/boundary.rs` `loop_half_edges` still re-decides it: a loop
that is not `LoopBoundary::Cycle` refuses the whole face
`TessellateError::EmptyLoop`, so a wall holding a lone ring that
`topo::validate` passes is not meshed
(`crates/mesh/tests/lift_probes.rs`
`a_ring_that_is_one_vertex_bounds_no_area` pins today's refusal).
`trimmed.rs` `loop_polygon` refuses an empty lift the same way.

Fix: read the face's loops through `FaceView::area_loops` (or
`cycle_loops` for a half-edge question), take the cycles, and refuse
only `NoOutline`; then that probe asserts the wall meshes. The
discard register's `crates/mesh/src/boundary.rs|loop_half_edges` entry goes
with it.

- 2026-11-23 — (TESSLANE) **Banded P2, cost M.** A body that topo now reads as valid refuses whole in the mesh, typed; no door of the kernel mints a lone-vertex ring on a curved face today that this track has measured, which is what keeps it out of P1. It is dispatched as a unit after PR 7573 lands, because that PR rewrites `tessellate.rs`' join and `memo.rs`, two of the five call sites.

- 2026-11-23 — (TESSLANE, from `tesslane/certificate-decides`, PR 7615's review) **This unit also refuses a scaffolding strut typed at the door, under two conditions.** It is the same question from the other side: what mesh's door does with tier-1 scaffolding, against what topo decides.
  - **What was measured.** `crates/mesh/tests/loops_the_meridian_guard_admits.rs` builds a rim-only sphere cap with a meridian strut from the rim toward the pole (`EdgeCurveSpec::arc_of_circle`, a `Scaffold` description, not a wrap edge), one stopping short of the pole and one reaching it. `topo::validate` passes both and `topo::validate_closed` refuses both, `[ScaffoldingStrutVertex]`. `tessellate`'s contract is a closed solid at rest and it does not re-validate, and the census in `tessellate::joined` names a scaffolding strut as a broken precondition of its `debug_assert`. Scanned over 96 cells (tip 0.02, 0.05, 0.1, 0.2, 0.3, 0.5, 0.8, 1.0 short of the pole; δ 0.3, 0.2, 0.15, 0.1, 0.07, 0.05, 0.03, 0.02, 0.01, 5e-3, 2e-3, 1e-3; dev, default ε), the short spur answers on main at a497926d13: 75 `CertificateExceeded`, 21 panics in that census ("chord segment … is an edge of N face triangles"). On `tesslane/certificate-decides` at 1cfa09180c, where the rectangle lane corrects a triangle read over δ: 61 `CertificateExceeded`, 2 `UnresolvedWinding`, 33 panics. At that PR's fixed head, where a correction's point that cannot be inserted refuses on the rectangle lane too: 65 `Triangulation`, 31 panics (the cap's polygon is no box, so the triangulation's hull has sides that are no constraint; a point at such a side's middle can leave the side standing with a sliver on it, which asks for the same middle again). Nothing but a certificate, or that refusal, stands between the body and the panic.
  - **The walk's meridian guard is not the place.** `topo::surface_boundary::chart_image` reads the sphere face's loop the same for both spurs (cycle 4 half-edges, image 2, tips 1): it drops any half-edge followed by its own mate, which is also the shape of a valid seamed cap's wrap edge walked rim to pole and back. A guard reading the chart image would refuse that valid body.
  - **Condition 1.** The door calls topo's own check and does not spell tier 2's rule (a valence-1 vertex that is no wrap edge's tip, `validate.rs` tier 2 check 2) a second time.
  - **Condition 2.** The pole-reaching spur refuses with the short one, since it is the same invalid body. The body that meshes is the valid seamed cap: a wrap edge from rim to pole and back. ~~No builder of it exists in `mesh`'s tests today.~~ **Corrected 2026-12-05 (PR 7615's delta review):** one does, `the_one_face_ball`'s (`a_wrap_tip_cap_meshes_off_its_rim`, tier-3 valid), and PR 7615 already moves the two "meshes watertight" pins onto it (`loops_the_meridian_guard_admits::a_strutted_cap_outside_the_contract_and_the_valid_seamed_cap_answer_as_pinned`, through `the_one_face_ball::wrap_tip_hemisphere`). What is left for this unit: the strut that reaches the pole refuses typed with the short one, and the row's two strutted cells are replaced by the scan above as a committed row, every cell the typed variant and no panic. All 21 of main's panics go with it.

- 2026-11-23 — (TESSLANE, PR 7573 at its merge of main) The refusal the probe pinned came from the trimmed lane's walk over every loop of the face (`trimmed::faces_across`), which PR 7573 retires; with it gone a plain `tessellate` meshes the wall while `tessellate_with` still refused in the memo key's walk (`memo::FaceInputs::gather`). The two doors must answer alike, so the key neither refuses on a lone-vertex ring nor skips it: it folds the ring as a loop with no edges at its slot in face order, so a ringed face never shares an entry with its ring-free twin, and each door answers the lane's own answer. `lift_probes::a_ring_that_is_one_vertex_bounds_no_area` asserts the wall meshes, closed, to the same bytes through both; `lift_probes::a_lone_ring_answers_alike_through_both_doors` asserts a ringed plane face (the planar lane walks every loop) refuses `EmptyLoop` through `tessellate`, through `tessellate_with` fresh, and through it after its twin, and the wall meshes alike through all three (corrected on 2026-12-02: the key first skipped the ring, which let the twin's entry answer a ringed plane face). The other call sites (`walk::loop_half_edges` and `trimmed::loop_polygon`'s empty lift) stand as this item says.

2026-12-07 — (TESSLANE unit 6, PR 8613) `walk.rs` is the crate-private `boundary` module; `loop_half_edges` is unchanged there, and the citations above are re-pointed to it.
