---
id: two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens
kind: issue
title: Two curved faces both stuck at a vertex where their section's curves meet are refused at the root (stuck together, no lens), before any split
status: dispatched
opened: 2026-12-20
priority: P1
cost: M
refs: [a-sphere-against-a-torus-read-by-two-curves-splits-to-the-depth-floor-with-no-separator-margin-undecided]
branch: embed/stuck-junction-trace
---


## Finding (2026-12-20, `embed/section-edge-point`, main `820041f762`)

Three of the four unions in
`sweep::all germ_sphere_torus_placements::a_ball_against_a_donut_carries_onto_the_torus_and_builds`,
asked through the gate's question over their one solid (depth 40,
65,536 pairs; scratch probe, f64, ε 1e-9), refuse at depth 0 to 2:

| union | refusal | splits |
|---|---|---|
| spline edge (donut ∪ moved ball) | `Uncertified { 5v7 (Sphere), 6v1 (Torus), Vertex 16v1, Departure }` | 0 |
| ball ∪ donut about (1,1,0) | `Uncertified { 2v3 (Torus), 5v1 (Sphere), Edge 4v3, Departure }` | 2 |
| donut ∪ ball | `Uncertified { 1v5 (Torus), 3v3 (Sphere), Edge 11v1, Departure }` | 1 |

**The site.** It is the same in all three: `injective.rs` `first_order`, the
stuck pair (`stuck_together`, ≈21852) with no lens (`lens` returns
`None`, the refusal after "Against a part unpresented at a vertex …").
The cells are the root windows, whole charts. Both faces are
`Err(Unpresented::Structural)` at the section's vertices:
- spline union: the sphere at `{9v1, 12v1, 16v1}`, the torus at `{16v1}`;
- the other two: both faces at `{6v1, 8v1}`.

These are the vertices where the sphere/torus section's curves meet (the
section is read by two curves). Logged with the scratch probe in
`~/.local/share/cad-work/p1-remeasure/probes-se.patch` (`P1STUCK`).

**What the refusal rests on.** `stuck_together`'s doc calls it a cost
guard that refuses only what exhaustion would, *provided each part's
locus is true*: every cell of the face near it is unpresented against
this partner. Here the loci are each face's `Structural` claim that no
cell holding the junction vertex is presented. Each face's corner there
lies between two section curves that meet at the vertex. If they meet at
a straight angle, which is the expected shape where one smooth section is
cut into two curves (not measured), that is the corner
`[topology.tiers]` "A side" reads from one edge against its curve
continued past the vertex. The curved presentation has no such reading
today (`present_curved_as`/`graph_read`; the ring in the parent row
fails the same way as `Local`, not `Structural`).

**Re-asked after the lap fix (2026-12-20, `embed/section-edge-point`, and
with the graph at the join, `embed/section-edge-graph-at-join`).** The
three unions read the same at depth 0 to 2. They refuse in `first_order`
before any presentation of a cell or any graph is read, so neither change
reaches them. The ring, whose refusal was a different exit, reads
`Embedded` with both.

**Not classified.** Whether the faces' corners at the junction vertices
are straight angles (two section curves meeting with one tangent) is not
measured. The repair depends on it. If they are, the corner is
`[topology.tiers]` "A side"'s straight angle, and the `Structural` loci
are too large where a curved face has no reading of a corner between two
curves. If they are not, what `stuck_together` should conclude without a
lens at such a corner is a question of its own. The next step is
measuring the two curves' tangents at 16v1, 6v1 and 8v1 on each face.

**A measuring lane is out (2026-12-22)** on the open question above: the corners' angles at the junction vertices, on each face. It builds no repair. (EMBED orchestrator)
