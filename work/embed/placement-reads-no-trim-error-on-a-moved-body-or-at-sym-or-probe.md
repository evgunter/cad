---
id: placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe
kind: issue
title: "Placement reads no trim error on a moved body, or at Sym or Probe: the locus is matched to the face's carrier by value, which those never are, so placement falls back to the band"
status: open
opened: 2026-12-20
priority: P2
cost: M
---

Found by the review of PR 9642 (`placement-decides-at-the-trims-certified-error-in-both-steps`). Not fixed there: the PR's scope is the bodies where the edge's locus and the face's carrier match by value.

**What happens.** `crates/topo/src/cell_region.rs` `StopError::of` reads an edge's locus bound only where the face's carrier is one of the locus's pair by content (`shares_content_by(surface, T::same_value)`). Two cases fail that gate on a valid edge:
- **A moved body.** `crates/geom-brep/src/certify.rs` `EdgeCurve::carried` (`:4243`) keeps the certificate's locus on its own support, the carrier and surfaces before the move ("check 6 reads it only where that support is the image's by value"). After an isometry, the face's carrier is the image's, so the gate compares the moved plane against the unmoved one bit for bit and fails.
- **Sym and Probe.** `Real::same_value` answers `false` by default (`crates/geom-core/src/real.rs:416`), and `Sym` (`crates/geom-core/src/sym.rs:5509`) and `Probe` (`crates/geom-core/src/k_stats.rs:2904`) keep that answer on purpose, since a read would drop their decision record. So no locus is ever read there.

**The direction is safe.** Every such stop reads `StopError::Band`, and the face's centre is placed at the band: today's margin, as before the mend. The gate is stricter than the fact. An isometry keeps every distance, so the moved edge's miss bound holds for the moved face's carrier.

**What would mend it.**
- For the moved body: carry the decided bound through the move as a number, not as a support to match. The certificate's locus band zero is a distance, which an isometry keeps. One way: `EdgeCurve::carried` marks the locus as moved by a known isometry, and placement reads its bound against the face that moved with it.
- For Sym and Probe: a reading of the bound that records nothing to drop, since the bound is the band's zero, a constant.

Either must keep the bound a fact about this edge and this face, not a value assumed.

## A third case: faces with a chart singularity (2026-12-20)

The fix pass also places every face whose carrier has a chart singularity at the verdict band, whatever its trims carry. This covers spheres, tori and spindles, and any carrier `chart_singularity::singular_points` names: a cone's apex, a spline's collapsed side. The site is `placement_band` in `crates/topo/src/cell_region.rs`, pinned by `a_face_with_a_chart_singularity_is_placed_at_the_band`.

This is conservative and safe, but it narrows the mend's reach again. R2's delta check of the fix noted it, and it is in the same family as the two cases above. A mend would read the trim's error away from the singular set and keep the band only in cells that hold a singular point.

## It costs valid bodies once the rests are asked (2026-12-23, `embed/rest-ask-wired`)

"The direction is safe" holds of the placement and not of what stands on
it. An edge's head (`part_distance::within_by_surface`) is placed by this
reading, so beside a stop read at the band its foot is not placed inside
until it stands a band from the stop, and the head stops short of where
the edge leaves the level. The rest then starts in the band and the pair
refuses. With the rest ask wired, at `f64`, these `sweep::all` rows of
bodies that hold refuse so (the last stop the placement left undecided is
`StopError::Band`, and the closed-form leave is past where the head
stopped):
- `self_intersection_proves_injectivity::the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`:
  a line over a plane face trimmed by ellipses, stopped at 1.1e-8 of a
  leave at 1.6e-8;
- `…::a_split_cone_holds_through_its_wall_and_out_through_its_cap`: 1.1e-8
  of 1.46e-8;
- `…::a_cone_cut_through_its_apex_past_a_graze_is_embedded_where_its_plane_holds_both_rulings`:
  1.1e-8 of 1.6e-8;
- `split_section_rings::a_seam_corners_section_faces_are_embedded_beside_their_arcs_in_every_pose`:
  1.4e-8 of 4.8e-8.

It holds up
`the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`
(P1). Which of the cases above each body is was not traced.
