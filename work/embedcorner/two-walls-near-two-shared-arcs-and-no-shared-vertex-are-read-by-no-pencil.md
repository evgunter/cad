---
id: two-walls-near-two-shared-arcs-and-no-shared-vertex-are-read-by-no-pencil
kind: issue
title: Two quadric walls near two shared arcs and no shared vertex are read by no pencil: a cap just past a node is refused though its walls stand 11 eps apart
status: open
opened: 2026-12-24
priority: P1
---


## Finding

`sweep::all bisector_nodes::a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it`
is refused on the at-rest gate (`18e5621ec9`), in the case "A's cap,
δ = 1.483e-4, re-posed (A, B), ∪": `Uncertified`, `Departure`, `4v3` against
`9v3` across `15v3`. The direct pose builds. Refused the same with PRs 10363,
10402 and 10175 merged in.

Two unit rods square to each other. Their walls share two arcs, `15v3` and
`26v1`, that would cross at a node; A's cap cuts the node off, `δ` past it. So the
pair is near two shared arcs and no shared vertex. Both cells are presented, up to
their short edges `22v1` and `12v1`. The strip toward each arc does not part them,
and distance does not.

## The body is valid

The test sets `δ = √(2·1.1·K·ε)`. Between the arcs, the two walls stand
`(δ² − t²)/2` apart along the cut, `t` from the middle of it: 11ε at the widest,
6ε two thirds of the way out, and zero only on the arcs, which are shared. So the
gap is past the band where it is widest, and the refusal is a missing reading.
Worked by hand from the test's own `δ`; no other check of the body was made.

## The reading it lacks

On one wall the other's quadric is `μ·P₁·P₂ + R`, `P₁` and `P₂` the planes of the
two shared arcs, which is the pencil through both. The strip lies between the two
planes, so each has one sign there. `pencil` and `arc_pencil`
(`crates/topo/src/injective.rs`) read this only at a vertex the pair shares.

## Known limit: beside a node, where the cut is in the band

The reading (`strip_pencil`) asks that the walls' opening straight across the strip
at the cell's own place is past the band. Toward a node the opening goes to zero as
`s²/2r`, `s` the distance from the node and `r` the walls' radius. So a cell that
holds no node and stands within `√(2·K·ε·r)` of one is read by neither this nor the
node's own reading: 0.14 mm at `r = 1`, ε = 1e-9. A strip cut off nearer the node
than that is a lune in the band. Where the node is there, the cells beside it were
parted with it, in a larger cell that held it, or split as before.

## A cell just off the face, beside it

The walk reaches this pair past a cell of `4v3` that ends 1.95e-6 rad short of its
edge `22v1`, which `cell_region` reads `Undecided` by its ball and `Outside` by the
slab across its side (`embedgate/cell-region-on-the-rectangle`, `e1c31392bd`). The
slab alone does not free the body: the next cell holds the edge.
