---
id: tier-3-keeps-no-tie-at-a-lens-node
kind: issue
title: Tier 3 keeps no tie at a lens node: two faces tangent at a vertex between the same two shared arcs are no pair of sides tied_vertex reads
status: closed
opened: 2026-12-04
priority: P1
cost: H
branch: embedgate/tied-faces
closed: 2026-12-23
---


## Finding

Filed by `embedchart/lens-pencil` on 2026-12-04.

At a cylinder node's lens (two equal unit rods with meeting axes, the top
piece of `A ∖ B`, `node_lens::node_lens`), tier 3 keeps no
`TiedVertex` at either node: `Geometric::facts().ties(v)` is empty at both,
and the three node arcs are classed `Crease(Convex)`. That is by
construction, not a refusal: `tied_vertex::tied_vertex_errors` pairs
half-edges on two different edges that leave a vertex along one ray, and at
a node the two ellipses cross at a right angle in the tangent plane, so no
two sides are tied. What is tied is the two faces, which share both arcs and
are tangent at the node; `[topology.tiers]` (PR 8059's sentence, read by Ev on
PR 8077 as covering the lens) names "two faces' corners sharing a ray", and
the lens's two corners share both their rays.

So the embedding question reads the lens's parting itself (`injective::pencil`:
the relative curvature the product of the arcs' planes reads, decided past the
band as a sagitta at the pair's extent), under DESIGN's "where tier 3 holds no
fact, that reading is the only one". Whether tier 3 should keep the lens as a
fact of the vertex (and the question read it, as the brief for the pencil
asked) is a design question, not decided here.

## Note from EMBEDCHART (2026-12-05)

PR 8236 merged with the pencil reading the parting itself. Both of its
dual reviewers judged this question Ev's call (it reads Ev's PR 8077
ruling, which names the lens as a tied vertex) and non-blocking: the
pencil's reading stands under DESIGN's "where tier 3 holds no fact, that
reading is the only one". It needs an `[ev]` PR before anyone changes
tier 3.

## Ruling (Ev, PR 9909, 2026-12-23)

`crates/topo/README.md`, "A side, and the order it is read at" and "The
body's tangency". Tier 3 reads the side of two faces whose corners overlap
in one tangent plane at a vertex, one sign of their relative curvature over
the shared sector, and keeps it as a tied vertex of two faces. The
embedding question reads that fact and never decides it again.

What the unit makes true:
- One reading for every shape: both rims of the sector shared (this lens),
  one shared (PR 9903's node), none
  (`two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact`,
  whose reading this is). It shares its form with the link's lens reading
  (`link::second_order`) and does not make a second one.
- Where a rim is a shared crease, tier 3 takes the sign of check 4's
  closing reading (`geom_brep::contact::end_read`, kept with its end as
  `Tier3Facts::closes`) and does not decide that number again. It
  is the crease's sign to within ε, as a distance between the faces, and
  not the sine's derivative at the vertex, nor the order that they close at
  (`geom_brep::contact::CreaseCloses`).
- `injective::pencil` and its one-arc form keep the factors' signs and the
  rest within ε, look the fact up, hold the side they prove to it, and lose
  every rate levered at an extent. With no fact the question refuses,
  naming the vertex.
- Both halves land together: until then main keeps certifying lenses.
- Must refuse: a curvature inside the band, a sign that changes inside the
  sector (a crossing), a node opened past ε, a third-order contact.

Left to the build: a crease that closes past order one at the vertex may
refuse there, or be read by the sector's own form.

## What PR 9903 leaves to it (EMBEDGATE, 2026-12-23)

`injective::arc_pencil` rests on the nearest fact tier 3 holds: its tie
between the two walls' own edges at the node, read along the walls' common
normal (`tied_vertex::parting_along`, a stopgap that goes with this unit). A
pair of edges stands in for the two faces only where both leave along one
ray.

**A valid body it refuses, and this unit must certify**:
`sweep::all rim_star_nodes::a_rod_of_two_pieces_through_the_nodes_builds_or_refuses_by_name`,
"a mouth at z = y/2 against two rods, one turned, as built, x ∩ y". One rod's
seam runs through the node at `(−1, 0, 0)` and splits its wall there. Keys and
directions as built on main:

- `9v3` against `17v3` share the walls' ellipse, leaving along
  `(0, −0.707, 0.707)`. `9v3`'s other edge leaves along
  `(0, −0.894, −0.447)` and `17v3`'s is the seam, along `(0, −1, 0)`. The
  corners overlap over all of `17v3`'s, and no tie joins the two other edges.
- `9v3` against `12v5`, the split wall's other half, share the vertex alone:
  `12v5`'s corner, from the seam to its own ellipse arc, lies inside
  `9v3`'s. Tier 3 ties that arc to `9v3`'s own edge; something must read the
  two faces' fact there too.

**With no edge shared at all**, from the lane on
`embedgate/tangent-at-a-vertex`: `sweep::all
sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op`.
A rod of radius 1 about `(1, 0)` under `z = y·tan t_a`, and one of radius 2
about the origin over `z = y·tan t_b`: the walls touch along the ruling
`x = 2, y = 0` and the rims cross at `(2, 0, 0)`. One corner there is a
straight angle and the other the sector between the rims, `|t_a − t_b|` wide,
inside it: 57.3° at `(0, 1.0)`, 2.9° at the narrowest, `(0.45, 0.5)`. The
relative curvature is about 0.15 to 0.50 per metre at the sector's rims and
zero along the ruling alone, which is outside the sector at every tilt. The
same bodies hold a second pair at that vertex whose corners do not overlap,
which is not this contact.

## Note (EMBEDSMOOTH, 2026-12-25)

A second body with no edge shared, after the crossing rims above, and the
first between spline walls: a loft of a lune cut by a leaning plane through its
middle section, through the public API
(`two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact`,
its last note). As the walls are splines, so the fact's reading has to take
a spline's jet, and `injective` needs a separator between two carriers that
have no closed form. The quadric midway between them (`injective/quadric.rs`)
is one, read today across a shared edge alone.

## Built (EMBEDGATE, 2026-12-23)

`crates/topo/src/tied_faces.rs` reads the side and keeps it as
`topo::TiedFaces`; `injective`'s three pencils look it up. Settled while
building, by the program's orchestrator under the ruling above:

- **Tier 3 refuses only what it read and found wrong**: a relative curvature
  decided of two signs in the sector, or one decided Zero along an open rim or inside
  a sector no crease bounds. A reading that does not answer (in band, a crease
  whose ends check 4 did not read, a spline face)
  keeps no fact, and the question refuses, naming the vertex. Ev accepted that
  on PR 10175 as a transitional state, its repairs at P1 or above.
- **An open rim that reads Zero refuses beside a crease too**, as PR 9909
  says. An exception that kept the crease's side there was built and taken
  out: Ev, on PR 10175, saw no use for edges that short. The rim is read over
  its own length and over the least of the four edges at the corner. Where
  those differ the pair keeps no fact, as at the poses 3 and 30 µm off a node
  in `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`,
  whose open rims are 2 m long beside an edge of micrometres. It does refuse a
  body main builds, trimmed by a plane 6e-5 rad off the walls' crossing
  (`a-valid-body-whose-edge-ends-within-the-touch-ball-of-a-tangent-corner-is-refused`).
- **Two corners that share no sector have no side to keep**
  (`topo::NoSide::NoSharedSector`). A tee's union has the quarter turn and the three
  quarters left between the same two arcs, and the question parts them on its
  own proof.
- **No fact, and no refusal, for a coincidence or a sector of no width**:
  two edges on one line that are not one shared edge are handed on, and two
  corners that meet along one ray alone are tied there by `tied_vertex`.

The two pairs of "What PR 9903 leaves to it" certify
(`rim_star_nodes::a_wall_split_at_the_node_holds_beside_the_other_wall`).
The rods' crossing rims do not:
`two-walls-tangent-along-a-ruling-share-a-node-alone-and-no-separator-reads-them`.

## Note (EMBEDGATE, 2026-12-28): a plain body the unit is for

`p` is a rod of radius 0.5 about `z`, `z` in `[0, 1.5]`, less an equal rod about
`y`. `q` is the same over `[-1.5, 0]`. Before the unit the embedding question
refused both, `SecondOrder` at the vertex `(±0.5, 0, 0)` (main `4cd384029a8`),
at ε 1e-9, 1e-6 and the least, so the gate would have refused a cut that main
builds.

- **The shape.** The rod's wall and the cut's wall are tangent there and share one
  arc. The body between them is `z² − y²` thick to second order over the sector
  `|y| ≤ z`: zero along the shared arc and positive inside. So the body is sound.
- **The unit decides it.** Both are `Embedded` at the three ε, held by
  `bisector_nodes::a_capped_rod_less_an_equal_rod_across_its_cap_holds`.
