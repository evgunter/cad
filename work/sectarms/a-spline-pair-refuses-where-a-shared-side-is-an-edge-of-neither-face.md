---
id: a-spline-pair-refuses-where-a-shared-side-is-an-edge-of-neither-face
kind: issue
title: A spline pair refuses where its walls share part of a side that is an edge of neither face, or meet again past a cut
status: open
opened: 2026-12-24
priority: P1
---

A side of two spline walls that both hold over its whole length is handed
to the pair's reading whole, whatever part of it the two faces' edges cover
(`crates/topo/src/boolean/spline_known.rs`, `whole_side`). Where the walls
share only part of a side, only the edges and their stretches are handed
over, and a pair refuses `PairTangency::Boundary` where those leave some of
the shared part out: the pair's reading is over the two whole charts, and
that part is in the section there, though neither face reaches it.

## Where it is met

- **Walls that share part of a side**, each face cut back from it: two
  lofts stacked turned on one another, one of them then cut along its
  height so that neither piece has the whole shared stretch as its edges.
  No body has been built that does this yet.
- **Walls that meet again past a cut.** Two walls share a whole side and
  their carriers cross elsewhere, where a cut has taken one of the pieces
  away. The pieces do not meet there, and the pair refuses, since the
  reading is over the whole charts
  (`walls_that_share_a_side_and_meet_again_are_not_cleared`, its pose past
  both faces). The refusal is right by what the reading is asked; the
  guard's rule asks less.

It is P1 and not P0 because no body that reaches it is known.

A square loft slid along its side on another refuses for another reason, and
has a row of its own
(`work/sectarms/a-straight-edge-along-part-of-a-loft-walls-side-is-not-handed-to-the-guard.md`).

## Fix

Ask over the two faces' own part of each chart, which is what the guard's
rule asks about (`crates/geom-brep/README.md`, *interior-loop guard*): read
the pair over a window of each chart that holds the face, its sides taken as
the ends of the rectangle. What is past the window is set aside as the
part of a wall past an implicit face's end is
(`crates/geom-brep/src/pair_section/spline_implicit/faces.rs`).

## What the topology would hand over

- **Each face's window**: the chart rectangle that holds the face, from the
  boxes of its boundary edges' images in the wall's chart
  (`crate::pcurves`), rounded outwards.
- **The shared rows cut to the window.** `shared` hands over every row that
  an edge of either face runs. Along a shared side, those cover the part
  that lies in either window, so the rest is outside both.
- **What stands at each side of a window**: a side of the chart, or a cut
  inside it. Only a side of the chart can hold a row that both charts
  share, and at a cut the section leaves the window and ends there.
- **The corners of the seam at a cut**, where the two windows end along the
  shared side: they are the ends of the last edge there, and are corners of
  neither chart.
