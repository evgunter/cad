---
id: a-spline-wall-near-a-plane-with-no-face-under-it-is-undecidable-at-rest
kind: issue
title: A barrel whose nearest point stands over a pocket's mouth is undecidable at rest, though it is clear of the slab
status: open
opened: 2026-12-26
priority: P2
cost: M
---

The barrel of `crates/sweep/tests/a_barrel_standing_on_a_slanted_plane.rs`
stands at a slab whose near face is level with its nearest point, with a pocket
0.2 wide under that point. The two do not touch. The union is two solids with no
record, which is right, and its census answers `CensusUndecidable`
(`MayOverlap`) for the barrel's wall against four of the slab's faces.

Measured at ε 1e-9. With the pocket beside the touch the census reads it, on
the touch's certificate (`point::clear_beside_touch`). There a face–face record
names the plane to read. Here nothing is recorded, so no plane is proposed.

What would read it: the same certificate against the plane of any planar face of
the other solid that the wall's cover comes near. The pocket's walls are clear
of the near part and behind that plane. The near face itself lies on the plane,
clear of the near part. The cost has to be watched: the certificate would be
asked for pairs that have no touch at all.
