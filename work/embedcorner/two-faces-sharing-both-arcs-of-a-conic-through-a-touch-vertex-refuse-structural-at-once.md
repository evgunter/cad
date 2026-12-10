---
id: two-faces-sharing-both-arcs-of-a-conic-through-a-touch-vertex-refuse-structural-at-once
kind: issue
title: Two faces sharing both arcs of a conic between a touch vertex and a seam vertex (a plane touching a bore's rim, the far half) refuse Structural at once: no corner reads two shared walls
status: closed
opened: 2026-12-04
priority: P1
cost: M
branch: embedcorner/two-shared-arcs
closed: 2026-12-04
pr: 8195
---


## Finding

Found tracing the lens unit (`a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`)
through the census door (`embedcorner/lens-second-order-measure`, `TMP_LENS`).

A plane touching a bore's rim splits the tube. On the half away from the cap
(`bore_rim_halves`' half 0), the bore wall and the section plane share both arcs
of the section ellipse:
- one arc runs from the touch vertex `P` to the seam vertex `S′`;
- the other runs from `S′` back to `P`.

`P` is a vertex because the cap's segment touches the wall there alone.

A cell holding both `P` and `S′` near both arcs is unpresented `Structural` on
both faces (`Vertices([P, S′])`), so the pair refuses at once, after 6
discharges:
- `corner_of` (`injective.rs`) returns `None` when both walls are shared edges
  (`(true, true)` on `near_edges`);
- `corner_read`, asked of the pair near `P` alone, finds no reading, so
  `beside_curve` types the corner unread at any depth.

The two arcs continue one conic, smoothly (G1), at both ends. Reading::Conic
would read the curve through the vertex if a corner were made of them. 8097's
`lens` names a pair sharing two crease edges at a vertex only where the curves
lean apart, which these do not, so the refusal is typed `Departure` at an edge.

## Evidence

- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`:
  - 24 asks refuse `Uncertified { Edge(14v3 | 15v3 | 16v1 | 22v1 | 9v7), Departure }`
    after 6 discharges, on the arm's head and with the lens reading alike;
  - e.g. `1v9` (cylinder: `14v3` `6v3→8v3`, `21v1` `8v3→6v3`) against `10v1`
    (plane: both shared).
- `a_tied_vertex_is_kept_as_a_fact::a_solid_holding_a_tied_vertex_is_read_at_second_order`:
  half 0 is pinned refusing typed `Departure` at an edge for this row.

## What a fix needs

Two shared walls meeting at both ends, each a crease, continuing one conic: read
the conic through both vertices as one curve (the conic reading over the whole
conic, `through_of`'s centred span), the shared cell being both arcs.

## The touch vertex is two keys at one point

On these bodies the touch point is two vertices (`5v3`, `6v3`) at one point, so
every cell near it holds both. The readings that need exactly one shared vertex
(`one_shared_vertex` and `vertex_alone`) skip a pair near both:
- `first_order`'s plane through the one shared vertex;
- `tied_apart`;
- `graph_of` at a vertex shared alone;
- `corner_of`'s vertex-alone corner.

None was needed for the lens (PR 8188). A fix here should check those next.

## Closed (PR 8195)

Traced on `embedcorner/two-shared-arcs-measure` (`TMP_LENS`, `TMP_BOTH`).

Two shared walls now make a corner (`corner_of`'s `Corner::both`), read only
where `both_arcs` holds: the two are arcs of one conic, each continuing the
other through every common end (G1 at both joins where they meet at both),
and the face's loop runs round the conic one way over both (`one_way`). The
curve is read over the whole conic (`through_of`'s centred span), and its
zero lists both arcs and is not `past`, so the carrier arm reads it. Two
shared arcs meeting at one end (a seam vertex) are read the same way.

On the witnesses the shared-arc pairs no longer refuse; the bore wall and
the section, asked alone, are `Embedded` in every pose. The solids still
refuse, further on:
- 22 asks at the depth budget, on the cap and the bore wall at the touch
  vertex they share alone (filed P1
  `a-curve-read-through-a-vertex-shared-alone-is-not-read-at-its-tie`), and
  4 `Uncertified { Vertex, Departure }` on the same shape;
- 8 asks, the outer wall's ellipse, whose two arcs are one ellipse stated a
  quarter turn apart, which `one_conic` reads as two (filed P2
  `a-section-ellipse-split-at-the-seam-stores-its-arcs-a-quarter-turn-apart-and-no-corner-reads-them-as-one`).

The touch vertex is one key on every shared-arc pair measured (`7v3`, `6v3`):
the two keys at one point are the lens half's, which 8188 read. None of
`one_shared_vertex`, `vertex_alone`, `tied_apart` or `graph_of` is needed
for the shared-arc pairs, which share two edges and are read by the carrier
arm; the next pair, sharing `P` alone, is the filed P1.
