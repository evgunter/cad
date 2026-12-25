---
id: a-slanted-split-of-one-collar-through-its-seam-refuses-its-crossing-names
kind: issue
title: A slanted split of a full-turn cylinder refuses as a kernel bug: a crossing vertex does not hold exactly one piece of the edge it crosses
status: open
priority: P1
cost: E
opened: 2026-12-24
---

## Witness

Found by the review probes of PR 10527, on main and on that branch alike. A
full revolve of radius 1 and height 2, its seam at the angle 0, 90 or 180,
split by the plane through the middle of its axis that leans 45° to it
(scenes `one_0`, `one_90` and `one_180` of `s2.py` on
`borders/ring-through-a-wall-review`):

> name emission found a kernel bug: a split's crossing vertex does not hold
> exactly one piece of the edge it crosses

The split itself is sound, and nobody can get either half. Raised by
`crossing_sense` in `crates/editor-core/src/names/emit_topo.rs`. Not traced:
which vertex, and whether it holds no piece or two. Two such collars
stacked, split on a slant through their joint, build and are named on the
branch. Eight of those poses were refused there for a while, because a join
in one half killed a crossing whose copy lived on in the other
(`SplitNaming::killed_crossings`), which is the nearest cause to look at.

