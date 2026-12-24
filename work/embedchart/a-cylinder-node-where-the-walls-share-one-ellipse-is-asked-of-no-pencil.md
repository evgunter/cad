---
id: a-cylinder-node-where-the-walls-share-one-ellipse-is-asked-of-no-pencil
kind: issue
title: A cylinder node where the two walls share only one ellipse was asked of no pencil: the closed lens row covers two shared arcs only
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P1
pr: 9903
cost: M
branch: embedgate/cylinder-node
---


## Finding

`a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order` (closed,
PR 8236) covers a node where the two walls share **both** ellipses.
`injective::lens` asks for exactly two shared crease edges at the vertex,
so a node where the walls share **one** was never asked of the pencil.

The shape: two equal cylinders with meeting axes, one of them ended by a
plane face through both nodes. The plane cuts each wall before its second
ellipse. The walls share the first ellipse, and each one's other edge at the
node is its own: a rim circle on one, a ruling on the other. They still
touch at the node to first order, so no first-order separator parts the
cells that hold it.

## Measured (main `a706d710cda`, `f64`, default ε)

Two unit rods crossing at right angles, one with a foot on a plate or cut
out as a square mouth, against the other whole or halved, in all four
operations. Six solids of four operations refused
`Uncertified { Departure }` at the shared ellipse, each after about 15 s at
the walk's depth floor: `y ∖ x` for the foot (two solids whole, one halved)
and `x ∩ y` for the mouth (two whole, one halved). The bodies are valid.
Main passes the operations and `embedgate/gate` refuses them at rest, so
this blocks the gate's landing.

Tier 3 keeps one tie at each node, between the rim circle and the ruling.

## Built (`embedgate/cylinder-node`)

`injective::arc_pencil`. The pencil's second plane is no edge's, so it is
read off the carriers: the quotient of what is left of the two quadrics by
the shared arc's plane. It is a choice, and the residual is decided within
the band for whatever it is, as PR 8236 decides it. Its sign over the cell is
read over the corner's quadrant (`present_quadrant`), which holds the face's
own edge as it bends.

That the walls' curvatures are apart is tier 3's fact, its tie between the
two walls' own edges at the node (`crates/topo/README.md`, "Whose tangency is it?"; PR 9753). Where tier 3
holds none the pair refuses `SecondOrder` at the node. It refuses the same
way, at once, where no smaller cell could be read. So a node a seam or a split
runs through refuses, its walls' own edges on different rays, until tier 3
keeps the faces' own fact (`embedcorner/tier-3-keeps-no-tie-at-a-lens-node`).

The six solids now read `Embedded`, each in 0 to 1 s.

## Not this row

Two operations of the same grid still refuse plane against plane at the
node (`foot ∖ half rod`, `mouth ∪ half rod`). In the first, both faces run
straight through the node along one line:
`embedcorner/two-plane-faces-at-a-vertex-alone-a-corner-sector-against-a-side-through-it-are-parted-by-no-separator`
is the nearest row, and `embedgate/pinned-two-face-pair` may read it.

A corner whose curved own edge leaves within about `atan(1/16)` (3.6°) of
the second ellipse is refused at the node, at once: the quadrant it is read
over leans past the ellipse. Pinned by
`a_corner_close_to_the_second_ellipse_is_parted_once_its_quadrant_is_signed`.
No measured body stands there.

## Closed (2026-12-24, tracker clean-up): fixed

PR 9903 added the reading: `arc_pencil` (`crates/topo/src/injective.rs`) asks the pencil of a node where the two walls share one ellipse. The other things that the body above mentions are on their own rows.
