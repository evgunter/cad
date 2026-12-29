---
id: a-drilled-ball-less-a-turned-post-panics-on-an-unnamed-operand-edge
kind: issue
title: A ball drilled along its poles, less a post turned about its own axis, panics: an operand edge classified at a result vertex is not named
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P0
cost: M
---

## What a user meets

A ball of radius 0.7 at the origin, its poles on z, drilled through along z with
radius 0.5. Subtract a post of 1 × 1 along y, from y = -0.6 to 0.6, turned 30°
about y. The document panics:

> internal error: entered unreachable code: operand edge … of A, classified at
> result vertex …, is not named

(`senses_at`, `crates/editor-core/src/names/emit_topo.rs`). Measured on main
`08169ab583`, at the default ε. Scenes: `review-probes/names-12230/zn_least.py` at `073b33a4045` on `doors/lists-keep-their-entries-review`.

- The same with the rod joined on instead of drilled out, then the post joined,
  cut or intersected, and with the post as the first operand.
- It needs the ball and the rod together first, and the rod along the ball's
  poles. With the poles on y it builds.
- The post at 5, 15, 30, 45, 60 and 75° panics, and at 0° builds.
- It does not turn on the rod's radius (0.3, 0.4, 0.5) or length, the ball's
  seam (0, 30, 90°), or the post's width (0.8 to 1.1; at 0.6 it builds). A post
  0.1 off centre panics, and one 0.2 off builds.
- Without the rod it builds, and so does the rod with the post alone.
- As one union of three, the orders ball, rod, post and rod, post, ball panic,
  the two that begin with post, ball build, and rod, ball, post and post, rod,
  ball refuse with "a closed curve that crosses no edge".

`a-block-cut-by-a-bolt-assembled-on-its-plate-panics-or-refuses-its-names`,
closed, had the same words and another shape.

## Why

The post's ends meet the ball's face in circles that cross no edge, so the
Boolean cuts that face along a meridian and runs again on the cut ball. The
meridian ends on the hole's two rims and splits each in two. The post crosses the
new halves, and the rows that say on which side of the post an operand's edge
lies kept the halves' keys, where they are to name the ball's own rim. The
naming code asked the drilled ball's names for an edge that it doesn't have.

## Done when

The cut builds in both orders with its volume, turned and unturned, and every
edge of the drilled ball has a name or isn't there.

## Closed

A row on a half is read back to the rim that the cut split
(`crates/topo/src/boolean/ops.rs`, `name_the_inputs_edges`), and so are the rows
of the other two lists that name an operand's edges.

At 5, 30, 45 and 60° it builds in both orders, cut, joined and met, and so do the
unions of three that panicked. Rows:
`a_post_across_a_balls_rims_is_classed_on_the_rims` (`crates/sweep/tests`) and
`a_post_across_a_balls_rims_names_in_every_order` (`crates/editor-core/tests`).

What still refuses, as before: the union that takes the rod and the post first
("a closed curve that crosses no edge"), and at 0°, where the post is as wide as the
hole and touches it, the post less the drilled ball and the two met. There the post's sides
touch the rims, which is
`work/oneround/a-valid-solid-with-an-exactly-tangent-junction-on-a-sphere-is-neither-built-nor-imported.md`
or near it.
