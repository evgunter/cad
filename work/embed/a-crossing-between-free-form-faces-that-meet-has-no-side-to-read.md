---
id: a-crossing-between-free-form-faces-that-meet-has-no-side-to-read
kind: issue
title: a crossing between faces that meet, where the other face is free-form, has no closed-form side and is not convicted; whether an existence test on a box (interval Newton or Miranda) can place the point where the path meets it
status: open
opened: 2026-12-14
priority: P2
refs: [a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness]
---


## Finding (embed/wedge-clears)

Between two faces that share an edge, a crossing is convicted by a
change of side (`injective::shown_to_cross`, called from `Bound::pair`
in `crates/topo/src/clearance.rs` on a pair of two faces the certificate
splits). Two points of one cell are
decided past the band on opposite sides of the other face's surface, and
the point where the path between them meets that surface is placed
inside the other face's trim. Both halves need the other surface in
closed form. The side comes from `injective::implicit_of`'s signed
distance. The placement inverts the surface's chart on an interval box
(`injective::chart_placement`: plane and cylinder).

A free-form other face (a NURBS wall, a fit) has neither, so the
reading never fires and the crossing walks to a refusal. The carvetail
fold (`sweep self_intersection_proves_injectivity::the_carvetail_fold_is_refused_at_its_seam_and_never_holds`,
two spline walls) is refused `Uncertified { SecondOrder }` at the seam
at ε ≥ 1e-7, and `Budget { Pairs }` on the walls below, in about 7 s.

## The question

Whether an existence test on a box can stand in for the closed-form
side: interval Newton, or a Miranda (Poincaré–Miranda) sign test of the
difference `x(s) − y(u, v)` over the path's segment against the other
face's chart box. Either one proves a point of the path on the other
surface inside a box the trim placement then reads. Sphere, cone and
torus have a closed-form side already, but no chart placement, and
would take the same route or an inverse chart of their own.
