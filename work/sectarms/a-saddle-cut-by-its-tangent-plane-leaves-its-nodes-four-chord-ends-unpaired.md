---
id: a-saddle-cut-by-its-tangent-plane-leaves-its-nodes-four-chord-ends-unpaired
kind: issue
title: A saddle cut by its tangent plane refuses UnpairedLooseEnds: its four node arcs have no germ at the node, which the node pass mints for two cylinder walls only
status: open
opened: 2026-11-23
---


Found by the `sectarms/one-image-function` lane, which moved this run's
stop here.

## What

The saddle block `−2 ≤ y ≤ x·z` cut by the half-space `y ≥ 0`
(`crates/sweep/tests/a_saddle_cut_by_its_tangent_plane.rs`,
`a_saddle_cut_by_its_tangent_plane_refuses_at_its_node_under_every_op`):
the pair is a spline × plane section with a node at the origin, and the
join carries its four arcs to the node. Until the wall's image of a
carrier was built on the carrier's own knots, every op refused at the
at-rest certificate of the plane's chord along the side wall `x = −1`
(`SsiLimb::ImageMiss`), before any chord to the node was read.

Those chords now certify, the node arcs' among them, and every op, either
way round, refuses in the join:
`BooleanError::Join(JoinError::UnpairedLooseEnds { count: 4 })`
(`topo::boolean::join`).

## Cause (read 2026-12-06, on PR 7537's branch)

The four unpaired ends are not at the node. They are the node arcs'
other ends, on the block's side walls.

Read at the refusal in `bool_connect`, for each of the six ops: six
pair records, twelve germs; four segments joined (the plane's chords
along the side walls), eight germs used. The four germs left are each
on the saddle wall's face against the plane, pointing `±x` and `±z`
into the block toward the node, each on its own carried component
(`Component(0)` to `Component(3)`): one per node arc, at the site where
the arc meets a side wall.

A segment joins two germs. A node arc has one: no germ is minted at the
node. `boolean::node::mint_nodes` is the pass that mints a node and its
germs "from the arc ends the value lists there, one per end", and it
reads only the face pairs of two cylinder walls
(`glue::overlapping_pairs(WALL_PAIRS, …, node::is_wall, …)` in
`boolean/mod.rs`; `is_wall` is `Surface::Cylinder`). The saddle's node
is a spline wall's with a plane, which that pass never visits, so the
section value lists the node and its four arc ends and nothing mints
them.

## Done when

The saddle cut by its tangent plane builds at its closed forms (the
block `8`, its part above the plane `1/2`), which
`work/splice/a-saddle-cut-by-its-tangent-plane-builds-at-its-closed-form.md`
asks for, or refuses at a typed stop past the pairing. The node pass
reads a spline wall's node with a plane (a ring vertex in each face at
the node, a germ per arc end), or the join refuses such a pair typed as
a node it does not build (`BooleanError::NodeUnbuilt`) before it counts
loose ends.
