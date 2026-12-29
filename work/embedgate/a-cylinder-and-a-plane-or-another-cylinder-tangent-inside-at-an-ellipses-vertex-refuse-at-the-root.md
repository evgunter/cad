---
id: a-cylinder-and-a-plane-or-another-cylinder-tangent-inside-at-an-ellipses-vertex-refuse-at-the-root
kind: issue
title: ellipse_rims_tangent_inside_build_every_op: a cylinder against a plane, then against a cylinder, sharing a vertex alone, refuse Departure with both faces read
status: open
opened: 2026-12-23
---


## Finding

`sweep::all a_closed_conic_in_the_partners_face::ellipse_rims_tangent_inside_build_every_op` is red on the gate, before PR 10025 and after it. It is in the slow set and not in the landing census's V-THROUGH list, which it was found beside.

The census lane traced it on PR 10025's head 2e98bcd281 (`f64`, default ε, each refusal logged and passed). Every refusal is `Uncertified { Vertex, Departure }` at the root cell:

| Pair | Faces | What each reads |
|---|---|---|
| `2v1 × 5v3` | cylinder, plane | both are read at the vertex; no separator parts them |
| `7v5 × 13v1` | cylinder, plane | the same |
| the rest | cylinder, cylinder | the same |

Its sibling `ellipse_rims_tangent_outside_build_every_op` refuses on cylinder pairs alone. The carry lane measured that one (`fourteen-bodies-refused-where-two-faces-meet-at-one-vertex`, causes 4 and 7). Nobody has traced why the cylinder and plane pairs here have no separator, and no cause is claimed.

## Next

Print, for the first pair, each face's reading at the vertex, the ties tier 3 kept there, and what each separator tried answers.

## Traced (2026-12-29)

The test fails at its first refusal, so it shows one pose at a time. Its unions with one-segment rims, 16 of the 20, are two plane faces of one plane whose ellipse rims touch at the vertex. They build once those are read off a surface between the two rims (`injective::rims_parted`), at 1e-9, 1e-6 and 1.37e-12.

The first of the four with two-arc rims refuses still, here and in `ellipse_rims_tangent_outside_build_every_op`. At 1e-9 the plane pairs there part within the first cells. What is asked down to cells of 6e-6 and under is cylinder against cylinder alone: a half of the boss's wall and a half of the hole's, each face a corner of its ellipse and a ruling at the vertex, the two ellipses tied once. Each is presented by its corner's quadrant and not by its rim. That is the shape PR 12038 reads on main (`injective::tied_rims`), which is not on the gate. That it frees these four is expected and not run.
