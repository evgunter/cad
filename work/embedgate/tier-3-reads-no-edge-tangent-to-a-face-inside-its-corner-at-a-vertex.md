---
id: tier-3-reads-no-edge-tangent-to-a-face-inside-its-corner-at-a-vertex
kind: issue
title: Tier 3 reads no edge tangent to a face inside the face's corner at a vertex, so the body's tangency DESIGN lists keeps no fact
status: open
opened: 2026-12-22
priority: P1
cost: M
branch: embedgate/edge-in-a-corner
---


## Finding

DESIGN `[topology.tiers]` says that where two cells leave a vertex along a common tangent direction (the body's tangency), "tier 3 reads the side one order down: the body is legal there only where that reading decides it (the tangency is jet-determinate), and the side is kept as a fact ... of the vertex (a **tied vertex**)". Among those tangencies it lists "**an edge and a face at a vertex:** the edge leaves along a ray in the face's tangent plane, inside its corner".

Tier 3 reads only the case where the ray is one of the face's edges (two edges along one ray). `crates/topo/src/tied_vertex.rs:53` (on `embedgate/gate`) says: "a ray one side leaves along inside another face's corner rather than along its edge: a face tangent at the vertex to another's edge is not a pair of sides, and no row reaches it." So such a tangency keeps no fact, and a body whose edge there is jet-indeterminate is not refused by tier 3.

Witness: the blade body, `crates/step-import/tests/an_edge_back_within_the_band_of_a_face_it_left.rs` on `embedgate/pinned-two-face-pair`. A quartic edge leaves the origin tangent to the floor face's interior. Tier 3 keeps no tie there, which the implementer checked.

## Why it matters

The at-rest gate's order-two reading of an edge tangent to a separator at a shared vertex (`[ev]` PR 9753) is held to tier 3's tie where two edges leave along one ray. For the edge-in-a-corner case it stands on its signs and depth alone until this row lands ("Where tier 3 holds no fact, the two readings are the only ones"). Once tier 3 keeps the fact, the gate's reading is held to it as to a tie. Meanwhile a blade that is jet-indeterminate only at the vertex, and clear of the band elsewhere, is refused by neither tier 3 nor the gate.

## Fix

Tier 3 reads an edge tangent to a face inside the face's corner at a vertex: it decides the edge's bend off the face's tangent plane at the edge's reach, past the band, and keeps it as a vertex fact; a jet-indeterminate one refuses. Check whether one row also covers DESIGN's fourth kind ("two faces at a vertex", the unread sector, `ff72690c3de`).

## Raised to P1 (2026-12-22)

A no-tie edge lying within 0.0001 ε of a face for 3 m from the shared vertex is certified by a prototype of the gate's order-two reading, and nothing else refuses it (the implementer's flat-hugger probe on `embedgate/pinned-two-face-pair`). With a tie present, tier 3 refuses the same hug (`TiedVertexUnread`). Fork 3 (`[ev]` PR 9753) makes the gate refuse such a pair, naming the vertex, until this row lands, and then hold the reading to the fact kept here. The reading is the tie's (`read_tie`'s two bounds at the edge's reach), with the second edge's curvature replaced by the face's normal curvature along the ray. DESIGN's fourth kind of body's tangency, two faces at a vertex (the unread sector), fails closed by the same rule.

## Fixed (2026-12-22, `embedgate/edge-in-a-corner`)

`crates/topo/src/edge_in_corner.rs`, run after the tied vertices, reads each edge leaving a vertex against each face with a corner there that the edge does not bound. It keeps an `EdgeAlongFace` (`Tier3Facts::edges_along`) where the bend is decided, and refuses `EdgeAlongFaceUnread { vertex, edge, face, cause }` where it is not. The fact holds the edge, the face and the side, no arm and no run, as Ev approved on `[ev]` PR 9070.

- **Whether the edge is tangent** is the sine of its ray off the face's tangent plane, at the edge's own extent. A corner's short side does not shorten that lever: levered there, an edge at 5° beside a side a few ε long read as tangent.
- **Its bend** is the edge's curvature toward the face's normal less the face's section along the ray, as a sagitta at the shortest of the edge's extent and the corner's two sides', from below and from above.
- **An edge lying on the face** over its span is a coincidence, not a tangency: nothing is kept and nothing refused, and the gate reads its record.

Rows: both signs kept, the hug refused at zero and in band (`edge_in_corner::rows`, both scalars); the flat hugger at `1e-4` ε and 0.3 ε over 3 m refused as an imported body, the quartic blade kept, and the blade `z = x⁴/100`, whose bend at the vertex is zero, refused (`crates/step-import/tests/a_blade_over_a_floor.rs`). The blade's curvature at the vertex is `1.8 + 2·dip/9`, not zero, so tier 3 decides it; its dip 3 m on is the embedding question's.

**Bodies that change verdict** (topo and sweep suites): the tongues hung half a band over their floor (`near_run_bodies`) and the tongue dipped half a band through it (`tongue_rows`). Each was already refused by the embedding question. Their closing edges never leave the band of a face, so tier 3 now refuses them first; the rows ask the question on the facts tier 3 kept.

**Not read, each left to the gate to refuse for want of a fact:** a face with no normal at the vertex, a spline face (no certified bend), a corner whose own two sides' order was refused, and an edge of another vertex on the same point.

**A wrong-way bend is not reported as a finding**, which PR 9070 also approved. Whether the edge's material wedge faces the other face the wrong way says the two cross only where nothing lies between them at the vertex, and a thin sheet between is a valid body. It is kept on the older row `a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`.

**Still open here:** the gate's reading held to the fact, wired by whichever of this and `embedgate/pinned-two-face-pair` lands second. DESIGN's fourth kind, two faces at a vertex, is read at its rims alone: where two corners overlap, an edge of one runs inside the other's corner or along its rim, so an undecided rim refuses (here or as a tie). The directions of the sector between the rims are not read (`two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact`).
