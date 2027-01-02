---
id: a-ties-edges-are-chorded-alike-from-its-contact-records
kind: issue
title: the two edges of a tie are chorded independently, so a face holding both reads its sides from where two chains fall
status: open
opened: 2026-12-10
priority: P1
cost: H
refs: [8836, tessellate-takes-the-finished-body]
---


Filed by the TESSLIE orchestrator (2026-12-10) from the two designers' weighing of `two-coincident-edges-between-one-vertex-pair-mesh-non-manifold`; decision (3) of the `[ev]` PR 8836, parked on Ev's answer.

A *tie* is where a body touches itself through distinct entities, on a contact record. Once the chord pass stops chording two edges between one vertex pair to one segment (`tesslie/tie-ids`), each edge of a tie is still chorded on its own: its own count and its own points. A face holding both edges (a ring or slit of zero area) must give each triangle the ids of the edge on its own side. Where the two chains are bitwise one, the planar lane's directed-sector rule (`planar::Pinches`, which `trimmed` also calls) decides it from incidence. Where they differ, by distinct carriers up to ε apart or by different counts, the side is read from where two chains fall. That is the likely mechanism behind the curved ring's `MismatchedWinding` before the split stopped building it. One designer gives the other cause: two polygons inscribed in one arc cross between their points. Neither was traced.

Owed:
- Chord the edges of one tie alike, reading the tie from the body's edge–edge contact records, never from a shared carrier or vertex pair. A circle cut at two vertices is two arcs on one carrier between one vertex pair, and is no tie.
- It needs `tessellate-takes-the-finished-body`, since the records live on the finished body.
- Open detail, to settle by measurement: one shared set of positions, or one shared schedule with each edge keeping its own positions.

Not reachable on main as filed: the straight keel ring's chains coincide bitwise, and the curved ring is refused at its tie (`TieRefused::CurveAlike`). It becomes owed when HELDRECORDS lifts that refusal (`work/heldrecords/the-splits-curved-slit-records-are-pinned-nowhere-while-tier-3-refuses-the-tie.md` and its neighbours), and should land before or with the lift. Band P2 until then; re-band P1 if the lift is dispatched first.

## Ratified (2026-12-10)

Ev on PR 8836: "i think this is good!" `[mesh.ties]` is in `crates/mesh/README.md`, and this row is open.

## What this row retires (2026-12-12, PR 9046 review)

PR 9046 reads a tie from where its two chains fall, as an interim, because `tessellate` takes `&Body`, which holds no records. `tessellate::tie_chains_apart` reads `Eps::dominates` on the body's chord-point gaps after the census refuses, to choose between a typed refusal, `TessellateError::TieChainsApart` (pncad-py tag `tie_chains_apart`), and a panic. `[mesh.ties]` rules out reading the tie from where the chains fall. Once this row chords a tie's edges alike from its contact records, a tie's chains are one by construction, so the variant, its tag and the ε read retire with it.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.

## Reachable on straight edges (SECTARMS, 2026-12-26)

A block less a loft that reaches the block's face from inside along an edge
now builds, and its tie is a slit between the two spline walls' edges, whose
chains differ. The block `x` −3 to 1.4, `y` ±3, `z` −1 to 3, less the
degree-1 frustum of half-widths 1 and 1.4 at `z` 0 and 1: the body holds its
closed-form volume and passes the finish, and `mesh::tessellate` refuses it
with `TrimLoopOrientation` on the block's face. Less the degree-2 loft of
half-widths 1, 1.1 and 1.4 at `z` 0, 1 and 2 (the block to `z = 4`), it
refuses with `Triangulation`. Both at a chord tolerance of 0.01. Less the
belly of half-widths 1, 1.4 and 1 it meshes, and that is an accident of its
pose: turned by 0.7 rad with its block it refuses `Triangulation`, and so do
uneven bellies (half-widths 0.9 and 1.3, and of four stations). Whether the
planar lane should read such a ring's orientation at all is this row's too:
the ring encloses nothing, and what it reads there is the two chains' rounding.

P1 from here: `[mesh.ties]` marks this *Not yet*, and an everyday cut now
reaches it. The volumes and both refusals are pinned in
`crates/sweep/tests/a_spline_edge_lying_in_a_face.rs`
(`a_block_less_a_loft_that_reaches_its_face`), which asks for a closed mesh
once these mesh.

## Two pockets and a corner cut off (BORDERS, 2026-12-29)

Straight edges on planes reach it too. The block [0, 4] × [0, 4] × [0, 3], less two
pockets on the square with corners (2, 0), (4, 2), (2, 4), (0, 2), from z = 1 to 3
and from 0.5 to 1, less a box over one corner of the plan that ends above the
pocket's foot. As three tools of one `Subtract`, three of the six orders refuse to
mesh (`Triangulation`) and three mesh. Main at `1e0d0553fc` and PR 12237 have the
same three, whether the scene is turned or not. The volume is the same in all six
by the review of that PR, which found the scene.

**The cause, read off the refused face.** In each refusal it is a plane wall of the
block, whose outline runs down a pocket's corner line and back up it to the box's
corner: (2, 0, 3), (2, 0, 1), (2, 0, 1.2), (0, 0, 1.2) and on. The vertex at 1.2 rests
on the inside of the edge from 3 to 1, as a vertex–edge record says, and the edge's
chord does not stop there. So a constraint runs past a point that lies on it but for
rounding. Where the point rounds to the wrong side, the chord that leaves it crosses
the long one, and `try_add_constraint` (`crates/mesh/src/planar.rs`) refuses. That
last step is by reading.

**It is luck which body meets it.** The kernel scenes of the review, at a chord
tolerance of 0.05, each solid turned and moved:

| | main | PR 12237 |
|---|---|---|
| two pockets and a box, 1 order | meshes | refuses |
| pockets at two walls and a box, 4 orders | mesh | refuse |
| the same, 2 other orders | mesh | mesh |
| pockets that overlap, and a box, 2 orders | refuse | mesh |
| the same, a third order | refuses | refuses |

The refused face has the same outline on both sides, on edges that the PR does not
join in the pockets at two walls. What differs is the order of the keys. PR 12180
changes none of these.

## Done of this row (PR 12237): a corner on a straight edge

`crates/mesh/src/rests.rs` lays each vertex that a vertex–edge record rests on a
straight edge on that edge's chords, at the vertex's own position to the bit. The
two sides of the slit then fall on one another, and the lane reads them from
incidence. All of the scenes above mesh, in every order. Of 24 slits read in 12
poses, 9 mesh on main and 24 with it.

**Left:** the two edges of an edge–edge record chorded alike (the spline slits
above), and a vertex that rests on a curved edge. There the chord takes a point at
the corner's foot where the lens reads it (`crate::lens`), a rounding off the corner,
and on a rim a point moves the run's division.
