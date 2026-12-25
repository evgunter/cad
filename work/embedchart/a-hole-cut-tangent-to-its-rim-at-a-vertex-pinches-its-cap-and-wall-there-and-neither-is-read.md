---
id: a-hole-cut-tangent-to-its-rim-at-a-vertex-pinches-its-cap-and-wall-there-and-neither-is-read
kind: issue
title: A hole cut by a plane tangent to its rim at a vertex leaves the cap and the wall each with four edges at that vertex, all along one tangent, and no presentation reads either face there
status: closed
opened: 2026-12-23
closed: 2026-12-23
branch: embedgate/pinched-run
pr: 10229
priority: P1
cost: M
---


Found by the EMBEDGATE landing census (2026-12-23), as shape C of the
junction group. It blocks `embedgate/gate` from landing: main builds these
bodies and the at-rest gate refuses them.

**Witnesses.** Three slow tests of
`crates/sweep/tests/a_split_through_a_wrap_edges_vertex.rs`, all green on
main:

- `a_split_through_a_hole_walls_strut_vertex_keeps_one_face_where_the_piece_goes_round`
- `a_plane_tangent_to_a_holes_rim_at_a_vertex_splits_sound`
- `a_boolean_tangent_to_a_holes_rim_at_a_vertex_builds_sound`

Cheapest: the first, about 100 s for its 48 poses, 16 of them refused. Main's
bodies are valid: each test holds its results to a closed-form volume, the
tiers and a face census.

**Refusal.** `Uncertified { Departure }` at the shared rim edge, cylinder
against plane, at the root: both faces are stuck and there is no lens.

**The corner**, logged at `beside_curve`'s unread-corner return
(`crates/topo/src/injective.rs`, `unread_corners` not empty) in all three
tests, on PR 9827's tree merged into the gate. All 176 corners logged, 88 on
each face kind, are the two below
(`probes/landing-census/raw/corners.tsv`):

| face | shared at the vertex | not shared at the vertex |
|---|---|---|
| the cap, a plane | the rim circle, in and out | two lines, in and out |
| the wall, a cylinder | the rim circle, a parallel, in and out | two ellipse arcs, in and out |

So each face's loop passes the vertex twice. The first test's output was kept
for 9 of its 16 refused splits, and each is a pose whose plane touches the
near rim at the vertex (`β = 0` in `POSES`), some moved by under a band. By
the test's own account the trace on the cap and the section on the wall then
leave the vertex along the rim's tangent, ordered only by how they curve off
it. The census did not measure the angles.

**Why no row covers it.** `a-planes-four-walls-at-one-vertex-are-read-by-no-presentation`
(PR 8776) read the plane's half where the two lines leave the vertex strictly
onto the curve's face side. Here they leave along the curve, which that test
does not decide at first order. The cylinder's half has no reading at all:
that row's `ends_at` takes a plane's lines only.
`embedcorner/a-chart-face-pinched-at-a-vertex-by-four-coordinate-line-edges-is-untraced`
is a chart face pinched by coordinate lines, and here two of the four are
ellipses.

**After it.** The last two tests also refuse at a vertex, plane against
cylinder, with no separator down to the depth floor: the shape of
`two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order`.
Reading this corner alone will not free them. The first logs nothing else.

## Closed (2026-12-23)

The wall is read (`present_closed_line`, `crates/topo/src/injective.rs`): by its rim alone, through the rim's
own vertex, where every other wall ending there is decided to leave onto the face's side. Where one is tangent
to the rim, tier 3's tie says which side it is on, and the reading asks only how deep it could dip.

**The corner is three edges, not four.** In every body traced the rim is one closed edge with its vertex at
the touch, even where the profile had two arcs, since finishing glues them.

**The wall is enough.** On the gate `5cf4229be8` with PR 9967, refusals at the rim's edge, without and with it:

| test | without | with |
|---|---|---|
| `a_split_through_a_hole_walls_strut_vertex_…` | 16 of 48 | 0, the test passes |
| `a_plane_tangent_to_a_holes_rim_at_a_vertex_…` | 32 of 48 | 0 |
| `a_boolean_tangent_to_a_holes_rim_at_a_vertex_…` | 4 of 48 | 0 |
| `a_grazed_rim_never_pinches::a_grazed_rim_lands_whole_or_refuses_typed` | 1 | 0, the test passes |

The second and third still refuse 8 poses each at a vertex the two faces share alone, which is the "After it"
above and another cause.

What is left unread is
`a-pinched-cap-and-two-other-forms-of-a-shared-run-through-a-vertex-are-read-by-no-presentation`.
