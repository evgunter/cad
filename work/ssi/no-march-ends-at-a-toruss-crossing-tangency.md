---
id: no-march-ends-at-a-toruss-crossing-tangency
kind: issue
title: "ssi: a section of a torus that crosses itself refuses at the pose, though the certificate reads the node"
status: open
opened: 2026-12-25
priority: P2
cost: H
refs: [an-r3-tube-chain-has-no-node-end]
---

A torus and a cylinder, or two tori, that touch at a point where their
section crosses itself refuse as a tangent pair (`TangentPair::CylinderTorus`,
`TangentPair::TorusTorus`, and the like for a sphere and a cone) before any
march. A cone against a cylinder marches its arcs to such a node
(`crossing_cube`, `crates/geom-brep/src/ssi.rs`).

The certificate already reads the torus's node: `ssi/crossing.rs`'s tangency
system takes a ring torus, and `certify::cube_ends` ends a chain there. What
is missing is on the search's side: a pose decision that lists the node, as
`cone_pair` does, and the march's cube about it.

**Who meets it**: a Boolean of a rod laid level with the top of a ring, or of
two rings that touch so. No such body is known to have been asked for yet,
and the edges of a round corner's two fillets are built from their own closed
form and not marched (`work/band/a-round-rim-ends-at-no-mitre-and-no-patch.md`),
so this is P2 though a design page discloses it.

**Bodies that stand so** (2026-12-26, CPAIR, PR 11526), found in a sweep of
round dimensions on main `3dbc1d86467` to `d37af72d83e`, `f64`, ε 1e-9. The donut has `R` 1.5 and
`r` 0.5 about `y`:

- the same donut beside it at one height, at any distance under `2R`: the two
  touch where their crown circles cross, top and bottom;
- the same donut 1.0 aside, where the outer equator of one touches the inner
  equator of the other as well;
- a cylinder of radius 1.7 along `y`, 0.3 aside, whose wall touches the outer
  equator.

All of them refuse (the first at 0.9, 1.0 and 1.1 aside), and none gets as far as the pose: the pierce refuses first,
at an edge or a seam through the touch
(`work/borders/a-pipes-seam-that-grazes-an-off-axis-pins-side-refuses.md`), or at
`work/germ/an-edge-that-ends-on-a-torus-twice-and-crosses-it-between-refuses.md`
(P0). So this stays P2 while no body reaches it. Two equal rings laid flat are
ordinary, so weigh it again when those two land.
