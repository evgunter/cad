---
id: main-red-the-tie-bar-turned-is-refused-at-a-departure-on-its-torus-wall
kind: issue
title: Main red (slow set, default ε): sweep the_tie_bar_turned_is_embedded reads Refused(Uncertified { Departure }) at c92f4d1355 where the row asserts Embedded
status: closed
opened: 2026-12-12
closed: 2026-12-24
priority: P2
cost: M
---



## Finding

Measured 2026-12-12 by EMBED's `embed/wedge-clears` lane on main
`c92f4d1355` alone, in the gate profile (dev, opt-level 1), default ε,
slow set included. Row:
`sweep::all a_torus_wall_corner_against_its_cutting_plane::the_tie_bar_turned_is_embedded`
(`crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs:341`).

    the tie bar's T ∪ P turned about a generic axis:
    Refused(Uncertified { a: FaceKey(1v9), b: FaceKey(3v1), shared: Edge(EdgeKey(6v7)), arm: Departure })

The row asserts `Embedded`. `embed/wedge-clears` merged with that main
reads the identical refusal, so the red is main's.

**A possible repair, untested here.** The torus-carrier unit (PR 8652)
reports the tie bars passing on its head.

Not traced; not bisected.

## Closed (2026-12-24, tracker clean-up): fixed

The same red as `main-red-the-tie-bar-turned-refuses-departure-across-its-torus-wall-edge`: PR 9115 fixed it (`run_params` reads the share of an affine coordinate line off the span).
