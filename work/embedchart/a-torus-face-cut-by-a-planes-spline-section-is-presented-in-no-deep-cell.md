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

## Four more tests stop here on the gate

The landing census (`probes/landing-census/causes.tsv` on
`embedgate/landing-census`) classes four slow `sweep` tests with the rods:
a torus face, a plane face, their fitted section edge, `Departure`, at the
same exit as the rods' first bodies.

| test | on the gate |
|---|---|
| `germ_coplanar_conic::every_op_refuses_or_answers_its_closed_form` | 84 s, the cheapest to ask |
| `germ_interior_oval::the_corner_bar_builds_its_lenses` | 438 s |
| `germ_torus_doors::subtract_and_intersect_reach_the_doors_union_does` | 497 s |
| `germ_plane_torus_frame::the_donuts_corner_bar_builds_at_its_end_squares` | past 600 s |

All four also log a pair stuck together at the root with the torus face
`Structural`, at `graph_read`'s return for a reflex corner.
`spline_spiric_operands::a_poke_into_the_cavitys_torus_band_builds` stops
near it, at another line of `injective.rs`. Three tests of a plane and a
torus were not traced and may belong here:
`germ_plane_torus_frame::a_band_pose_under_the_tubes_top_…`, and
`section_end_poses`'s `a_torus_section_read_square_…` and
`the_torus_square_lever_…`.

**On main too, and cheap there** (`67ed984786`, `clearance::embedded` of
each result, ε 10⁻⁹, depth 40, 65,536 pairs, the edge readings held). Of
`germ_coplanar_conic`'s nine bodies the three of "outer equator arc in the
box top" refuse, and the other six read `Embedded` in under half a second.
A repair can be tried on these three:

| op | refusal | splits | time |
|---|---|---|---|
| `A ∪ B` | `Uncertified { 3v3, 5v1, Edge 16v1, Departure }` | 321 | 2.4 s |
| `A ∩ B` | `Uncertified { 3v1, 7v1, Edge 15v1, Departure }` | 253 | 4.9 s |
| `A ∖ B` | `Uncertified { 5v1, 8v1, Edge 16v1, Departure }` | 305 | 2.4 s |

## Two small bodies end at a corner, not along the section (2026-12-24)

A donut and a box, in common or the box less the donut (20 mm, refused in 4 s),
have this row's refusal: the torus `Local` in the last cells, the plane
presented, the section edge shared. Those cells close on one vertex, where the
box's edge leaves the tube and the section meets the other plane's spiric. The
bodies are on
`a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart`.
A square rod through a donut has four such edges, so its pairs may be the same;
they were not asked again.
