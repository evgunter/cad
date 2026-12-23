---
id: an-edges-end-is-taken-as-at-a-node-up-to-forty-eps-from-it
kind: issue
title: An edge's end is taken as at an interior node up to 40 ε away from it
status: open
opened: 2026-12-23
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
