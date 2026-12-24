---
id: an-edges-end-is-taken-as-at-a-node-up-to-forty-eps-from-it
kind: issue
title: An edge's end is taken as at an interior node up to 40 ε away from it
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: M
---

Found by PR 10021's review (2026-12-23), at 015d93b262, which is main's
code since PR 9817 merged.

`node_end` (`crates/geom-brep/src/ssi/node.rs`, `NODE_END_SEED` = 4)
takes a chain's end as at a node where the node lies in a box of four
escalations about it, 40 ε. The docs beside it say "the carrier's end
within the band of the node". So an edge that ends short of a node, or
runs past it, by more than ε is certified as ending there.

Measured at ε 1e-6 through `certify_located`, on the saddle
`(u, v, (u − ½)(v − ½))` against `z = 0`, a chain along `v = ½` that halves
14 times toward the node and then ends `d` from it (the fixture of
`node_end_rows`):

| the chain's end | verdict |
|---|---|
| at most 20 ε short | certified, node end |
| 35 ε or more short | refused |
| 1.5, 10, 35 ε past | certified, node end |

Past a node the other branch crosses the edge inside it, 35 ε from its
end, and nothing in the certificate says so. No row holds the figure: the
one there pins twenty escalations.

**What is owed:** an end is at a node where it is within ε of it along the
edge, the rule that PR 10021 builds for a node beside a wall's side; one
reading for both, and no constant of its own.

**To establish first:** whether any body reaches this. A traced arc is
ended at the node itself, so a wrong end has to come from a described or
an imported edge. If a boolean accepts one, this is P0.

## Closed (2026-12-23, PR 10021)

An end is at a node where the node stands within ε of it along the wall,
the wall's speeds read over the box from one to the other
(`ssi::node::within`): one rule for a node inside the wall and one on its
side. The four escalations are the box a node is looked for in, and
measure nothing. `node_end_rows` holds the edge of it, 0.9 ε either side
of the node certifying and 1.1 ε refusing.

Every node end the library's rows read, traced or at rest, stands within
`8e-14` m of its node, so none is lost at 1e-6, 1e-9 or 1e-12.

The ℝ³ chain's ends keep the wider reach:
`an-r3-edges-end-is-taken-as-at-a-node-up-to-forty-eps-from-it`.
