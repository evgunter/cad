---
id: link-lowest-on-a-coincident-inactive-tie-can-lend-its-tangent
kind: issue
title: Link::lowest_on: a tie between two pieces that are not nearest, coinciding with the least, can lend the least its tangent
status: open
opened: 2026-12-09
priority: P3
cost: M
---


Found by the ATREST lane on `atrest/link-lowest-on-tie-tangent` (the
fix for `link-lowest-on-freezes-its-candidates-so-a-dual-sensitivity-through-a-tie-drops-a-term`).
Argued from the code; no row reproduces it.

## What

In `topo::Link::lowest_on` (`crates/topo/src/link.rs`, the candidate
loop after `tie_points`), every tie candidate keeps its root's tangent,
and a stationary candidate takes the tangent of the first tie it is
joined with. A tie is the locus where two pieces stand equally far
apart, but the tie candidate does not know whether those two pieces are
the nearest ones at that point. Suppose a tie between two farther
pieces lands on the same point as the least, which is itself the
active pair's tie or a smooth stationary point. Its value is the same,
because the reading takes the nearest piece there. Its tangent,
though, is the wrong locus's. `Dual::min` keeps `self` on equal
values, and the graft takes the first joined tie, so in that case the
order of the candidates decides the derivative.

That takes two independent coincidences (an inactive pair's tie on the
least), so it is non-generic, but CAD parts are symmetric. For
comparison, the stationary-meets-tie case the fix handles came up in
both the topo row and the production row.

## What closing it takes

A row with such a coincidence: for example, a block's corner with a
segment whose least is the `x = z` tie at a point where a farther pair
also ties. Then either a tie that checks its pair is the nearest
there, through the band's door, or the tangent forfeited where two
joined ties disagree (ERROR-DESIGN E9).
