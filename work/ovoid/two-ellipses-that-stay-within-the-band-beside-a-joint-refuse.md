---
id: two-ellipses-that-stay-within-the-band-beside-a-joint-refuse
kind: issue
title: Two ellipse arcs that stay within the band of each other beside a joint refuse, sound cusps among them
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Two arcs that meet at a vertex in a cusp, on ellipses that nearly share a centre
and a shape, stay within ε of each other for centimetres. Where the ellipses do
not cross, the joint is the arcs' one meeting and the cusp is sound. The same
cusp on two circles is answered so. On two ellipses the plane instance
refuses.

**The poses.** The arc of `(cos θ, q sin θ)` from `at − 2` to `at`, and back from
there by `sweep` along the ellipse of semi-axes `1 − d + g` and `q(1 − d + g)`
about `(d, 0)`, at ε `1e-12`, for `q` of 0.6 and 1.5:

| `d` | `g` | `sweep` | crosses again | circles | ellipses |
|---|---|---|---|---|---|
| 17 ε | −0.5 ε | 1.6 | no | the joint | refuse |
| 1e11 ε | −0.5 ε | 0.5 | no | the joint | the joint |
| 5e11 ε | 0.4 ε | 0.5 | within the touch | the joint | the joint for `q` 0.6, refuse for 1.5 |
| 17 to 1e10 ε | 0.2 to 0.9 ε | 0.3 to 1.6 | yes | refuse | refuse |

The poses are `a_crossing_inside_a_joints_stretch_is_not_the_joints`
(`crates/geom-brep/src/curve_pair/in_one_plane_rows.rs`), which asserts of the
ellipses only that no cusp that crosses again is its joint alone. So does
`a_leg_folded_back_over_its_neighbour_is_not_the_joint_alone`: of legs that leave
an ellipse's arc at a shallow angle and do not come back, some 50 to 70 in 300
refuse, where the angle is under about 1e-5.

**The cause.** The ellipse arm (`coplanar_ellipses`, `curve_pair/pose.rs`)
subdivides one conic's level on the other, with no use of what the spans' ends
found. Near a touch no piece is certified, and it escalates
(`CoplanarSubSide`, `CoplanarSubTouch`, `TouchSpread`) or does not settle. The
circles' arm divides the found meeting out.

A smooth joint of two ellipse arcs whose bends differ is answered
(`a_smooth_joint_of_two_ellipse_arcs_is_the_joint_alone`), so an egg or a vessel
validates. This is the sharp cusp, and it is loud.

**Closes when** the sound cusps above are the joint alone at `f64` and over a
box, and no cusp that crosses again is.
