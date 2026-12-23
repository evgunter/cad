---
id: a-torus-face-cut-by-a-planes-spline-section-is-presented-in-no-deep-cell
kind: issue
title: A torus face cut by a plane's spline section is presented in no deep cell, so a rod through a donut refuses Departure at the section
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

`sweep::all germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body`
drives square rods through a donut. Asked `clearance::embedded` (default ε,
`f64`, depth 40, 65,536 pairs), its result bodies refuse at a torus face
against one of the rod's plane faces, along their spline section:

- **on main** `fe3d7c7853`, the first three solids asked (rod 0, `A ∖ B`
  and both solids of `B ∖ A`): `Uncertified { Torus 3v1, Plane 7v5, Edge
  16v1, Departure }` after 886 splits, `{ Plane 9v3, Torus 11v1, Edge 34v1 }`
  after 384, `{ Plane 3v1, Torus 12v5, Edge 29v1 }` after 449;
- **on `embedgate/gate`** `9053a00a6d`, 27 of the 52 asks the test had
  made when it was stopped.

**The pose** of rod 0: seed `CAD_FUZZ_SEED=0x2c1dca6e366f5ef6`, axis through
`p = (1.411892195410401, 0.39524772494576593, -1.1283948076601578)` along
`d = (0.9048523560415684, -0.22421897528240708, -0.3618951020521415)`,
half width `w = 0.019413307842033208`; the donut is `R = 2`, `r = 0.5`.

**What the refusing pair lacks**, on the gate, read at `first_order`'s
exits (`embedgate/runaway-walks`, `RW_TRACE`): in most failed cell pairs
the torus face is unpresented, `Local` where `present_chart_in` takes the
curved presentation and `beside_line` has no answer, while the plane face
is presented (120 to 200 of about 200 pairs a body). In the rest the
plane is `Local` too, at the corner arm's end. Three of the first nine
bodies end at `stuck_together` with no lens instead.

Not traced: why the torus presentation fails at the section (its curve
turning on both chart axes there, or a wall beside it), nor any other rod.
Found by EMBEDGATE's `runaway-walks` lane.
