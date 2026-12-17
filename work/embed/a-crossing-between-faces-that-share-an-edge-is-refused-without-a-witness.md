---
id: a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness
kind: issue
title: a real crossing between faces that meet is refused without a witness, and walks to the depth floor first; whether a reading that is not distance's (such as a certified change of side away from the shared cell) can point at it
status: closed
opened: 2026-12-06
closed: 2026-12-14
priority: P2
---


## Finding

Between two faces that share an edge the embedding question
(`topo::clearance::embedded`) reads distance only to clear a pair of
cells: a pair it does not clear is the angle reading's
(`Bound::pair` in `crates/topo/src/clearance.rs`, the routed arm;
`injective::strip` beside `certify_pair_in` in
`crates/topo/src/injective.rs`), which certifies, splits or refuses
and never convicts. So a real crossing between two such faces is
refused, `Uncertified { Departure }`, with no witness, where it was
told `Crosses` while distance read those cells. The refusal is
`Uncertified { Departure }` on most bodies; `Uncertified { SecondOrder }`
where tier 3 reads the shared edge an end (the carvetail fold at
ε 1e-6); and `Budget { Pairs }` on some (9 of 54 crossings in one
reviewer's probe grid of plane tongues).

It is also slow: the walk splits the crossing's cells to the depth
floor before it refuses, where distance's exhibit arm offered a
witness at a subtree's root.

## Population (embed/wedge-clears, sweep at ε 1e-9)

| row | main | head |
|---|---|---|
| `self_intersection_proves_injectivity::the_carvetail_fold_is_refused_at_its_seam_and_never_holds` | `Violated` on walls 0 and 1, witness at `v ≈ ½` | `Refused(Uncertified { Departure })` on the two walls at their seam |
| `self_intersection_proves_injectivity::a_base_tipped_through_a_cut_cones_wall_never_reads_embedded` (tipped by −0.05 and −0.01) | `Violated`, the wall against the base | `Refused(Uncertified { Departure })` on the base and the wall at a rim vertex, 17 886 splits |
| `self_intersection_proves_injectivity::a_seam_crossing_cylinder_pierced_by_a_face_on_its_edge_never_holds` | `Violated`, the flap against the wall at `u = 5` (1 split) | `Refused(Uncertified { Departure })` on the wall and the flap at their strut (11 183 splits) |
| `a_seamless_pipe_cut_by_an_oblique_plane_measures::the_mitre_folded_back_through_the_wall_is_refused_at_its_ellipse` (topo) | `Violated`, the band against the wall off the ellipse | `Refused(Uncertified { Departure })` on the wall and the band at the ellipse (16 029 splits) |

The three `a_flap_through_…` rows (faces that share a vertex only)
are unrouted and keep `Crosses`. A valid body main convicted is now
refused too, by the same routing: the flat cone of
`self_intersection_proves_injectivity::a_flat_cone_on_its_base_is_never_told_it_crosses`,
told `Violated` (cone against disc) on main in two of four turns at
both scalars. Cost of the rows in the PR body
of `embed/wedge-clears` (opt 1, the gate's env).

## The design question

Whether a reading that is not distance's can point at such a
crossing: for example a certified change of side, a separator through
the shared cell whose sign over one face's cell flips between two
cells away from the shared cell, which would locate the crossing
without reading a separation in the band as a coincidence. Such a
reading would answer both halves: the missing witness and the walk to
the depth floor. Not a zone (Ev on PR 4335: the extent "is a level
set, not a decision. Nothing should read it").

## Closed (2026-12-14)

Ev approved the change of side on PR 9184 (`[topology.tiers]`, "A pair
of cells shown to cross"). `injective::shown_to_cross`, read in
`Bound::pair` on a pair of two faces the certificate splits, convicts a
pair whose cell is decided past
the band on both sides of the other face's surface, with the path's
meeting point placed inside the other face's trim. The witness is
`Crossing::SideChange`. The tipped base, the seam cylinder, the mitre and
the tongue crossings are told `Crosses` with a side change. What it
does not show still refuses: a crossed face that is not a plane or a
cylinder (the placement is `chart_placement`'s; a cone, sphere or
torus face is crossed only the other way round, and two such faces or
a spline or fit not at all), a pair the certificate answers `Cusp` or
`Refuse` (never asked), and a crossing only a longer path among the
nine stations shows (only the shortest opposite pair is read). That is
`a-crossing-between-free-form-faces-that-meet-has-no-side-to-read`.
