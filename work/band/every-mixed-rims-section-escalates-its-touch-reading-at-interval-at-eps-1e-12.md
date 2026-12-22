---
id: every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12
kind: issue
title: Every mixed rim's section escalates its touch reading at Interval at eps 1e-12
status: open
opened: 2026-11-10
priority: P2
cost: M
refs: [the-shared-row-contact-class-is-levered-by-the-edges-length]
---

Filed by the band-mixchain lane (2026-11-10), from R1's re-review of PR 6520.

At the certified scalar at the tightest eps row (`CAD_TOLERANCE_EPS=1e-12`), an ordinary rounded plate refuses to fillet: the rectangle `[−1, 1] × [−0.6, 0.6]` with corner radius 0.3, at r = 0.05. So do the off-axis outlines, the barrel and the lattice-drawn plate and mouth.

The refusal is `Op { "surgery contact edge", Certification(Escalated { Transversality, shared_row_touch }) }`, raised at each junction's section. The reading is `geom_brep::row_contact`'s touch bound, the sine of the two bands' normals levered at the edge's extent. It encloses about `[0, 4e-12]`, inside that row's band, so it decides neither Touching nor Crossing.

The same rows build at Interval at eps 1e-9 and 1e-6, and at `f64` at every eps. The geometry is exact: both bands contain the section and share its normals.

The lever is the one `work/select/the-shared-row-contact-class-is-levered-by-the-edges-length.md` asks about. A touch bound levered on a length that does not shrink the enclosure with the band would decide here.

Pinned both ways by `crates/sweep/tests/band_closed_mixed_chain_shapes.rs::tightest_interval` / `assert_touch_escalation`: at Interval at 1e-12 every mixed-rim row must refuse with exactly this escalation, and everywhere else it must build. Closing this row flips that pin.

- 2026-11-10 — evidence from the band-openmix lane: where a junction's straight link runs off the axes, the section refuses earlier at the same row (Interval, eps 1e-12). Its admission as the shared row of the two bands (`geom_brep::analytic_shared_row`) does not certify, and the carve refuses `UnsupportedGeometry` "a junction's section does not certify as the shared row of its two bands", before the touch is read. Measured on a closed rim with lines at ±30° (a teardrop with its point rounded at 0.3, r = 0.1), so the closed carve does it too, and on the open teardrop, which is pinned so (`crates/sweep/tests/band_open_mixed_chain.rs::assert_shared_row_unadmitted`). A rounded rectangle with radius-1 corners still reaches the touch escalation.
- 2026-11-11 — more evidence from the band-openmix lane (PR 6810's fix pass): the L-plate's open run turned 30° off the axes refuses at Interval and eps 1e-12 earlier still. A contact edge's certificate stalls on the cylinder's rung-3 reading, `Op { "surgery contact edge", AnalyticRung3(Stalled { Cylinder, Indeterminate [0, 2.6e-12] }) }`. It is pinned so (`band_open_mixed_chain_shapes::a_turned_l_plates_run_builds_at_interval`, `assert_contact_escalation`), and builds at f64 and at Interval at the other eps rows.
- 2026-11-17 — evidence from the band-stripfru lane: the chamfer's mixed chains (a strip and a frustum meeting along the generator between their feet, a plane–cone shared row) refuse at Interval at eps 1e-12 earlier than the fillet's, at the section's admission, on axis-aligned outlines too: the rounded plate (turned or not) and the L-plate's run refuse `UnsupportedGeometry` "a junction's section does not certify as the shared row of its two bands". The teardrop and the four-arc barrel escalate earlier still at a contact edge's certificate: its carrier's residual on a band (`SurfaceResidual`, `carrier_on_surface_2`, enclosing about `±1.1e-12`), or, on the teardrop at s = 0.14, its rung-3 reading on the cone (`AnalyticRung3(Stalled { Cone, [0, 1.2e-12] })`). They build at Interval at eps 1e-9 and 1e-6 and at `f64` everywhere. Pinned so (`band_closed_mixed_chain::chamfer_row`, `band_open_mixed_chain::chamfer_run_row`, `band_closed_mixed_chain_shapes::chamfer_plate_row`, each through `assert_chamfer_unbuilt_at_the_tightest`); closing this row flips those pins too.
- 2026-11-17 — evidence from the band-reach lane (PR 7078): the all-three mixed corner's inset fillet refuses the same way at Interval at eps 1e-12, at a section where a band meets the torus link: `band_mixed_corner::inset` (boss 1 tall) and the boss 0.25 tall refuse with `shared_row_touch`, while the boss 0.5 tall builds. The reach clears all three. Each chamfer builds. `band_mixed_corner_reach::the_short_and_close_witnesses_build_at_their_closed_forms_at_interval` pins the 0.25 boss both ways.

**Since PR 7131 (GREEN U12, 2026-11-23).** In nightly 44989234943, all six mixed-chain rows refuse earlier than this row's escalation, so the `assert_touch_escalation` pin goes red. They refuse `UnsupportedGeometry` ("a junction's section does not certify as the shared row of its two bands", `blend/surgery.rs`, where `analytic_shared_row` answers `None`) instead of `shared_row_touch` escalating. The rows are `band_closed_mixed_chain_shapes::{a_four_arc_barrel,rounded_polygons,turned_rounded_outlines}_fillet_whole`, `band_open_mixed_chain::an_l_plates_rounded_corner_run_fillets_whole_at_interval` and `band_open_mixed_chain_shapes::{an_s_run_of_a_convex_and_a_reflex_arc_builds,two_arcs_in_one_run_build}`. Cause: bracket. 7131's mutant F1X alone turns all six green, and A or F1F alone turns none. The refusal is counted in ONEHOME's `pr-7131s-frame-cost-at-1e-12-is-larger-than-it-counted` (PR 7402's branch until it merges), with probe runs 45083192761 (green at `e4d679d37e`), 45083200534 (red at `9bc9d6517b`) and 45083184695 (mutants). GREEN pins nothing until Ev rules on that count.

**Re-pinned as 7131's cost (GREEN U13, 2026-11-23, PR 7558).** Ev ruled on PR 7505 that PR 7131's frame cost stands. The six rows' 1e-12 pin now states that cost: `assert_touch_escalation` reads the 11 rims `UNADMITTED_AT_THE_FRAME_COST` names (`band_closed_mixed_chain_shapes.rs`) as `assert_shared_row_unadmitted`, and every other rim as this row's `shared_row_touch` escalation. The rectangles at 7° and 90° still reach the touch. Mutant F1X turns the pin red. This row's status is unchanged.

**After ONEHOME's check-1 change (GREEN U13, 2026-11-23, PR 7558).** Re-measured on main after PRs 7323/7349 (probe run 45254555300). Seven of the 11 rims PR 7558 first listed (the barrel, the triangle, the rectangle at 45°, both L-plates, the S-run and the two arcs) no longer refuse ahead of the touch. They reach this row's own `shared_row_touch` escalation again, at hi 2.9e-11 to 4.9e-11 (1.7e-11 to 3.2e-11 under mutant F1X, so the frame cost still widens them, but does not change where they stop). `UNADMITTED_AT_THE_FRAME_COST` now names the four that still refuse unadmitted: the pentagon, the hexagon, the rectangle at 30° and the slot at 30°. F1X turns those into the touch too.

- 2026-11-23 — **Two witnesses build at ε 1e-12 since `onehome/mints-sweep`**
  (PR 7625, which mints the blend's band and patch frames through decided
  doors, keeping a stored axis bit for bit where `Frame::new` re-squared
  it): `band_mixed_corner_reach`'s inset boss 0.25 tall (both its
  fillet rows) and `band_closed_mixed_chain_shapes`' slot at 30°
  chamfered. Both rows now hold them to tier 3 at every ε. And the four
  rims PR 7558 pinned as `UNADMITTED_AT_THE_FRAME_COST` (the pentagon,
  the hexagon, the rectangle and the slot at 30°, filleted) now admit
  their sections and escalate `shared_row_touch` with every other rim,
  as that pin's F1X mutant predicted; the list is gone.

**2026-11-30 — the turned L-plate's contact edges now certify (TANG, PR 7880).** The 2026-11-11 note above no longer holds. Limb 2 frames its twin by the operand's origin and axis alone (`pcurve_cache::limb2_twin`), and that removes the cylinder's `Stalled [0, 2.6e-12]` at the turned run's contact edge: the edge now certifies at Interval at eps 1e-12. The row stops at its section's shared row instead (`UnsupportedGeometry`, "a junction's section does not certify as the shared row of its two bands"). `band_open_mixed_chain_shapes::a_turned_l_plates_run_builds_at_interval` now pins that refusal (`assert_shared_row_unadmitted`); `assert_contact_escalation` is deleted.

Separately, the teardrop's fillet (`band_open_mixed_chain::teardrop_row`) now stops at its arc band's contact edge, on the torus's limb 2 (Stalled, hi about 1.08e-12, pinned by `assert_torus_limb_stalls` to SHELL's `the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding`), ahead of this row's shared-row reading.

- 2026-12-06 — evidence from SPLICE's `splice/torus-composite-about-the-core` (the torus composite posed about the tube's core). The teardrop (`band_open_mixed_chain::a_teardrops_rim_fillets_whole_at_interval`) and the post across a cut (`band_mixed_chain_across_a_cut::a_fillet_band_crosses_a_posts_cut_as_one_face_at_interval`) no longer stall on the torus's touch at Interval and ε 1e-12. They reach this row's shared-row refusal ("a junction's section does not certify as the shared row of its two bands"), and both pin `assert_shared_row_unadmitted` now. Separately, `band_open_mixed_chain::an_l_plates_filleted_run_is_embedded_in_every_pose` is red at ε 1e-12 on main's own sources (measured locally 2026-12-06 with this branch's composite files reverted to main, and on main in hosted probe 47637509413): `BlendRefusal { Fillet, Op { site: "surgery contact edge", source: DescriptionUncertified { edge: Keyed(28v1), error: Escalated { check: Transversality, cause: Indeterminate { margin: Enclosure [0, 1.7347240908605374e-11], predicate: "shared_row_touch" } } } } }`, while the row expects the run to fillet at Interval. The check is `Transversality`, and the reading it escalates on is this row's `shared_row_touch`.
