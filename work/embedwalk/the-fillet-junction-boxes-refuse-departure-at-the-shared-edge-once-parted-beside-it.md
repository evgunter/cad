---
id: the-fillet-junction-boxes-refuse-departure-at-the-shared-edge-once-parted-beside-it
kind: issue
title: The box along a fillet's line-arc junction, its pair beside the shared edge parted, refuses Uncertified Departure at the edge on every ask that refused Budget
status: open
opened: 2026-12-10
priority: P2
cost: M
---


## Finding

Measured by the probe pair of
`plane-faces-meeting-at-a-corner-across-crossing-carriers-are-not-parted-on-their-faces-beside-the-shared-cell`
(2026-12-10): the gate's ask logged and passed
(`embedwalk/budget-remeasure-instrument`'s hook) on main `1d2cc6898b`
(probe run 48551287210) and with that row's fix (run 48551296845).

`sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_at_rest`
asks 352 solids. On main 316 are `Embedded`, 10 refuse `Budget(Depth)`
(`3v3`/`10v3`, `4v1`/`6v3`, `5v1`/`12v5`, `5v3`/`12v5`, `6v3`/`12v5`, two
asks each) and 26 refuse `Uncertified { arm: Departure }` at an edge.
With the fix the same 316 are `Embedded` and none refuses on a budget:
the 10 refuse `Uncertified { arm: Departure }` at an edge, naming the
same face pairs, in 0.12 s to 0.56 s where they took 0.38 s to 1.04 s.
So past the distance path those asks meet a pair on the shared edge
that the departure arm does not certify. The 26 that refused it on main
still do. None of these is traced: which edge, which cells, and
whether it is the tangent end of the shared edge (the line `26v1`
ending where the arc `30v3` leaves it) or the box face tangent to the
arc's wall along the ruling, which
`work/embedsmooth/no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth.md`
may cover.
