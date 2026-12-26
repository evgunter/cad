---
id: point-in-solid-refuses-a-torus-face-bounded-by-a-spline-chord
kind: issue
title: point-in-solid refuses a torus face bounded by a spline chord (PartialTorusFace), so a body whose torus face a chord trims stops at the piece sort
status: open
opened: 2026-11-11
priority: P2
cost: M
---


Filed by SPIRICARM's rotational-lane stage 3 (`spiricarm/rotational-lane-torus`),
the torus twin of `point-in-solid-refuses-a-sphere-face-bounded-by-a-spline-chord`.

## What

Once a chorded torus face measures through the rotational lane, a
boolean whose result keeps one passes the result gate and can stop at
the result's piece sort, where point-in-solid reads no torus face a
spline chord trims:

```
Pieces(Probe { shell: ShellKey(1v1), source: PartialTorusFace { face: FaceKey(6v3) } })
```

`crates/sweep/tests/germ_tilted_rod.rs`
`other_spins_and_steeper_tilts_refuse_at_their_germs`: the fifth op of
every pose (the half donut against the tilted rod) stops there, pinned
as `"pieces on a torus face"` at the compiled ε.

## Done when

point-in-solid reads a ray against a chorded torus face (its trim test
on the face's projected images), and the row moves to a body held to
an independent volume.

## More evidence (ORBIT, `orbit/tilted-torus-rim`, 2026-11-23)

The section value now marches a plane tilted against a torus's axis
(`geom_brep::PlaneTorusPose`), so a plane face crossing a torus face
obliquely leaves the torus face trimmed by a marched (spline) edge:

- `crates/sweep/tests/germ_torus_doors.rs`
  `subtract_and_intersect_reach_the_doors_union_does`: the
  near-perpendicular bar's `B ∖ A` (the bar less the donut) stops at
  `Pieces(Probe { …, source: PartialTorusFace { … } })`, pinned there;
  its `A ∖ B` and `A ∩ B` build.
- `crates/sweep/tests/germ_coplanar_conic.rs`
  `every_op_refuses_or_answers_its_closed_form`: the outer-equator box
  fixture's three ops build to their closed-form volumes, and
  `point_in_solid` on each result refuses `PartialTorusFace` at every
  witness, pinned as an outcome.

Further sites pinned by PR 7617, each skipping the piece sort's
`PartialTorusFace` for ops past ∪ under a floor that one such op builds
and is held to its truth:

- `crates/sweep/tests/germ_interior_oval.rs` `the_corner_bar_builds_its_lenses`;
- `crates/sweep/tests/germ_plane_torus_frame.rs`
  `the_donuts_corner_bar_builds_at_its_end_squares` and
  `a_general_pose_builds_to_its_volume`;
- `crates/sweep/tests/germ_torus_doors.rs`
  `subtract_and_intersect_reach_the_doors_union_does` (the near bar's
  `B ∖ A`);
- `crates/sweep/tests/germ_torus_rods.rs` (the fuzz reads `p` nowhere on
  such a body and holds it by its volume identities).

## The region half (EMBEDWALK, `embedwalk/share-nothing-region`, 2026-11-25)

`torus_region::torus_face_region(body, face, splines)` now reads a
spline edge where it is handed the scalar's spline reader, through the
mechanism PR 7755 built for the sphere (`Legs::splines`,
`region::spline_landings`, `region::pieced_edge_hit`): its roster admits
`Nurbs` with a reader, and its boundary pre-pass reads a spline edge
piece by piece on `TORUS_REGION_SPLINE`. The embedding walk's cell door
hands it the reader (`contain::curved_face_placement_reading`, from
`cell_region::place`); `point_in_solid` does not yet:
`solid_contain::face_geo_arms`'s torus arm passes `None`, beside the
sphere arm's `splines`. Handing it over there is this row's remaining
step, and it moves the `PartialTorusFace` pins listed above. Row:
`torus_region::tests::a_patch_bounded_by_spline_edges_reads_its_side`.

## 2026-11-26 — not closed by PR 7801 (INSIDE orchestrator)

PR 7801 lets `torus_face_region` admit `Nurbs` edges at every scalar, so `face_geo`'s torus arm now reads spline edges. But `germ_tilted_rod` still pins its stop as `"pieces on a torus face"`, and that pin stayed green on 7801's CI. So the stop this row names is unmoved. Re-measure what stops there now before building.

## 2026-12-10: the outer-equator box site answers (`inside/coplanar-conic-out`)

On main `fb1154b5c`, `point_in_solid` answers every witness on the
outer-equator box fixture's three results in
`crates/sweep/tests/germ_coplanar_conic.rs`. It no longer refuses
`PartialTorusFace` there, so that row no longer pins the refusal. The
change came with PR 7801's spline arm. The piece-sort sites listed above
were not re-measured.

## 2026-12-24: the tilted rod answers at 1e-6 and 1e-9, and not at 1e-12

Since the interior-loop guard reads two implicit faces
(`sectarms/guard-two-implicit-faces`), `germ_tilted_rod`'s rods past the
inner equator build, and the piece sort and `point_in_solid` answer each at ε
1e-6 and 1e-9. At 1e-12 some still refuse, by the count of the edge's spans
and not by the face's arm:
`a-marched-edge-of-more-spans-than-the-piece-budget-is-read-by-no-point-query`.

## Read 2026-12-26 (nothing run)

- Can a spline chord alone still raise `PartialTorusFace`? By reading, no.
  The one place that mints it is the torus arm in
  `crates/topo/src/solid_contain.rs`, where `torus_face_region` answers
  `None`. That comes from `region::boundary`, which gives `None` only for an
  edge with no certified curve that is no placeholder, or a carrier kind
  outside the admitted list; the torus's list is `Circle`, `Spiric`, `Nurbs`.
- So a site that still stops with this refusal has an edge of another kind
  or an uncertified one, and not a spline chord by itself.
- The skip arms are still in `germ_torus_doors.rs`, `germ_interior_oval.rs`,
  `germ_plane_torus_frame.rs` and `germ_torus_rods.rs` (`crates/sweep/tests`).
  They let a refusal through, so a green run does not show it happens.
- Next step: run those four with the skip arms made failures. If none goes
  red, what this row names is done and the arms can come out.

## Second read 2026-12-26 (nothing run)

- Left open: it needs a run. The refusal as titled is gone by reading:
  `torus_face_region_as` admits `Nurbs`, and `region::boundary` answers `None`
  only for another carrier kind or an uncertified edge that is no placeholder.
  `germ_tilted_rod.rs` `holds` now checks a volume and point probes.
- The skips are still there, each citing this row or its refusal:
  `subtract_and_intersect_reach_the_doors_union_does` (`germ_torus_doors.rs`),
  and arms in `germ_interior_oval.rs`, `germ_plane_torus_frame.rs` (two) and
  `germ_torus_rods.rs`. `germ_coplanar_conic.rs` also still has a
  `PartialTorusFace` arm. The doc of `PieceSortError::Probe` (`pieces.rs`)
  still says that such a difference reaches the refusal.
- To close: make those arms failures, run them at each ε, then take the arms
  and the `pieces.rs` sentence out.
