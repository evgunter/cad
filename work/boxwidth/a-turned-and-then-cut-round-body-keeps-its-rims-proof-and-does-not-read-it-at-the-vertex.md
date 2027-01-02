---
id: a-turned-and-then-cut-round-body-keeps-its-rims-proof-and-does-not-read-it-at-the-vertex
kind: issue
title: A round body turned and then cut refuses over a box past 1e-8, its rim's proof held and not read at the rim's vertex
status: open
opened: 2027-01-02
priority: P1
cost: M
---


Found by PR 11992's reviewer, on its head `4bae5bf7c9a`. A rod of radius 0.5 and
height `0.9 + s`, less a square prism through its top cap. Both are turned by
1.1 rad about the axis (1, 2, 3) through the origin, before the cut or after it.
The embedding question of the result, in splits:

| order | a member | `s` in ±1e-9 | ±1e-8 | ±1e-7 |
|---|---|---|---|---|
| cut, then turned | 57 | 75 | 83 | 83, `Embedded` |
| turned, then cut | 57 | 75 | `Refused(Uncertified)`, 2,784 | the same |
| turned, then cut, without PR 11992 | 57 | `Budget` at 4,000 pairs | `Budget` | `Budget` |

Turning the operands first is the common order in a document.

**The trace.** The refused pair is the end disc against the round wall at one rim
edge. Tier 3 holds the rim's image at no distance from the disc's plane
(`topo::Tier3Facts::on_surface`), on the built body as on the operand. The wall's
pieces that stay open list that edge with `Along::on_edges` false, 2,297 of them,
and such a side may run on past the edge. So `injective::proved_on_its_surface`
answers `None`, and the walk runs to its floor. The last pieces are 3.75e-7 by
2.15e-7, the size of the box.

**The cause, likely and not traced.** They stand at the rim's vertex, whose angle
on the wall is as wide as the box, so that no cell there is known to end at it.
Past the vertex the side is on the next edge: where that one is proved on the
same surface too, as the rim's other part is, the whole side is zero, whichever
edge holds which part of it.

The probe is `probe/rv-11992/trim.rs` on `boxfinish/probe-11992-review` at
`fb5c9dfaba6`.
