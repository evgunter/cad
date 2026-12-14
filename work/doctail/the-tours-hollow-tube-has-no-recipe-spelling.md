---
id: the-tours-hollow-tube-has-no-recipe-spelling
kind: issue
title: The tour's hollow tube is built only through the sweep door: no scene authors Node::HollowTube
status: closed
opened: 2026-12-10
priority: P1
cost: M
closed: 2026-12-11
pr: 8978
branch: doctail/tour-hollow-tube
---


`Node::HollowTube` (`crates/editor-core/src/node.rs:1704`, schema v17,
2026-08-30) is authored by no document the tour builds. A search of
`demos/tour/src` and `demos/wild` for `HollowTube` finds nothing.

Its sibling is in the tour: the teapot's handle is a `Node::Tube`
(`demos/tour/src/teapot.rs:991`). The hollow shape is in the tour too,
but only through the sweep door: `tubewall`
(`demos/tour/src/tubewall.rs`, `hollow` at `:108`) calls
`pncad::sweep::tube_along_arc_hollow`, the windowed elbow and the
full-period torus. So a reader sees the recipe spelling of a solid
tube and never the recipe spelling of a hollow one.

`tube` and `tubewall` are the sweep door's own stops ("the tube door
made visible"), so they are not wrong to call it.

**What would close it.** In order of preference:

1. A document scene that today builds a hollow tube by hand (a tube
   minus a tube, or a revolved annulus) authors `Node::HollowTube`
   where that is simpler.
2. Failing that, `tubewall` gains a recipe twin of one of its bodies,
   the elbow or the torus, held equal to the sweep door's body face
   for face, the way `tubewall` already holds the hollow door's outer
   walls equal to the solid door's.
3. Failing that, a new montage stop.

## Closed (2026-12-11, PR 8978)

Option 2: `tubewall`'s windowed hollow elbow gains a recipe twin,
`tubewall::recipe_elbow`, one placed `Node::HollowTube` held equal to
the sweep door's body (census, stored bits, triangle counts per face
class, corners, V and A to the bit). Option 1 was declined: the only
document scene with a hand-built hollow tube is `ring`, whose subject
is the profile door's holed revolve. The prelude's `TubeWindow`
awkwardness is filed as
`work/pydoor/the-preludes-tube-window-is-not-the-tube-nodes.md`.
