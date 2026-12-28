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
