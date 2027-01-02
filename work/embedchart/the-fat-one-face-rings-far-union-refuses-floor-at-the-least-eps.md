---
id: the-fat-one-face-rings-far-union-refuses-floor-at-the-least-eps
kind: issue
title: The fat one-face ring's far union with its 0.3 bar refuses Floor at the least eps 1.37e-12
status: open
opened: 2026-12-25
priority: P2
cost: E
---


## What

`sweep::all a_torus_wall_corner_against_its_cutting_plane::the_fat_one_face_ring_holds_its_corner_bars_at_its_vertex_in_every_pose`
(`crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs:421`) is red at the
least ε, 1.37e-12, and green at 1e-12, on main `f0c54b3c50` (run locally):

    w 0.3, T ∪ P, a hundred units out at f64: Refused(Floor { at: Run { of: First, stranger: Rest(EdgeKey(37v1)) }, a: FaceKey(3v9), b: FaceKey(5v5) })

It passed at 1e-12 in the 12-24 nightly and failed at the least ε in the 12-25 one. So it
turned when PR 9580 (ONEROUND, the admission floor) moved the least ε the gate runs from 1e-12
to 1.37e-12; no kernel line moved it. Pinned red at the least ε at main's reading, on GREEN's
`main-red-fourteen-nightly-rows-no-row-holds-at-977a256b55`.

## Fix

Read why the far pose's union reaches the floor at 1.37e-12 and not at 1e-12: whether the pair
is in band there by the pose's own sizes (then pin that refusal at the least ε, with its reason),
or the reader stops early (then mend it). Unpin.

## Reproduce

    CAD_TOLERANCE_EPS=1.37e-12 cargo test -p sweep --test all -- --exact \
      a_torus_wall_corner_against_its_cutting_plane::the_fat_one_face_ring_holds_its_corner_bars_at_its_vertex_in_every_pose

## Read 2026-12-26 (nothing run)

What does this `Floor` say? `CellFloor::Run` (`crates/topo/src/clearance.rs`) is
the part reading beside a shared cell, a bracket of the distance from a part (here
the rest of edge 37v1) to the other face. By its doc it is returned where neither
the part's piece nor the face's cell halves on the `f64` grid and the bracket is
still neither past the band nor within it. So by that contract the search ran out
of grid, not of a budget.

A hundred units out an `f64` step is 1.4e-14, about 1% of ε, so the last bracket
is likely a few such steps wide and holds the bound it is compared with. That
points to a distance landing on the bound at 1.37e-12, rather than an early stop.
Not traced: the bracket's two ends, and which bound it straddles. Printing both
ends at that return decides between the two answers under "Fix".

## 2026-12-29: red at its pin on other keys

On main `aae50539f22` at 1.37e-12 the same pose refuses `Floor { at: Run { of:
First, stranger: Rest(EdgeKey(20v5)) }, a: FaceKey(7v5), b: FaceKey(13v5) }`,
where the pin has faces `3v9` and `5v5`. Whether it is the same pair of the body
under new keys was not read. (EMBEDGATE)
