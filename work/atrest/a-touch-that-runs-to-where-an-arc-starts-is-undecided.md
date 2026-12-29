---
id: a-touch-that-runs-to-where-an-arc-starts-is-undecided
kind: issue
title: Two parts that touch along an edge that ends where a flat face's arc starts, over that end, give six findings
status: open
opened: 2026-12-29
priority: P1
cost: M
---

A plate `4 × 3 × 1` has the upright corner at `(4, 0)` rounded by 0.25, so the
straight part of its side `x = 4` starts at `y = 0.25`. A block over
`[4, 5] × [-1, 1]` stands beside that side with its foot on the plane of the
plate's top. Without the rounding the check is silent, with three rows. With it
there are none, and six findings, as drawn and turned. Held by
`crates/editor-core/tests/parts_beside_a_plate_with_an_arc.rs`
`a_touch_that_runs_to_where_the_arc_starts_stays_loud`.

The two parts touch along `x = 4` from `y = 0.25` to `y = 1`, and the arc starts
at `y = 0.25`, inside the block's edge. It is loud, so nothing wrong is
certified. Two causes, by reading and not traced, and both have to go for the
scene to be quiet:

- **The arc's end touches the block.** Two of the block's faces are left
  undecided against flat or round faces of the plate: `census::in_plane`
  `arcs_in_sight` passes a flat pair by only where every arc of one is apart
  from the other face, or where one face stands on the other's plane, and the
  round wall at the arc is on no record. An arc that meets the other face at an
  end of its own, and nowhere else, hides nothing either: its end is a vertex,
  which the sweeps read.
- **The corner there is not read.** `link::FaceSector::cleared` reads a corner
  of a flat face with an arc where both its edges are straight. At the arc's
  end one is not, and the plate's round wall is no flat face, so the touch is
  `CurvedUnread::Unreadable` between the two solids.
