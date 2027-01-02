---
id: two-flat-faces-of-a-split-ball-are-parted-by-nothing-at-the-least-eps
kind: issue
title: At ε 1.37e-12 two flat faces of a valid split ball that share one edge are refused Uncertified at the departure arm, and why is not traced
status: open
opened: 2026-12-28
priority: P3
cost: M
---


Filed 2026-12-24 from PR 10399, whose body row pins it by kind.

## Finding

`sweep`'s `reach_split_gate_azimuth::flat_faces_on_a_line_that_ends_at_two_arcs_are_embedded` cuts a ball at the far scale and asks each pair of flat faces of each half alone. At ε 1e-9 and 1e-6 every pair is `Embedded`. At the least ε, 1.37e-12, the side cap `1v1` and the flat face `3v1`, which share the edge `7v1`, are refused:

    1v1 / 3v1: Refused(Uncertified { a: 1v1, b: 3v1, shared: Edge(7v1), arm: Departure })

Tier 3 passes the body. Before the least ε was raised from 1e-12, the revolve refused the ball there and the pair was not asked.

**Not traced.** The same cap's other refused pair, `1v1`/`7v3`, is: the end of the cap's arc, 437.5 m in radius, is enclosed in the plane's chart only in a box 2.9e-12 by 4.0e-12 m, wider than ε, so its corner is not cut (topo's `the_refused_pair_of_the_azimuth_split_is_certified` holds that). Whether this pair stops on the same width was not looked at.

## First step

Print the two presentations and the reason of `present_cut_on_an_edge` for the last cell the pair is asked in. If it is the arc's end again, the fix is a tighter enclosure of an arc's end in a plane's chart whose origin lies far off, and both pairs move with it.
