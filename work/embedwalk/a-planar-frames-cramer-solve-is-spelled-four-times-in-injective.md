---
id: a-planar-frames-cramer-solve-is-spelled-four-times-in-injective
kind: issue
title: The 2-D frame solve (Cramer in a chart frame o + x·a + y·b) is spelled four times in injective.rs, and the unit lean beside a dot with a unit, with no shared home
status: closed
opened: 2026-12-10
closed: 2026-12-24
priority: P4
cost: E
---


## Finding

From PR 8910's review (2026-12-10). `crates/topo/src/injective.rs`
solves a chart point into an affine frame `o + x·a + y·b` by Cramer's
rule in four places, each its own spelling:

- `present_plane`'s `coords` closure (near `segment`, ~6906);
- `present_plane`'s strip-end `corner` closure (~7096), with the solve
  inlined;
- `quadrant`'s `lin` (~12838);
- `clip_to_cell`'s own-frame clip (~3774).

Beside them, `present_plane`'s `lean` (`(n·w)/|n|`, ~6914) and
`clip_to_cell`'s `dot(·, e)` against a unit made of `a / |a|` read the
same projection two ways.

## What a fix needs

A small frame type in `injective.rs` (origin, two axes, `coords`,
`lean`) that the four sites call. This is a pure refactor: no reading
changes, and the existing pins hold it.

## Closed (2026-12-24, tracker clean-up): merged into `a-plane-cells-projection-on-an-edge-is-spelled-three-times-in-present-plane`

Both ask for one planar frame type in `injective.rs` that `present_plane` and its neighbours
read, and one change would do both. The survivor carries the four sites.
