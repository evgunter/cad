---
id: the-torus-composite-on-a-long-span-is-anchored-far-from-its-points
kind: issue
title: On a quarter-turn span the torus composite's core anchor stands far from the span's points, so a ring's equators and a fat ring's circles still refuse limb 2's enclosure alone at 1e-12
status: open
opened: 2026-12-06
priority: P2
cost: M
---

Filed by PR 8520's fix pass (SPLICE, from the dual review of the torus composite's re-pose).

**Finding.** The torus composite is posed per span (`geom_core::canonical_form::TorusPose::of`, read by `canonical_composite` and by `CanonicalSurface::piece_rows`). Its core anchor `k` is the span's middle control ratio pushed to radius `R`. That makes the numerator's terms of size `R²r²` only on a span short against the tube. A circle's net is in quarter-turn spans. For such a span the middle control ratio is a control point off the arc (at radius `√2·R` for a degree-2 quarter arc), so `|p|` is about `0.4R` to `0.7R` from `k`. The core pose then buys little over the centre pose. Limb 2's enclosure alone at ε 1e-12 (f64 bound, m; the same at `Interval` stalls):

| ring (R, r), placement | carrier | bound |
|---|---|---|
| (450, 135), origin | outer / inner equator | 2.4e-12 / 2.6e-12 |
| (450, 4.5), origin | outer / inner equator | 1.7e-12 / 1.7e-12 |
| (450, 0.045), origin | outer / inner equator | 1.7e-12 / 1.6e-12 |
| (90, 81), origin | top circle / meridian | 1.1e-12 / 1.3e-12 |
| (1000, 0.01), (5000, −5000, 5000) | outer / inner equator | 3.3e-12 / 3.3e-12 |
| (300, 0.003), (2e4, 2e4, 0) | outer / inner equator | 1.2e-12 / 1.2e-12 |
| (1e4, 1), origin | outer / inner equator, meridian | 4.2e-11 / 4.1e-11, 2.8e-11 |

These bounds were 4e-8 to 1e-6 with the form about the centre. The top circles of the thin rings, and the thin rings' meridians, do certify alone.

**What it holds.** The within-band reader keeps its torus closed forms (the coaxial circle and the meridian, `within_band::closed_form_lies`) because of these rows. Its gate is `within_band::rows::the_closed_forms_answer_where_the_enclosure_alone_refuses`: a census per placement and scalar of the carriers only a closed form reads, and of those neither reads. A fix here empties its torus entries. Then the torus arm of `closed_form_lies` retires.

**Wanted.** A pose whose anchor stands near every point of what it bounds. One way is an anchor per sub-span of the composite's own pieces, posed where `limb2_offset_sup`'s parts are cut, not at the knot span. Another is to cut a long span against the tube before posing it. Either is geom-core's composite.

**Not wanted.** Charging the anchor's distance, or loosening ε.

**At `Interval` the ring walk's halving meets the same width.** On a 100 m by 1 cm ring, a cubic leaving the outer equator at a sine of `10⁻²` (`crossing_parameter_rows::leaving_the_equator`) is refused at `Interval` as a window over the span: `Touch(spline_composite_root_on)`, the stored point reading 5.3e-9 m off. The halving stops where the form's enclosure no longer proves a sign. Its bracket is then wider than the band over the sine, and its middle reads off. At `f64` the same crossing stands 0.0008 zero bands from the residual's root. On the 100 m by 0.1 m ring it is stored at `Interval` at both sines. The posed form's `C` rounds at about `u·R²` (its anchor's squares), and that width is what this row's anchor would also have to shrink. Not measured on main.


## 2026-12-06 — evidence from a parallel fix (SHELL orchestrator)

SHELL dispatched the parent row (`the-torus-composite-bounds-…`) at 07:38Z. It did so before SPLICE's claim reached main, so the same row got a second, independent fix: PR 8531, branch `shell/torus-core-composite`, head `a29f61f2c2`, built on main `58b3cb05` and closed unmerged once PR 8520 landed. Its shape is a different answer to this row's "Wanted". There is no anchor. Each certified torus reader takes the coefficient-wise MEET of two readings of the same quartic: about the centre, and about the tube (`A² + 4R²W²(Z² − r²W²)`, `A = |G|² − (R²+r²)W²`). It covers `canonical_composite`, `implicit_composite`, `piece_rows`, `spline_implicit::curved` and `curve_face::end_root`.

What its reviews measured (one complete, one interrupted when PR 8520 landed):
- Every numerator Bernstein coefficient enclosed the exact-rational value. Tori: thin (5, 0.06), (10, 0.2), (1000, 1), (999, 1); fat (2, 1.5); spindle (1, 1.5); horn (1, 1). Carriers: coaxial, meridian, Villarceau, near-axis and tilted circles, plus rational and polynomial cubics. Frames: the chart frame and a placed, tilted frame.
- With the meet, the within-band reader read Within on 90 of 96 ring cases (8 rings × coaxial/meridian × 3 ε × 2 scalars), against main's 86 of 96, and lost none. That let PR 8531 retire the torus closed forms. The remaining refusals were 1e-12 meridians with b < w (b 2.27e-12, w 3.41e-12).
- The residual was about 4·u·R on (1000, 1). The cost was +20% to +55% per composite call and no measurable change at row level.
- A tube-only mutant survived its oracle row: thin rings do not exercise the centre half. A spindle-apex row is needed for that.

The meet is not posed per span, so it does not depend on the span's length. That makes it a candidate for this row. The branch, its oracle row (`compose::tests::a_thin_torus_composite_encloses_the_exact_form_at_its_rounding`) and the reviewer's exact-coefficient probe are there to take or leave.

## 2026-12-24: at `Interval` the ring walk takes the centre's pose (ONECOPY, PR 10360)

By reading, not measured on the walk: `curve_face::composite::walk` reads its pose from `value_channel`, which is NaN on an enclosure wider than a point, and `TorusPose::of` answers the centre on data that is not finite. So at `Interval` a piece whose rows carry any width is posed by the centre, however thin the ring. `end_root` had the same reading when it first took the pose, and posing it from `geom_core::interval::middle_of` made its rows 6 to 2500 times narrower at the median on rings of `R/r` from 3 to 1000. That is a candidate for the walk's stall above, before its anchor.
