---
id: a-round-rim-ends-at-no-mitre-and-no-patch
kind: issue
title: blend: a fillet or chamfer along a round edge ends only at a flat face through its axis: it meets no second requested edge at a corner, and no curved or oblique end face
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: H
branch: band/round-rim-corner
---

A band about a circular rim, a torus or a chamfer's frustum, is cut off in
an end face that holds the rim's axis (`crates/sweep/README.md`, "Where a
band ends, and where it turns"). Its other ends refuse:

- **A second requested edge at its end.** A half-disc plate's whole top rim,
  arc and diameter, is the everyday case, and so is a pie-shaped pocket's
  floor. The arc
  builds alone. The straight edge does not, since it ends against the
  arc's wall, a curved end face (below). Together they refuse
  `ChainNotG1`, a definite turn at a curved link, and with all three edges
  of a corner `UnsupportedChain` (`admit::open_link`). The two
  fillets, a torus and a cylinder, lie in the bisecting plane only to first
  order: at height `z` one stands at radius `1 − g(z)` and the other at
  `y = g(z)`, so their intersection is a space curve, whose description is
  to be designed. The chamfers' is a conic in the strip's plane. The patch
  for all three edges has a ball that rests on a curved support.
- **An oblique flat end face**, `UnbuiltEnd::ObliqueEndFace`: the section of
  a torus is a spiric and of a frustum a conic. The frustum's has a stored
  carrier.
- **A curved end face**, `UnbuiltEnd::CurvedEndFace`: a wedge of a bored
  ball, rolled along a meridian arc, runs into its bore. The straight
  chamfer's share of that is `chamfer-ends-in-a-curved-end-face`.

Found while the partial revolve's open rim was built
(`open-rim-end-corner-of-a-partial-revolve-does-not-classify`).

**Beside this row, and not part of it.** Two round links that meet
tangentially on a curved face they share (two circles touching on one
ball) refuse at their junction, `JUNCTION_HOST_CURVED` in
`crates/sweep/src/blend/junction.rs`, in an open run as in a closed one.
It was read from the code while this row was written, and no body was
built for it.

**Closed by the corner of two requested edges**: a round rim and a straight
one, or two round ones, that round alike and share a flat face, for both
verbs (`crates/sweep/README.md`, "Where a band ends, and where it turns").
The rest is in rows of its own:
`a-corner-of-three-requested-edges-with-a-round-rim-builds-no-patch`,
`a-round-rim-ends-at-no-oblique-or-curved-face`,
`a-round-corner-over-walls-that-lean-refuses`,
`a-round-rim-and-the-upright-edge-at-its-end-meet-in-no-mitre` and
`a-round-corners-fillet-refuses-where-its-bands-cross-at-a-small-angle`.
