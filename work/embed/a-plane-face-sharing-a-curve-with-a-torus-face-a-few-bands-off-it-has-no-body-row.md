---
id: a-plane-face-sharing-a-curve-with-a-torus-face-a-few-bands-off-it-has-no-body-row
kind: issue
title: No body row holds a plane face sharing a curve with a torus face that crosses or touches the torus a few bands beside it, so the torus carrier's Zero::Curve and Zero::Side readings have no must-refuse body
status: open
opened: 2026-12-12
priority: P3
cost: M
---


## Finding

From PR 8652's review (`embed/torus-carrier`, 2026-12-12). The torus
carrier as a separator (`crates/topo/src/injective.rs`, `implicit_of`'s
`Surface::Torus` arm, `Trig::psi`'s torus arm) has no must-refuse body
on its live path: on the bodies it moves, every pair it signs reads the
plane's zero as a `Zero::Curve` (`Departs::At`) or a `Zero::Side`, and
no body row holds a plane face that shares a curve with a torus face and
crosses or touches the torus within a few bands beside it. The review's
mutant `psi0` (`Trig::psi`'s torus arm answering zero) went red on no
body row.

**What blocks a body.** Every plane through a circle of a ring torus is
a meridian plane (it meets the torus in two meridian circles, and beside
each the plane is outside the tube), a parallel's plane or a Villarceau
plane. A plane face sharing such a circle and crossing the torus beside
it must run on across the plane's second circle, and every boolean door
cuts the face there, so the result is valid. Restating a surface of a
valid body (`topo::test_support::restate_surface`,
`Body::with_surface_moved_for_tests`) leaves the face's other edges off
the restated carrier, and tier 3 refuses the body before the embedding
door. `topo::graft_disjoint` shares no edge, so its pairs never reach
the departure arm. What remains is a body built by Euler operators with
a torus face and its chart rows minted by hand, which no fixture does.

**Pinned meanwhile at the pair's reading**:
`injective::torus_carrier_rows::a_plane_cell_whose_zero_curve_is_off_the_torus_is_not_read_as_leaving_it`,
through the production `sign_on` with a `Zero::Curve` cell whose curve
is the meridian moved four escalations off the tube; `psi0` is red on
it. Also a must-refuse row of this arm:
`injective::presentation_rows::a_corner_at_a_vertex_mid_circle_never_certifies_where_it_crosses_the_wall`
(the review's `rate_up` and `rate_far` mutants are red on it).
