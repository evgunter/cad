---
id: a-round-wall-clear-of-an-elliptic-one-refuses-at-the-gate
kind: issue
title: A round wall that stands clear of an elliptic one refuses at the operand gate where no plane or common axis parts them
status: closed
opened: 2026-12-25
closed: 2026-12-25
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

**What proves it** (`crates/topo/src/census/elliptic_gap.rs`, the last step of
`faces_apart` that a pair with an elliptic wall takes). Along each direction
square to its axis a wall has a reach, in closed form, and any face has one by
its cover. A face that reaches less than the wall along every direction is
inside it, and one that starts past the wall's reach along some direction is
off it. Where a wall runs on past its face's ends, or is inside its partner at
one height and round it at another, two cylinder faces are cut into slabs along
a rim and each slab is read alone: that is the post on its base, and a pin that
runs out of both ends of a bore. The partner is read by its cover, so a ball, a
cone or a ring clear of the wall is read too. The sphere's extent scan
(`crates/topo/src/boolean/ops.rs`) takes the same proof, as it does for a plane.

A Boolean's guard against an interior loop reads the same proof
(`walk_pairs`, `crates/topo/src/boolean/ops.rs`), so what is proved here
builds.

## Done when

The poses above combine as their closed forms say, and a dense family of
round and elliptic faces that a sampled oracle holds apart is proved apart,
down to a named clearance.

The family is `crates/topo/src/census/elliptic_gap_fuzz.rs`, every pair turned by
a random motion. Every pair whose faces stand 0.02 apart or more, on walls of
radius 0.2 to 2 with their rims parallel, is proved, and no pair that meets is. A
sleeve is proved down to 1e-4 of the wall's radius past the pads. Below those a
pair may refuse as it did.

*Not yet*: two faces whose rims are tilted off each other are cut along one's rims
at a time, and about one clear pair in a hundred of those is left.
