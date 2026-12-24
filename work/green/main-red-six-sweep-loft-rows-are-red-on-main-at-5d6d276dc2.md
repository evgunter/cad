---
id: main-red-six-sweep-loft-rows-are-red-on-main-at-5d6d276dc2
kind: issue
title: main red: six sweep loft rows are red on main at 5d6d276dc2 (rim checks read twice, seams judged, an iso image lost, lens-blade bits)
status: closed
opened: 2026-12-22
priority: P1
closed: 2026-12-23
---


Found by BOXFINISH while reading PR 9750's inherited reds. Measured on main
`5d6d276dc2`, in the `probe` workflow run 50996024969 (workflow_dispatch,
topo and sweep, default ε, slow set included). No live row names them: the two
`a_lofted_arc_wall` main-red rows were closed 2026-11-09, and
`a-lofted-lens-blade-row-fails-in-a-release-build-and-no-row-holds-it` (P3) is
about a release build.

The six rows and their messages:

- `sweep` `a_loft_computes_its_walls_in_t::a_lofted_arc_wall_is_a_function_of_the_sections_bulge`
  (`crates/sweep/tests/a_loft_computes_its_walls_in_t.rs:157`): "the build
  reads exactly the one stated rim image's checks again at its edge
  certificate". Two SymIds read 2 and 4 times against the winding's 1 and 3.
- `sweep` `a_swept_cusp_is_legal_at_rest::a_cusp_loft_passes_with_its_nurbs_seam_unjudged`
  (`a_swept_cusp_is_legal_at_rest.rs:228`): `Some(SmoothUnderdetermined)`
  where `Some(Unmarked)` is pinned.
- `sweep` `a_swept_cusp_is_legal_at_rest::a_loft_whose_sections_disagree_passes_with_the_seam_unjudged`
  (`a_swept_cusp_is_legal_at_rest.rs:340`): `Some(Transverse)` where
  `Some(Unmarked)` is pinned.
- `sweep` `a_lofted_lens_blade_certifies_its_sign::a_lofted_lens_blade_certifies_its_sign_and_its_number`
  (`a_lofted_lens_blade_certifies_its_sign.rs:171`): the blade's bits at the
  default ε moved in the last digits of the second word
  (`4517295967742459904` against the pinned `4517295967742372524`).
- `sweep` `split_edge_loft_charts::a_split_edges_description_carries_the_parents_image`
  (`split_edge_loft_charts.rs:167`): "the fixtures hold an edge described by
  an iso image: 0".
- `sweep` `a_sheath_grafted_on_its_blade::a_sheath_on_its_blade_stops_where_its_walls_touch_on_the_rim`
  (`a_sheath_grafted_on_its_blade.rs:141`): "each arc rim's on-row checks are
  read once", 56 against 52.

**Not traced: which merge turned them red.** Several read like one cause: a
loft's seam or rim now judged or read again where it was not. The lane that
found them suggested PR 7537 (loft junctions) as a place to start, but did
not trace it. Bisect over the probe workflow, or over `nightly` if it runs
these rows.

**What done is.** Each row is green on main, at its cause: either the change
is a defect and is fixed, or it is a correct new reading and the pin is
re-cut, with the reason recorded on the row.

**2026-12-22 (CIW, from PR 9525's slow set): two `editor-core` rows are red
on main beside these six, and no row named them.** Probe run 51193949490 on
main at `cbda3686b2` (default ε) fails both, with the messages PR 9525's slow
set reads (run 51171477494):

- `m10_2_measure::a_cusp_loft_document_gathers_with_its_nurbs_seam_unjudged`
  (`crates/editor-core/tests/m10_2_measure.rs:1320`): "the cusp seam is
  unjudged", `Some(SmoothUnderdetermined)` where `Some(Unmarked)` is pinned.
  It is the document twin of `a_cusp_loft_passes_with_its_nurbs_seam_unjudged`
  above, and reads the same value.
- `m10_4_stackup_interval::a_loft_section_seed_rides_the_section_to_the_measure`
  (`crates/editor-core/tests/m10_4_stackup_interval.rs:1897`): "a boxed section
  certifies at Interval", `Receipt { certified: 0, refused: 1, splits: 0 }`
  where `certified: 1, refused: 0` is pinned. The refusal is a `FlipCrossing`
  on `pcurve_iso_boundary`, `Positive` to `Zero`. Whether it shares a cause
  with the others is not traced.

- 2026-12-23 (GREEN, lane B, PR 9849): the six sweep rows above are settled, each bisected locally over main's first-parent merges (sweep's `all` at opt-level 1, and at CI's opt-level-0 test-crate wrapper for the lens blade's bits, which an opt-1 build does not reproduce). Not PR 7537.
  - The two cusp-seam rows turn at PR 9514 (EMBEDSMOOTH, one reader of an edge's contact class over the whole edge). It closed the gap they pinned: the cusp seam is now a cusp end (`SmoothUnderdetermined`, `End(Cusp)`), the disagreeing seam a convex crease (`Transverse`, `Crease(Convex)`). Re-blessed.
  - The arc wall's and the sheath's iso-check counts (2 extra against 1; 56 against 52) turn at PR 9677 (EMBEDSMOOTH, a loft's junctions minted as shared rows). Pinned red at every ε on main's readings (the review found the move unexplained), on `work/embedsmooth/a-lofts-shared-row-junctions-read-an-arc-rims-iso-checks-again-since-pr-9677.md`.
  - The split-edge row turns at PR 9677 too: its fixtures hold no iso-image edge. Pinned red at every ε on `work/embedsmooth/split-edge-loft-charts-holds-no-iso-image-edge-since-pr-9677.md`.
  - The lens blade's bits turn at PR 9719 (BOXFINISH, check 7 off the walk's own sum): the pad's last digits, two parts in 10¹¹; the volume is unchanged. Re-blessed.
  - The two `editor-core` rows CIW added on 2026-12-22 (below) are not settled here, so the row stays open.
- 2026-12-23 (GREEN, lane B, PR 9919): the two `editor-core` rows are settled, each bisected locally (editor-core's `all` at opt-level 1).
  - `m10_2_measure::a_cusp_loft_document_gathers_with_its_nurbs_seam_unjudged` turns at PR 9514 with its sweep twin: the seam is marked `SmoothUnderdetermined` and classed `End(Cusp)`. Re-blessed.
  - `m10_4_stackup_interval::a_loft_section_seed_rides_the_section_to_the_measure` turns at PR 9677: the box's one leaf refuses a `FlipCrossing` on `pcurve_iso_boundary`, `Positive` to `Zero`, which the merge does not explain. Pinned red at every ε on `work/embedsmooth/a-boxed-loft-section-refuses-a-flip-crossing-on-pcurve-iso-boundary-since-pr-9677.md`.
  - Every row of this item is now settled, so it closes.
