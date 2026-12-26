---
id: a-ball-drilled-through-its-seam-less-a-wedge-over-both-poles-refuses-since-check-6-reads-its-side
kind: issue
title: A ball with a hole across its seam, less a wedge over both poles, refuses since PR 11204: its boundary passes both poles more than once
status: closed
opened: 2026-12-26
priority: P0
cost: M
closed: 2026-12-26
pr: 11362
---


## What a user meets

A ball of radius 1, one full revolve, with a round hole in its side at the
azimuth of the revolve's seam, less a 20 degree wedge from the axis past both
poles, at azimuth 23 to 43, clear of seam and hole. It refuses:

> the Boolean's result is not a finished body, so no body is returned: which
> side of a curved face its boundary encloses cannot be read: its boundary
> passes both poles of its surface, and is not shown to pass each of them just
> once

It built, with a valid result, before main took PR 11204 (`52e0efbb362`). P0: a
regression on a simple shape. A revolve puts its seam in its sketch plane, so a
hole drawn along that plane is what meets it.

## Measured

`f64`, the default ε, on main `6761066bee0`. The hole is a round radial peg of
radius 0.1 at height 0.36, from radius 0.2 out; the wedge a prism of radius 3
over heights -2 to 2.

| Hole at | Ball less wedge | Wedge less ball | Ball ∩ wedge | Ball ∪ wedge |
|---|---|---|---|---|
| azimuth 0, on the seam | refuses | 5.923667512 | 0.232695068 | refuses |
| azimuth 100 | 3.933143955 | 5.923652013 | 0.232710567 | 10.089506535 |

A hole of radius 0.2 on the seam, less a wedge of 90 degrees at azimuth 90,
builds.

Five scenes of the review of PR 11306 changed so between two merges of main,
15 results in all, and plain main refuses the same 15. Of one the result had
been: ball less wedge 3.933173461, `validate_geometric` and
`validate_pseudomanifold` clean (`ball1_balld_20_mirror@23` of `gen5.py ball 60
1`, `review-probes/ball-wedge-11306/` on
`doors/lists-keep-their-entries-review`).

## The cause

The merge takes one of the two pieces that the hole leaves of the seam, so the
face that is left has one of them, an edge that it has on both sides, from a
pole to the hole. Its one loop passes that pole twice, along the wedge's sides
and up and back along the seam, and the other pole once. PR 11204's check read
the side of a loop that passes both poles only where it passes each once
(`CurvedSideWhy::BothPoles`, `crates/topo/src/spline_trim.rs`).

An edge that a face has on both sides bounds no area. So the check counts the
passes on the face's surface cycles (`crates/topo/src/surface_boundary.rs`), its
loops with such edges left out, and a pole that only such an edge reaches is a
point inside the face (`PolePasses`).

## Done when

The first row of the table builds in every op, with the second row's volumes but
for the hole's own share.

## Closed by PR 11362

The first row of the table builds in every op: 3.933159454, 5.923667512,
0.232695068 and 10.089522034, what it built before PR 11204. The hole reaches
into the wedge, which is its share. One face still refuses that built then:
`a-union-face-with-one-pole-inside-it-and-two-corners-at-the-other-refuses-its-side`.
