---
id: a-crossing-between-free-form-faces-that-meet-has-no-side-to-read
kind: issue
title: a crossing the change of side does not show walks to a refusal — the crossed face not a plane or cylinder (cone, sphere, torus, spline, fit), a pair the certificate answers Cusp or Refuse, or a pair only a longer path of the nine stations shows; whether an existence test on a box (interval Newton or Miranda) can place where a path meets a carrier with no chart placement
status: open
opened: 2026-12-14
priority: P2
cost: M
refs: [a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness]
---


## Finding (embed/wedge-clears)

Between two faces that meet, a crossing is convicted by a change of
side (`injective::shown_to_cross`, called from `Bound::pair` in
`crates/topo/src/clearance.rs` on a pair of two faces the certificate
splits). Two stations of one cell are decided past the band on
opposite sides of the other face's carrier, and the part of the path
between them that can meet that carrier is placed inside the other
face's trim. What it leaves to the walk's budgets:

- **The crossed face's carrier.** The side is read in closed form
  (`injective::implicit_of`: plane, cylinder, sphere, cone, torus), but
  the placement inverts the chart on an interval box only for a plane
  or a cylinder (`injective::chart_placement`), so `passes` answers
  nothing unless the crossed face is one of those. A crossing through
  a cone, sphere or torus face is shown only the other way round,
  through a plane or cylinder face; one between two such faces, or
  through a spline or a fit, not at all.
- **A pair the certificate does not split.** The change of side is
  asked only of a pair the certificate answers `Split`. A pair it
  answers `Cusp` or `Refuse` is never asked.
- **One path per cell.** Only the shortest pair of opposite stations
  among the nine is read; a longer one could show a crossing that this
  one does not. That costs a refusal against `Crosses`, never a wrong
  verdict.

A free-form crossed face (a NURBS wall, a fit) has neither side nor placement, so the
reading never fires and the crossing walks to a refusal. The carvetail
fold (`sweep self_intersection_proves_injectivity::the_carvetail_fold_is_refused_at_its_seam_the_pair_budget_or_a_part_in_the_band_and_never_holds`,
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
