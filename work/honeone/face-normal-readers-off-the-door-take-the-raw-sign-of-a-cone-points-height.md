---
id: face-normal-readers-off-the-door-take-the-raw-sign-of-a-cone-points-height
kind: issue
title: Six readers of a cone face's normal beside the normal door take its nappe from the point's own height
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [cone-nappe-is-decided-in-five-places, a-cone-faces-normal-takes-the-raw-sign-of-the-height-where-its-check-reads-the-faces-nappe]
---

Found by the sweep of `honeone/cone-normal-nappe`, by reading. No run shows a wrong result.

The normal door (`face_normal::face_outward_normal_or_why`) answers with the gradient of the nappe that its certificate read. These readers hold a face, or its surface and sense, and take `geom_brep::implicit_gradient` or `implicit_outward_normal`, whose cone arm takes the nappe from the sign of the point's own height over the apex plane. None of them asks for the face's nappe, so none contradicts a reading of its own, as the door did:

- `sector_face::resolve` (`crates/topo/src/sector_face.rs`), its cone arm, off the axis and near it: the normal of a face at its own vertex;
- `leave_on` (`crates/topo/src/splitting/join.rs`): the direction in which a null-edge half leaves;
- the junction end's glued face, and `face_corner_within_pi` (`crates/topo/src/boolean/reduce.rs`);
- `FaceBend::at` (`crates/topo/src/bound_side.rs`), and the wall's bend in the census's beside-reading (`crates/topo/src/census.rs`, at `implicit_graph_acceleration`);
- `touch_reach_of` (`crates/topo/src/boolean/mod.rs`).

On a cone with a half-angle above about 87 degrees, a point of the face that stands within the band past the apex plane, clear of the axis, reads the other nappe's normal, nearly opposite. A vertex may stand there: a face's corner may be off its surface by the band's zero.

If a cone surface is one nappe (PR 10985), `implicit_gradient` holds the nappe itself and this row closes with that change. Otherwise each reader passes the face's nappe to `geom_brep::cone_gradient`.
