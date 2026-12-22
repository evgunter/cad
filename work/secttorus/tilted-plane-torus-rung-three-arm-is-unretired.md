---
id: tilted-plane-torus-rung-three-arm-is-unretired
kind: issue
title: A tilted plane × torus pose routes to rung 3 and refuses: no ℝ³ door marches a plane against a torus
status: closed
opened: 2026-10-27
priority: P2
cost: M
refs: [torus-certificate-runs-root-free-through-its-quartic]
closed: 2026-12-17
---

Filed by SECT's `sect-toruscert` lane (branch `sect/torus-certificate`),
which retired sphere × torus at rung 3 and left this pair's arm unretired.

## What already exists

The torus's halves of the ℝ³ certificate are built and pair-independent:
`crates/geom-brep/src/ssi/enclose.rs` `implicit_enclosure` and
`implicit_gradient_enclosure` (the mean-value form of `g = F/(4rA)` and
its exact gradient, `Quartic`), limb 2's one reader
(`pcurve_cache::limb2_offset_sup` at `Limb2Locus::Carrier`, whose
`projected::Meters::Torus` converts per part), and
`has_implicit_enclosure` lists the torus. `ssi::sphere_torus_ssi` is the pattern: a pair gate, the pair's
own tangency decision before any rung, then `implicit_pair_r3`.

## Measured

`crates/geom-brep/src/intersect.rs` `plane_torus_section` refuses
`RoutesToGeneralRung` on every tilted pose and on an axis-parallel
plane at or past the inner equator, and `route_pose` reads those poses
as `implemented: false`.

## What the taker owes

An ℝ³ plane × torus door over `implicit_pair_r3` (the plane's arms of
the enclosures and of limb 2's reader exist), the pair's tangency
decision before any rung (a plane is tangent to a torus where its
distance from the core circle's nearest or farthest point in the
plane's normal direction equals `r`, the bitangent Villarceau pose
included), and the routing of those poses to it from
`plane_torus_section`'s refusals.

Moved from SECTRUNG to SECT on 2026-11-02, by `git mv`, when SECTRUNG merged back into SECT: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so SECT and the three tracks cut from it (SECTTAIL, SECTRUNG, SECTSITE) came in under one budget.

## Closed (2026-12-17, SECTTORUS's c5 survey)

The door this row asked for exists: ORBIT's PR 7713 marches a tilted plane against a torus (`ssi::plane_torus_ssi`) on the section value, and `route_pose` serves the pose. `plane_torus_section`'s `RoutesToGeneralRung` is now only the closed form saying the pose is not its own, which the join reads as a desync and the offset lane as the general rung. The one tilted pose the survey found refusing is `a-plane-tilted-45-degrees-against-a-torus-refuses-its-march-at-limb-three`.
