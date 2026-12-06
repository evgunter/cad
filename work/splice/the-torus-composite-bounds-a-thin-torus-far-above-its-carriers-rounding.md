---
id: the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding
kind: issue
title: The torus's canonical composite bounds a carrier on a thin torus (R/r 19 to 520) at 40 to 800 times the carrier's own rounding: a conditioning limit shared by spline carriers
status: closed
closed: 2026-12-06
pr: 8520
opened: 2026-10-26
priority: P0
cost: M
---



Filed by PR 5728's implementer lane, from the measurements of fork row 203's
fix (the one limb-2 reader framed in certification arithmetic).

**Finding.** With every carrier framed at the operand before it is
expanded (`crates/geom-brep/src/carrier_net.rs` `framed_carrier_net`),
the rows that still refuse limb 2 against a torus refuse as
`AnalyticRung3Refusal::KernelLimit` with a bound 40 to 800 times the
carrier's own enclosure width there, at ε = 1e-12 (and, for the largest,
at the default ε):

| row | R, r (R/r) | bound b (m) | width w (m) | b / w |
|---|---|---|---|---|
| `mate7a_torus_rest::*`, `germ_circle_torus::*` (lily stem) | 5, 0.06 (83) | 2.2e-12 to 3.2e-12 | 2.6e-14 | 80 to 120 |
| `verbs_tubewall_r2_probes::r2_inner_radius_is_the_callers_own_rounding` | 10, 0.2 (50) | 1.1e-12 | 3.0e-14 | 36 |
| `boolean::section_cert::section_cert_rows::*` | (rows' torus) | 9.6e-12 | 6.2e-14 | 150 |
| `verbs_tubewall_r1_probes::*` (outside the session box) | 1300, 2.5 (520) | 5.4e-9 | 7.0e-12 | 780 |

The width is the net's (`CarrierNet::width`), so the excess is the
composite's. The torus's canonical form
`(|p|² + R² − r²)² − 4R²(x² + y²)` (`crates/geom-core/src/spline/compose.rs:1121`)
cancels terms of size `R⁴` to leave one of size `R²r·d`, and the metre
conversion divides by `(m + r)·((ρ + R)² − r²)`
(`crates/geom-brep/src/pcurve_cache/projected.rs:1571`): the bound is
about `u·R²/r` times the composite's operation count (degree 24 for a
circle's degree-6 net, about 100 roundings) over the part's own
rounding. A spline carrier on a torus reads through the same composite,
so it shares the limit.

**Wanted.** A conditioning that does not grow as `R²/r`: the composite
written about the tube's core (`m − r`, the distance from the circle of
centres) rather than about the torus's centre, or a per-span anchor of
the composite at the span's own core point. Either is a geom-core
composite change; neither is designed.

**Not wanted.** Loosening ε; reading the bound at points.

- 2026-11-02 — moved from OFFSET to SHELL by `git mv` when OFFSET merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and OFFSET had fallen far under it).

- 2026-11-02 — PR 6380 (`onehome/run-owns-rounding`) pins one more row
  here: `crates/sweep/tests/session_box_reach.rs`
  `a_bar_cutting_a_large_torus_inside_the_box_builds` (torus R = 700,
  r = 50, R/r 14, about `(0, 300, 0)`, cut by the bar
  `[100, 400] × [200, 400] × [400, 800]`). At ε = 1e-12 its spiric section
  refuses limb 2 as `KernelLimit` with a bound of 8.6e-11 m over 113 m,
  against a carrier enclosure width of 3.9e-12 m (b / w ≈ 22); it builds
  at the default ε and at 1e-6.

**Evidence from `tesslane/one-slit-band` (2026-11-23).** A plate section `[0.3, 1] × [0, 1]` with its corner rounded at r = 5e-4, revolved a full turn about `y` (`sweep::revolve`, `Revolution::Full`; the torus (0.3005, 5e-4), R/r ≈ 600), refuses at ε = 1e-12 with `Op { Certification { AnalyticRung3(KernelLimit { operand: Torus, bound: 1.81e-12, width: 1.89e-15, extent: 0.849 }) } }` (b/w ≈ 960). The same section builds at r ≥ 1e-3 for hole 0.3, and at r ≥ 1e-2 for hole 0.9. It builds at ε = 1e-9 and 1e-6. `crates/mesh/tests/the_one_slit_band.rs`'s revolved row says so when it skips at 1e-12.

## 2026-11-29 — re-banded P1, with a fix shape (TANG orchestrator, from two designers)

TANG's tangent witness now reads C2 limb 2 (`work/tang/a-torus-meridian-rims-span-bound-is-wider-than-the-band.md`), so this conditioning reaches fillet rims too. Two designers measured it:

- **Gain.** The torus quartic `(|p|²+R²−r²)² − 4R²(x²+y²)` rounds at about `200·u·R²/r` once converted to metres (`u` is f64's unit roundoff). On coaxial circles, with exact data: 7–9e-14 at R 1, r 0.2; 5e-13 at R 1, r 0.02; 2.4e-12 at R 5, r 0.1; 6e-13 at R 10, r 2. A transverse coaxial circle reads the same, so Intersection carriers pay it as well. A coaxial cylinder stays at the net's rounding, about 1e-14.
- **Why P1.** By that law, R 1000 with r 1 (a 1 m fillet on a 1 km rim) gives about 2.2e-8 m. That is above the default ε of 1e-9 inside the admitted session box (D4's micron-to-kilometre coverage), so correct geometry is refused at the default ε. This row's own worst case, R 1300, sat outside the box. Extrapolated from the measured law; no km torus was run.
- **Fix shape** (this row's "Wanted", worked by hand, not built). Write the composite in `q = c + p`, with `c` the span's own point on the tube's core. The R⁴ constant then cancels symbolically, leaving `r⁴ − 4R²r²` and `−4r²·c·p`, with quadratic terms of size `R²r²`. The numerator rounds at about `R²r²` and the bound at about `u·r`. Pose it against the origin and axis alone (z = v·a, ρ² = |v|² − z²) with a point-valued anchor, and never read the parameterisation reference `u_ref`: its construction spread re-enters through any frame built on it (the TANG lane removes that spread from limb 2's twin frame).

## 2026-11-30 — the retirement gate of the within-band reader's closed forms (SPLICE)

The pose's `Lies`, the edge certificate's limbs 1 and 2 and the tangent witness now read one within-band reader (`crates/geom-brep/src/within_band.rs`). Its first stage keeps four closed-form readings (a circle coaxial with a torus, a torus meridian, a conic's first-harmonic constant against a quadric, a conic's offset from a parallel plane) only because this row's conditioning makes the enclosure refuse where they answer. This row is their retirement gate, and its acceptance set gains these rows:

- `crates/geom-brep/src/within_band/rows.rs` `the_closed_forms_answer_where_the_enclosure_alone_refuses`: at ε 1e-12, limb 2's enclosure alone refuses `KernelLimit` (`f64`) or `Stalled` (`Interval`) on lying carriers that a closed form reads: the coaxial circle on rings (R 5, r 0.06), (R 200, r 60), (R 90, r 27) at (900, −900, 900), (R 450, r 135) at (500, −500, 500), (R 200, r 1) at (700, 700, −700); the meridian on the first two; the tilted great circle on spheres of 200 m, 450 m and 200 m at those placements; a small circle on the 450 m sphere; and, at `Interval`, a 450 m circle in a plane through (500, −500, 500). The fix passes when the enclosure answers within on each: that row's "enclosure alone" assertions go red, and the closed form it named can retire.
- `within_band::rows::a_thin_rings_villarceau_circle_refuses_at_the_kernel_limit`: a Villarceau circle of the (5, 0.06) ring, which no closed form reads, refuses `PoseRefusal::KernelLimit` at ε 1e-12. The fix turns it into `Lies`.

## Re-banded P0 (2026-12-03, SPLICE orchestrator)

SPLICE's P0 `lily-wall-8-at-1e-12-spends-the-stem-sections-march-on-limb-2-against-the-thin-torus` parks on this row: lily wall 8 at ε 1e-12 spends the torus × spline march on the fitted carrier's limb 2, in band against the stem's thin torus (R 5, r 0.06; margin 1.61e-12 in (1e-12, 1e-11)). That row in turn holds `curved-demo-joins-build` (P0). A blocker inherits the band of what waits on it (`work/README.md`), so this row is P0. The within-band reader's kept closed forms (PR 7923) also name this row as the gate for retiring them.

## Closed (SPLICE, PR 8520, 2026-12-06)

The canonical torus form is posed per span, as the 2026-11-29 section worked by hand, by one function (`geom_core::spline::compose::TorusPose::of`, read from the span's own `f64` control data). Both homes read it: `compose`'s curve composite (`torus_by_span`, in certification arithmetic) and the generic piece rows (`CanonicalSurface::piece_rows`, the ring walk's, which take the pose as an argument). About a point `k` of the core in the span's meridian plane (the span's middle control ratio pushed to radius `R`, an exact `f64` point), `f = (C + 2k·p + |p|²)² + 4R²(p_z² − r²)`, `C = |k|² − R² − r²`. That is the same polynomial, so the `R⁴` constant never enters. On a span short against the tube no term exceeds `R²r²`; `C` carries the anchor's rounding, about `u·R²`, and the metred bound rounds at about `u·R`, the size of the net's own coordinate rounding, rather than at `u·r`. On a quarter-turn span (a circle's) the middle control ratio is a control point off the arc and `|p|` is about `0.4R` to `0.7R`, so the core pose buys less: a ring's equators bound at 1.2e-12 to 4.2e-11 alone at 1e-12 (`the-torus-composite-on-a-long-span-is-anchored-far-from-its-points`, P2, filed). Near the axis (a horn's or a spindle's apex, a fat ring's inner equator) `p` is of size `R` while `q` is small, and the form about the centre has the smaller terms; each span is posed whichever way its terms at its middle point are smaller, pinned by `geom_core` `canonical_rows::tests::each_torus_piece_is_posed_the_narrower_way`. Posing about the core everywhere red the horn and sheet rows of `closed_form_limb2` and a fat ring's meridian in `circle_torus::meridian_rows`. The patch's association (`A² + 4R²(z² − r²)`, `A = |q|² − R² − r²`) measured the same on every row but one, where it was 5 times wider (the 200 m by 1 m ring's meridian: 3.2e-13 against 6.8e-14); `pair_section::spline_implicit::curved` now takes that association.

Limb 2's enclosure alone at ε 1e-12, bound (m), before → after:

| row | f64 before | after | Interval before | after |
|---|---|---|---|---|
| ring (5, 0.06) coaxial | KernelLimit 3.9e-12 (w 3.1e-14) | 9.5e-17 | Stalled | Ok |
| ring (5, 0.06) meridian | KernelLimit 3.2e-12 (w 2.6e-14) | 7.1e-13 | Stalled | Ok |
| ring (5, 0.06) Villarceau | KernelLimit 4.5e-12 (w 3.7e-14) | Ok | Stalled | Ok |
| ring (200, 60) coaxial | KernelLimit 6.5e-12 (w 1.1e-12) | 9.5e-14 | Stalled | Ok |
| ring (200, 60) meridian | KernelLimit 8.6e-12 (w 1.6e-12) | 9.6e-13 | Stalled | Ok |
| ring (90, 27) at (900, −900, 900) coaxial | KernelLimit 2.6e-12 | 4.4e-14 | Stalled | Ok |
| same, meridian | KernelLimit 2.7e-12 | 5.4e-13 | Stalled | Ok |
| ring (450, 135) at (3000, −3000, 3000) coaxial | KernelLimit 1.4e-11 | 2.5e-13 | Stalled | Ok |
| same, meridian | KernelLimit 1.8e-11 (w 3.4e-12) | KernelLimit 2.2e-12 (under w) | Stalled | Stalled |
| ring (200, 1) at (700, 700, −700) coaxial | KernelLimit 3.8e-10 | 1.3e-15 | Stalled | Ok |
| same, meridian | KernelLimit 2.8e-10 | 6.8e-14 | Stalled | Ok |

The spheres' and the plane's rows do not move. The within-band reader keeps its torus closed forms, the coaxial circle and the meridian. Its gate (`within_band::rows::the_closed_forms_answer_where_the_enclosure_alone_refuses`) is now a census, per placement and scalar, of the carriers only a closed form reads and those neither reads. It holds the equators of every ring it reads, the fat (90, 81) ring's top circle and meridian, and far placements at 5 and 28 km. Their retirement waits on the long-span row. Turned around: the thin ring's Villarceau circle (`a_thin_rings_villarceau_circle_lies_on_its_torus`) and `closed_form_limb2`'s R/r 50 Villarceau arc (`a_thin_torus_circle_certifies_through_its_composite`) now certify. Lily wall 8 at 1e-12 moved past its limb-2 stop. Its new stop is SECTARMS' `a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`.
