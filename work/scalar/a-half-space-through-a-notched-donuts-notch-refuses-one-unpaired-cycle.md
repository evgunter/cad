---
id: a-half-space-through-a-notched-donuts-notch-refuses-one-unpaired-cycle
kind: issue
title: A half space through a notched donut's notch refuses with one essential cycle and no partner
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Seen while the readers of a torus face were run on a donut with a notch
(`notched((0.4, 1.3), 0.9, tol)`, `crates/sweep/tests/a_torus_is_claimed_once.rs`,
2026-12-25, ε 1e-9, with `TorusFaceOutsideItsLoops` taken out so that the donut
finishes). The donut less, or met with, the half space `x ≥ 0.9`, whose plane
runs through the notch, refuses `EssentialCyclesUnpaired { essential: 1 }`
(`crates/topo/src/one_region.rs`, `torus_readings`). The whole donut takes the
same cut.

The plane crosses the tube twice, each time round it, so the piece's torus face
should have two cycles that wind the tube, one of them broken by the notch. One
is read as winding nothing. The donut's face has no seam, which no kernel door
builds, so the first place to look is the joint elements that the cut stores on
such a face. This is not established.

**It refuses, and answers nothing wrong**, and the donut does not finish today
(`a-torus-face-outside-its-loops-is-refused-until-the-at-rest-gate`), so P2.
