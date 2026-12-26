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
