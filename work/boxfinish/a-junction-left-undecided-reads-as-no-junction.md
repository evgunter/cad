---
id: a-junction-left-undecided-reads-as-no-junction
kind: issue
title: The glue door's junction_of answers None for undecided as for no junction, and a rim whose convexity alone is undecided is glued a tangency instead
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by reading, in the study for
`a-rims-crossings-with-a-larger-edge-circle-are-lost-where-the-small-rim-leans`.
**Read, not measured: no pose has been built.** P1 until it is shown harmless.

`crates/topo/src/boolean/mod.rs` `junction_of` returns `None` both where a rim is no
junction and where a reading it rests on is undecided. `verify_distinct` then goes
on as with no junction. Its doc says so ("nothing here refuses"). There are three
places where an undecided reading becomes that `None`:

- the routing is an escalation (`!matches!(routing, Ok(Seam))`);
- `rim_wedge::touch` is an escalation (`let Ok((Opposite, touch)) = .. else`);
- `rim_wedge::rim_edges_convex` answers `false`: it returns a `bool`, and its doc
  lists "one in band" beside "concave". An undecided `same_circle` is `false` too.

`nested_rim` does the same with `false`, but only renames a refusal.

## What catches it, and what does not

`route_rim` reads the routing and the departures again, and refuses an escalation of
either. It is reached only where the tangency table certifies a touch:

- **The table certifies, and only the convexity is undecided.** `route_rim` never asks
  it. `Seam` and `Opposite` are decided, so it answers `Ok`, and the pair is glued a
  **tangency** where a member of the box, its edges convex, mints a **junction**.
- **The table reads `Ruled`.** `verify_distinct` answers `NotTangent` before
  `route_rim`, whatever the junction left undecided.
- The table in band or not certifiable: it refuses. Nothing is lost.

## What may make it harmless

`junction_of`'s readings are not detached, so an undecided verdict stays on the
node's record. A leaf whose record parts from its witness's may be refused or split
for that alone (the ATTEMPTS row
`a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node`
is about that parting). If so nothing passes in silence today, but only by the
record, and a cure there that drops kept readings would open this. Not checked.

## Owed

A pose at a box, or a proof that the record always catches it: two solids on one rim,
one of them with a rim edge whose wedge a box straddles between convex and smooth.
Then `junction_of` says which `None` it means, and an undecided one escalates or is
the question that splits the box.
