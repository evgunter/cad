---
id: a-junction-left-undecided-reads-as-no-junction
kind: issue
title: The glue door's junction_of answers Unshown for undecided as for no junction, and a rim whose convexity alone is undecided is glued a tangency instead
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by reading, in the study for
`a-rims-crossings-with-a-larger-edge-circle-are-lost-where-the-small-rim-leans`.
**Read, not measured: no pose has been built.** P3: a drive does not certify past it
(below).

`crates/topo/src/boolean/mod.rs` `junction_of` returns `RimGlue::Unshown` both where a
rim is no junction and where a reading it rests on is undecided. `verify_distinct` then
goes on as with no junction. Its doc says so ("nothing here refuses"). It has a third
answer, `RimGlue::NoContact`, for two faces that are decided to share nothing of the rim,
which no undecided reading gives. There are three places where an undecided reading
becomes `Unshown`:

- the routing is an escalation (`!matches!(routing, Ok(Seam))`);
- `rim_wedge::touch` is an escalation (its `Err` arm);
- `rim_wedge::rim_edges_convex` answers `false`: it returns a `bool`, and its doc
  lists "one in band" beside "concave". An undecided `same_circle` is `false` too. It is
  asked only of two faces that share a length of the rim, not of two that share points of
  it alone.

`nested_rim` answers `false` for undecided too, and its readings ARE detached and
superseded. It is safe all the same: it is asked only where the tangency table is in
band, and both answers refuse. `true` is `RimOverlapArmUnbuilt`; `false` splices the
table's own log back, its escalation live, and returns that refusal. So a box whose
member reads `true` is refused or split, and never goes on.

## What catches it, and what does not

`route_rim` reads the routing and the departures again, and refuses an escalation of
either. It is reached only where the tangency table certifies a touch:

- **The table certifies, and only the convexity is undecided.** `route_rim` never asks
  it. `Seam` and `Opposite` are decided, so it answers `Ok`, and the pair is glued a
  **tangency** where a member of the box, its edges convex, mints a **junction**.
- **The table reads `Ruled`.** `verify_distinct` answers `NotTangent` before
  `route_rim`, whatever the junction left undecided.
- The table in band or not certifiable: it refuses. Nothing is lost.

## Why a drive does not certify past it

The undecided reading stays on the record of the leaf's own node, and the drive
reads that first. `drive.rs` `classify_replay` takes each node's escalation log, on
the value where the op built anyway, and its first entry splits the leaf or refuses
it as a sliver (`log_read`). `junction_of`'s readings reach that log: from
`decided_glue` down through `distinct` and `verify_distinct` to the routing, `touch`
and the edges' folds, nothing detaches or supersedes them. (`verify_distinct`
detaches the table and `nested_rim`, and neither is this: see above for the second.)

So it holds by the record alone. **A change that lets a reader here drop what its
attempts left undecided opens it**: then a box is glued without the junction its
member mints, and nothing says so. If one is made, `junction_of` and
`rim_edges_convex` have to answer "undecided" for themselves first. The searches of
PR 10267 (`k_stats::read_candidate`, `mark_search`) do not reach the glue door; they
keep an undecided candidate's record in any case.

Outside a drive, an `f64` build in band is glued one way or the other, its
escalation logged.

## Owed

`junction_of` says which `Unshown` it means, and an undecided one is an answer of its
own, so that the door's safety is in the door. A row at a box: two solids on one rim,
a rim edge of one with a wedge the box straddles between convex and smooth, and the
leaf splits.
