---
id: a-cone-faces-normal-takes-the-raw-sign-of-the-height-where-its-check-reads-the-faces-nappe
kind: issue
title: On a flat cone, a face's normal at a point a hair past the apex plane is the other nappe's: the on-carrier check reads the face's nappe and the gradient the raw sign
status: closed
opened: 2026-12-25
priority: P1
cost: E
refs: [cone-nappe-is-decided-in-five-places]
branch: honeone/cone-normal-nappe
closed: 2026-12-25
pr: 11008
---


Found by the nappe re-census of 2026-12-25, by reading. **Not reproduced by a kernel run yet**, which comes first.

`face_outward_normal_or_why` (`crates/topo/src/face_normal.rs`), its cone arm, reads the face's nappe (`face_nappe_or_double`) and decides that `p` is on that nappe by `cone_elevation`. It then answers with `surface_outward_normal`, whose `implicit_gradient` takes the nappe from the raw sign of `p`'s height over the apex plane (`copysign(sin α, h)`). A point on the other nappe stands `2|h| sin α` off the face's own, so where that is within ε the check passes. The clearance from the axis passes too, once `ρ > Kε`. Both can hold where `cos α < 1/K`, a half-angle above about 84.3° at K = 10. At α = 88° and `|h| = 0.5ε` the answer is computed to stand 176° from the face's normal.

Callers include the boolean's reduce, join, fate and slit, and the census. The normal should be of the nappe that the check read. Where the face is read as a double cone (its corners straddle the apex, or are undecided) there is no nappe to pass, and what is right there is part of `cone-nappe-is-decided-in-five-places`.

## 2026-12-25: done (PR 11008)

The door's normal is of the nappe that its certificate read (`geom_brep::cone_gradient`). It reproduced as a unit case only. The readers that take the raw sign without asking for the nappe are `face-normal-readers-off-the-door-take-the-raw-sign-of-a-cone-points-height`.
