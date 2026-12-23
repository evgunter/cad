---
id: a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair
kind: issue
title: A tie whose curvatures agree at the vertex (parting past second order) refuses HigherOrder at tier 3 with no reading of it, and an edge leaving a vertex tangent into another face's corner is no tied pair
status: open
opened: 2026-12-03
priority: P2
cost: M
---

## What

Found by `embedcorner/tied-vertex` (PR 8097) and re-shaped by its fix
pass (the dual review's M-1/m-2 and MINOR-2/3/4).

- **A higher-order tie refuses, unread.** `tied_vertex::read_tie`
  decides a tie by the size of its parting square to the ray, as a
  sagitta at the shorter side's extent from below and from above. Where
  it reads Zero at both, the two curve alike at second order, and tier
  3 refuses `TiedVertexUnread { cause: TieRefused::HigherOrder }`. The
  one exception is two straight edges, the census's collinear overlap
  (`census::ee_collinear_lane`). A pair that parts past second order (an
  ellipse at the end of its major axis against its osculating circle,
  `tied_vertex::rows::two_that_curve_alike_refuse_as_higher_order`:
  four-point contact, parting at fourth order, so a third-jet reading
  reads Zero there too) is jet-determinate some orders further up, and
  is refused rather than read. No body in the topo or sweep suites holds one: the trace on
  `embedcorner/tied-vertex-measure` found every Zero parting to be two
  coincident lines or two coincident arcs.
- **An edge leaving a vertex tangent into another face's corner** is
  no pair of sides, so it is neither kept nor refused. A face `F`
  whose tangent plane at `v` holds the ray an edge `e` of another face
  leaves along, the ray inside `F`'s corner rather than on its edge:
  whether `e` bends into `F`'s material or away is a second-order fact
  tier 3 does not decide. No measured body reaches it.

## The shape to give

The first: read the parting at the first order past the second where
it does not read Zero (the third jets at the arm cubed, then the
fourth), deciding apart there or refusing in band; two arcs of
one circle coincide and are the census's to read, which today it does
for lines only. The second: read each edge leaving `v` against each
other face's corner at `v` whose tangent plane holds it, one order down
(`geom_brep::enters_material_order2` is the edge-against-plane
reading).

## Evidence (2026-12-06, from EMBED's fork on PR 8624; read, not run)

`[topology.tiers]` as Ev approved it on PR 8624 reads a side at orders
one and two and says a contact of order three or more is not read. Two
places then answer one kind of fact differently:

- a tie whose curvatures agree at second order refuses at tier 3
  (`TieRefused::HigherOrder`), as a body tier 3 could not class;
- a corner of one face that is flat to second order is a valid body the
  proof leaves unread, and the question refuses naming the two faces and
  what they share.

A designer on that fork raised it as a separate question: whether the
tie's refusal should say the same thing the corner's does. Not traced
further there. The second bullet of this row (an edge leaving a vertex
tangent into another face's corner) is the approved text's "body's
tangency against the proof's" asked of a pair nothing ties.

## Measured (2026-12-10, EMBEDWALK lane junction-trace)

The second bullet's shape is reached by measured bodies. An arc leaves
a shared line's end tangent into the partner plane's corner, and no
separator parts the pair: 12 asks of
`a_box_along_the_junction_at_rest` and 6 of
`a_box_along_an_inflection_ruling` (`sweep`). That part has its own
row at P1:
`an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator`.

## Decided (2026-12-14, Ev on `[ev]` PR 9070)

The edge-into-a-face's-corner case is the body's tangency (DESIGN
`[topology.tiers]` item 3, and the body's tangency's third bullet).
- Tier 3 keeps it as a fact of the vertex holding the side only: the
  edge, the other face, and the side the edge bends to. It keeps no
  arm and no run, since how far the contact runs is the three
  distances' (PR 8408).
- A wrong-way bend is a finding. A bend inside the band refuses,
  naming the contact.
- Build the producer after PR 8408 and the two corner units (PRs 9069
  and 9076, both landed), with the witnesses re-measured first. Until
  then the question reads the bend itself.

The higher-order tie in the first bullet is unchanged by this.

## The second bullet, built in part (2026-12-22, `embedgate/edge-in-a-corner`)

Tier 3 reads an edge leaving a vertex along a face inside its corner
(`crates/topo/src/edge_in_corner.rs`): the side is kept
(`Tier3Facts::edges_along`), and a bend not decided refuses
(`EdgeAlongFaceUnread`). One part of the 2026-12-14 decision is left:
**a wrong-way bend is a finding**. The edge's own material wedge says
whether material or void lies toward the face, but a wedge facing the
wrong way shows a crossing only where no other sheet lies between the
two at the vertex. A producer has to order the cells tangent there first.
Until then such a body is the embedding question's to refuse. The
higher-order tie (the first bullet) is untouched.

It lands before PR 8408, which the decision's order named, because
`[ev]` PR 9753's rule makes the gate refuse every such pair until tier 3
keeps the fact. A reader may hold its reading to the kept side only
where that is the side it proves (`EdgeAlongFace::outward`).
