---
id: a-round-wall-clear-of-an-elliptic-one-refuses-at-the-gate
kind: issue
title: A round wall that stands clear of an elliptic one refuses at the operand gate where no plane or common axis parts them
status: open
opened: 2026-12-25
priority: P1
cost: M
refs: [an-elliptic-cylinder-has-no-section-with-a-curved-surface, a-round-edge-has-no-lane-against-an-elliptic-cylinder]
---

Found building `a-round-edge-has-no-lane-against-an-elliptic-cylinder`,
2026-12-25.

An elliptic cylinder has no arm against a curved face, so the operand gate
(`first_unsupported_pair`, `crates/topo/src/boolean/reduce.rs`) lets such a
pair in only where `census::faces_apart` proves the two faces apart: by a
direction that parts them, or by their depth about an axis that either face
proposes. Both miss poses where the faces stand well clear. With the unit post
leaned by `(0.7, −0.4)` over a height of 2, each of these refuses
`CurvedPairUnsupported`, and the upright post builds it:

- the post standing on a round base of radius 1.5. On one of radius 2 it
  builds;
- a peg of radius 0.5 at `(2, 0)`, from 0.5 to 1 high, 0.15 from the post, and
  a plate with a hole there. At `(0, 1.6)` both build;
- a disc or a pin inside a leaned bore, and a disc inside the post.

**Two proofs reach most of them.** The wall's form is convex along any line,
so a round face whose rims are both inside the elliptic wall is inside it all
along its rulings, and the reading of a rim is
`crates/geom-brep/src/curve_face/conic_elliptic.rs`: that is the disc, the
pin and the hole's mirror image, the post inside a round bore. Outside, the
form is no help at the rims alone, and the two faces are cut into bands along
their rulings, each band parted by a direction of its own. The post on its
base is the case where the two faces only share the plane of the base's top:
each lies on its own side of it, and in it the two rims are apart.

A Boolean's guard against an interior loop reads the same proof
(`walk_pairs`, `crates/topo/src/boolean/ops.rs`), so what is proved here
builds.

## Done when

The poses above combine as their closed forms say, and a dense family of
round and elliptic faces that a sampled oracle holds apart is proved apart,
down to a named clearance.
