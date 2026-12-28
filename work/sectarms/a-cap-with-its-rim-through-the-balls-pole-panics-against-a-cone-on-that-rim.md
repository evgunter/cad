---
id: a-cap-with-its-rim-through-the-balls-pole-panics-against-a-cone-on-that-rim
kind: issue
title: A cap whose rim runs through the ball's pole panics against a cone on that rim (site_walks, a null edge)
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P0
---

Found by the review probe of PR 10944, on main without that PR.

## What

The unit ball about the origin is poled along (0.48, 0.6, 0.64), and the
cap is its part above `y` = 0.6, so the cap's rim runs through the pole.
The cone about `y` stands on that rim: base radius 0.8 at 0.6, apex at 1.4.
These three panic, at ε 1e-6, 1e-9 and 1.37e-12:

- cone ∪ cap, cap ∖ cone, cap ∩ cone.

The other three orders build, and so do all six poled on `x`, `y` or `z`
(0.544542727, 0.008377580 and 0.427256601), once PR 10944 has landed.

    internal error: entered unreachable code: site_walks walks only a loop
    no null edge holds open (held_open): the edge of half-edge 1v11 is null
    scaffolding with no carrier yet, so it has no chart image

## Where

`crates/topo/src/pcurves/site.rs`, `site_rows`, called from
`boolean::join::bool_connect`. The walk of a cycle reaches a joint at the
sphere's pole, and `pcurves::decision::singular_turn` asks for a half
other than the cycle's own. That half is on a null edge. `held_open` was
asked of the cycles walked, and not of that one. Read off a backtrace, not
traced further.

## Done when

The three build with the volumes above, or refuse typed.

## Closed

Main stopped panicking with f62e6917e08 (a null edge adds no arc to a site
mint's reach), and refused `SectionLoopUndecided`. PR 10944 reads that
chord, and all six orders build at every pole and at the three ε
(`a_cap_and_a_cone_on_its_rim_keep_the_circle_they_cross_in`,
`crates/sweep/tests/a_body_cut_in_two_unites_again.rs`).
