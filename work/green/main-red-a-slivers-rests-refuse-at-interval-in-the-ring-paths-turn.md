---
id: main-red-a-slivers-rests-refuse-at-interval-in-the-ring-paths-turn
kind: issue
title: Main red: every rest of a sliver beside an ellipse or a spline refuses at Interval in the ring path's turn (topo slow set)
status: open
opened: 2026-12-26
---


`topo splitting::lens_rest_rows::every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_holds_against_the_closed_form`
(slow set) is red on main at `419a6238219`, ε 1e-9, about 10 s alone, and passes at `e1ade67762`. At `crates/topo/src/lens_fixture.rs:177`,
"the sliver as built, at Interval: splits" refuses `Join(Escalated ..)`, `topo::RingPathRead::Turn` over the enclosure `[0, 1.665]`.

Not bisected between the two. Found by SPLICE's span-lies lane, whose branch fails the same way.
