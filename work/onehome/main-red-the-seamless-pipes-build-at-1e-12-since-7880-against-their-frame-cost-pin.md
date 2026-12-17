---
id: main-red-the-seamless-pipes-build-at-1e-12-since-7880-against-their-frame-cost-pin
kind: issue
title: main-red: the seamless pipes build at eps 1e-12 since PR 7880, against their FRAME_COST pin
status: closed
opened: 2026-12-01
priority: P1
closed: 2026-12-01
pr: 7952
---


**What is red.** At ε 1e-12, both slow rows of `crates/topo/tests/a_seamless_pipe_cut_by_an_oblique_plane_measures.rs` are red on main `6f34471d47` and after:
- `a_curved_junction_certifies_across_the_departure_arm`;
- `a_seamless_pipe_cut_by_an_oblique_plane_encloses_its_closed_form_at_interval`.

`FRAME_COST` (`:265`, PR 7402) pins the floor 100 m up the axis in the two tilted frames to stall rung 3 on `ssi_hull_sup` (windows `(2.1, 2.3]e-12` and `(1.35, 1.5]e-12`). Both poses now **build**: `pinned to stall … got Ok(())`.

**Bisect.** First-parent over main, `e3fdefa369` (good: the stall in its window) to `6f34471d47` (bad). The first bad merge is `dc6604a106`, PR 7880 (`tang/tangent-witness-limb2`, "the tangent certificate reads C2 limb 2 for its witness"). Its first parent, `ffd4201c19`, is good. PR 7880 added `geom_brep`'s `limb2_twin`, which frames limb 2's twin by the operand's origin and axis alone. BAND's L-plate note (`work/band/every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12.md`, 2026-11-30) records the same stall gone at a cylinder's contact edge.

**Cause, by mutant** (on main `ee7f3e59f3`, ε 1e-12):
- `limb2_twin` returning `orthonormal_chart(surface)`, the twin limb 2 read before: the `(1, 2, 3)` pose stalls again at hi `2.193467629756736e-12`, PR 7131's measured value.
- `limb2_twin` taking the orthonormal twin's seam `a × (u × a)` (`stated.square().u_ref`) as its reference: the same stall, same bits.
- The surface's raw reference squared about the axis, or limb 2 reading the chart itself: both still build. So the stall was the squared seam's spread at `Interval`, not the frame's choice of reference.

**Fix.** Retire the pin, since both poses build at every ε (1e-12, 1e-9, 1e-6: 7 of 7 rows). `FRAME_COST` is empty, and its doc names the cause and the two mutants that red it. The convergence row reads the kilometre-out pose at 1e-12 again.
