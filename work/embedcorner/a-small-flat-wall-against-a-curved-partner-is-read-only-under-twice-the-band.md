---
id: a-small-flat-wall-against-a-curved-partner-is-read-only-under-twice-the-band
kind: issue
title: A small convex flat wall held whole, against a curved partner on one shared line edge, is read by no presentation once it is wider than twice the band
status: open
opened: 2026-12-24
priority: P3
---


## Finding

A plane face whose every edge lies in one cell is presented whole only
where it is no wider than twice the band across one of its edges
(`crates/topo/src/injective.rs`, `present_plane`'s `whole`). Against a
plane partner across one shared edge this no longer matters: the two are
parted at one face's vertices (`flat_walls_part`). That reading needs the
partner's separator to be affine, so a **curved** partner is outside it:
a cylinder, say, that a small flat wall meets along one ruling. The wall
is then `Local` in every cell down to the walk's depth floor. Past the floor the
walk now cuts on for a while, and told two flat faces of that shape apart after
130 to 300 splits; whether it tells a curved partner is not measured.

PR 10335 (closed for the reading above) covered it by presenting a convex
one-loop wall as the half-plane of its one shared edge, at any width.

No body is known to need it. Read off the code, not measured.

## If one turns up

- PR 10335's branch, `embedgate/convex-wall-half-plane`, holds the reading,
  its rows and its soundness argument.
- The vertex reading does not extend by itself: a curved partner's
  function over a hull is not bounded by its values at the vertices.
