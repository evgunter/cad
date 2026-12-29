---
id: face-normal-readers-off-the-door-take-the-raw-sign-of-a-cone-points-height
kind: issue
title: Readers of a cone face's normal beside the normal door take its nappe from the point's own height, and two of them mix that with the door's answer
status: closed
opened: 2026-12-25
closed: 2026-12-29
priority: P2
cost: M
refs: [cone-nappe-is-decided-in-five-places, a-cone-faces-normal-takes-the-raw-sign-of-the-height-where-its-check-reads-the-faces-nappe]
---

Found by the sweep of `honeone/cone-normal-nappe` and by its review, by reading. No run shows a wrong result.

The normal door (`face_normal::face_outward_normal_or_why`) answers with the gradient of the nappe that its certificate read. The readers below hold a face, or its surface and sense, and take the nappe from the sign of the point's own height over the apex plane, mostly through the cone arm of `geom_brep::implicit_gradient`. None of them asks for the face's nappe.

**The window.** The two readings part where a point is certified on the face's nappe from past the apex plane, clear of the axis. The distance off the axis is then over `Kε` and at most `ε/cos α`, so the window opens where `cos α < 1/K`: a half-angle above about 84.3° at K = 10. There the raw sign gives the other nappe's normal, `2α` away. A vertex may stand there: a face's corner may be off its surface by the band's zero.

## Two readers mix the door's normal with the raw gradient

Both halves used to take the raw sign, and so agreed on the wrong nappe. The door now gives the right one, so in the window the face's bend, read along the door's normal, has the wrong sign: at 88° and `1.4Kε` off the axis it is `−2.49e6` per metre at `h = +0.3ε` and `+2.50e6` at `h = −0.3ε` (measured by the review).

- **The pierce**, `read_vertex_on_face` (`crates/topo/src/boolean/vtxfac.rs`): the normal is the door's (`face_outward_normal_at`) and the bend is `FaceBend::at` of the same face. By reading it decides no wrong side. The arm that a bend is read over is capped at `ρ`, the distance off the axis (`PierceLever::ConeAt`), so the face's part of the parting is at most `ρ cos α / 2`. In the window that is at most `ε/2`, and the wrong sign moves the parting by at most `ε`. That is less than the gap between the two decided sides, so it can move a reading into or out of the band and cannot swap a side.
- **The census**, `wall_beside` (`crates/topo/src/census.rs`): `floor` is the door's normal of the face, and `implicit_graph_acceleration(sf, p, side, floor)` divides by the face's raw gradient. **Nothing caps the arm here**: the run is `|lean|/back`, or the faces' whole run where nothing turns the wall back. So a bend that turns the wall back within the band can read as one that carries it further off, and `CensusRead::WallParts` then decides a side that is in band. It needs a line edge on the cone whose midpoint stands within `ε/cos α` of the axis, and a small lean. No body was built for it. The wall's own term has the same fault where the wall is a cone (`implicit_gradient(sw, p)`), against the wedge's direction `sheet`.
  The fix is small, the bend taken from `graph_acceleration` with `cone_gradient` of the face's nappe, but it is not one line: the nappe is `face_normal`'s to give (`face_nappe_or_double` is private), and both terms need it.

## Readers that take the raw sign throughout

In `topo`:

- `sector_face::resolve` (`sector_face.rs`), its cone arm, off the axis and near it: the normal of a face at its own vertex;
- `leave_on` (`splitting/join.rs`): the direction in which a null-edge half leaves;
- `section_bend`, a closure in `splitting/insert.rs`: how a cut face's section curves, by `implicit_graph_acceleration`;
- the junction end's glued face, and `face_corner_within_pi` (`boolean/reduce.rs`);
- `tangent_relative_side` (`boolean/sectors.rs`): both carriers' graph accelerations, against the outward normal it is handed;
- `touch_reach_of` (`boolean/mod.rs`);
- `section_sine` (`vertex_section.rs`) and `dihedral_sine` (`chord_join.rs`): a sine against the raw normal, so the other nappe's angle;
- `reach_margin` (`solid_contain.rs`), through `chart_normal`: the ray's incidence at a root in band of the carrier. It decides no height first, where the root's own incidence does (`RayConeNappe`).

In other crates:

- `outward`, `resolve_link` and the contact links' lowering (`crates/sweep/src/blend/battery.rs`);
- the coaxial cone's support trace (`crates/sweep/src/blend/arms.rs`): the normal is built by hand, its nappe the `unit_sign` of the rim's height;
- `folded` (`crates/mesh/src/validate.rs`): a triangle's winding against the normal at its corners.

**What this list does not cover.** A search for the gradient's name cannot match a normal built by hand, as `arms.rs`'s is. The readers in `geom-brep` (the dihedral, the contact and section code), `offset_derive.rs` and `replace_face.rs` hold surfaces and were not read site by site.

## Closing

If a cone surface is one nappe (PR 10985), `implicit_gradient` holds the nappe itself and this row closes with that change. Otherwise each reader passes the face's nappe to `geom_brep::cone_gradient`.

## Closed (2026-12-29, `honeone/one-nappe-distance`)

A cone surface is one half, and `implicit_gradient` is the gradient of the distance to it (`geom::Cone::distance_gradient`). A point certified on the face from past the apex's plane has the face's own normal up to the end of the ruling, and behind that the way from the apex. No reader takes the other half's normal, since the surface has none, and the two readers that mixed the door's normal with the gradient take one form. The coaxial support trace in `blend/arms.rs`, which builds its normal by hand, reads a rim on the half, whose height is positive.
