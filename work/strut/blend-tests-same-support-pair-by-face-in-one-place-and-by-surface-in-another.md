---
id: blend-tests-same-support-pair-by-face-in-one-place-and-by-surface-in-another
kind: issue
title: a joint is the same support FACES, a host junction's refusal the same SURFACES, so a seam-split pair is neither
status: open
opened: 2026-11-30
priority: P1
cost: M
design: true
pr: 7891
branch: strut/ev-support-identity
---


Found by the style review of PR 7878.

"The two links lie on the same support pair" is tested two ways:

- By FACE keys in `battery::joint_verdict` (`battery.rs` ~:2923,
  `JointVerdict::OtherFaces`).
- By stored SURFACE keys in `battery::same_supports` (~:1636). This one
  is deliberate: its doc says two faces of one surface, the halves of
  a seam-split wall, give one band. Predicate 4 (`chain_g1`'s band
  reading, ~:1581) and `junction::shape` (`JUNCTION_ON_ONE_PAIR`) both
  read it.

Take an open-chain junction between two links whose supports are
different faces of the same two surfaces. `joint_verdict` reads it
`OtherFaces`, so it is not a joint. The open-chain door
(`admit.rs`, `HostJunction::admit`) then hands it to `junction::shape`,
which refuses it `JUNCTION_ON_ONE_PAIR`, so it is not a host junction
either. Predicate 4 has already decided it tangent, one band through.
The two answers disagree about whether that is one band.

**Reachability**: not established. It needs a door that leaves two
plane faces of one stored surface meeting at a requested chain's
interior vertex; a coplanar split that keeps the surface key would do
it. If it is reached, the request refuses typed (`UnsupportedChain`,
`JUNCTION_ON_ONE_PAIR`). It does not build wrong geometry, so the cost
is a refusal of a band that predicate 4 calls one band, not a defect in
a built body.

Design question: which identity makes a joint, faces or surfaces?
Faces is what the joint carve fuses across (`admit::Joint::faces`).
Surfaces is what the band is a function of. Either answer needs
`joint_verdict` and `same_supports` to agree, or a stated reason why
they should not.
