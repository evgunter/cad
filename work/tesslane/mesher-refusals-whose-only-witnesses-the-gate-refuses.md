---
id: mesher-refusals-whose-only-witnesses-the-gate-refuses
kind: issue
title: mesher refusals whose only witnesses are bodies the gate refuses
status: open
opened: 2026-12-12
priority: P3
cost: M
refs: [tessellate-takes-the-finished-body]
---


Filed by `tesslie/finished-body` (2026-12-12). `mesh::tessellate` and `tessellate_with` take `&AtRestBody<f64>`, and they are the mesher's only doors: the memo replay and editor-core's pick index both go through `tessellate_impl`, and no other pub fn in `mesh` reads a body. That PR retired the guards that only an unfinished body reaches, as `unreachable!`: a pending face (`UnsupportedSurface`), null scaffolding (`NullScaffoldEdge`), an empty loop (`EmptyLoop`, and the lift's `OuterEmpty`/`RingEmpty`), and a loop with no stored row (`DomainUnread { Gap }`).

The refusals below stay typed. Every test that witnessed them meshed a body the gate refuses, and those tests were deleted with the PR. Each one needs either a finished body that reaches it, kept as its witness, or retiring like the four above (DESIGN `[failure.taxonomy]` row 4). The gate's verdict on each deleted witness is given in brackets.

- `BoundaryBoundsNoRegion` (`planar` and the chart lane). Witnesses were the planar and spline laminas and the retraced ring in `faces_that_bound_no_region.rs` [ScaffoldAtRest]. (The two-short-arc lens in the same file was a geometry row, not a refusal witness: `mesh-coverage-lost-with-the-gate-refused-fixtures`.)
- `DomainUnread { OuterOpen | RingOpen | NoShift | Shifts | Copies | Undecided | SplineTrimUnread }` (`trimmed::face_domain`). Witnesses were the rim-only sphere caps, the rim-only torus face, the one-rim cylinder and the cone apex cap (`meridian_free_face.rs`) [ChartSingularityNotAVertex, EssentialCyclesUnpaired, LoopRoleInverted]; the rim-free loops and the hemisphere pair (`loops_with_no_rim.rs`) [EssentialCyclesUnpaired, ChartSingularityNotAVertex, ScaffoldingStrutVertex]; the pole-crossing half cap and the apex-crossing bowtie (`mesh11_arc_branch.rs`, `mesh11r1_probes.rs`) [ScaffoldAtRest]; the spline rim-only cap (`faces_that_bound_no_region.rs`) [CreasedSurface]; and a swapped surface (`route_rows.rs`) [DescriptionNotAdjacent]. **`OuterOpen` is reachable from a finished body, so it stays typed:** a seamless pipe and a seamless frustum finish with no findings and refuse `OuterOpen` at δ 1e-2 and 1e-3 (`mesh/tests/a_seamless_band_refuses_its_outer_loop.rs`). The other causes still want a finished witness.
- `OuterLoopEnclosesNoArea` (`planar`, added on main while this unit was open). Its witness was the planar lamina (`faces_that_bound_no_region.rs`, `a_planar_lamina_encloses_no_area_and_refuses`) [ScaffoldAtRest]. `faces_that_bound_no_region.rs` held only laminas and the spline rim-only cap, and is gone.
- `SelfTouchingTrimLoop`. Witness was the slit between the one-face ball's tips (`the_one_face_ball.rs`) [DescriptionNotAdjacent].
- `TrimLoopOrientation`. Witnesses were the keyway's complement (`r2_mesh7_probes.rs`) [ScaffoldAtRest] and the wall wound against its sense (`m5_pr11_trimmed.rs`) [LaminaWedge].
- The chart lane's iso-rectangle shape door, the branch door and the zero-width slit (`iso_rectangle_door.rs`, `mesh7r1_probes.rs`, `mesh8r1_probes.rs`, `mesh8r2_probes.rs`). Witnesses were the keyway, the oblique lens, the pole-crossing arc and the slit [ScaffoldAtRest, ScaffoldingStrutVertex].
- The fitted cache's refusal at the chord pass and in the trim walk (`fitted_refusals.rs`) [Pcurve]. Retired by PR 9245: a fit now meshes on a spline chart through its held net, and the header-only file is deleted. The ellipse wall in band with no image (`route_rows.rs`) [DescriptionNotAdjacent].
- `MissingEntity`. About forty sites (`boundary.rs`, `chords.rs`, `memo.rs`, `planar.rs`, `sizing.rs`, `trimmed.rs`, `chart_table.rs`, `nurbs_cert.rs`). Some read the body's own keys, which a finished body resolves. Others look up the mesher's own maps, where a miss is the mesher's defect. Neither reading is a refusal of input.

A row on this slate that the same change bears on: `missing-pcurve-cache-refusal-has-five-spellings-and-a-wrong-noun`. It should be re-read against a finished body.

## Merged from `no-row-reaches-boundary-bounds-no-region-on-the-planar-lane` (2026-12-24)

On `BoundaryBoundsNoRegion`, planar lane: since PR 9073 `chart_frame` refuses a loop of no width as `OuterLoopEnclosesNoArea` first, so a lamina would not reach it even past the gate. The shape that should is an outer loop of nonzero area whose triangulated sides are all of even count, such as one wound twice round a region. Build it, or say in the variant's doc that no finished body has it.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
