---
id: pair-section-answers-no-section-for-a-plane-whose-origin-is-infinite-along-its-normal
kind: issue
title: pair_section answers no section for a plane whose frame origin is infinite along its own normal, where every other door refuses OperandNotFinite
status: open
opened: 2026-12-20
---


Found by PR 9607's confirming review (R1, `review/PR-9607/confirm-2.md` on
`oneround/review-march-state-fbbc23f7` @ `f3e911dd6b`, MINOR 1), and the
same on that PR's merge base `0f447bee6e`, so it predates the PR.

**Fixture.** The folded strip of `crates/geom-brep/tests/implicit_chart_section.rs`
(`strip()`), at home or moved by (300.1, −520.7, 700.3), against the plane
`z = 0.35` with its frame's origin `z` replaced by `+inf` or `−inf` (normal
`+z`). `pair_section(..)` then `read_whole(..)` returns
`Components::Counted` with no component. Every other door refuses the
same plane `OperandNotFinite` (`plane_nurbs_ssi`,
`ImplicitSection::of(..).all()`, `ImplicitSection::read_about`), and
`pair_section` itself refuses `DegenerateOperand` for `z = NaN` and for a
poisoned `x` or `y`.

**Where.** `crates/geom-brep/src/pair_section/spline_implicit.rs`:
- `height` (l. 422–432) reads `(p − origin)·n`; with the origin infinite
  along `n` every height is `∓inf`, not NaN.
- `hull` (l. 384–399) refuses only a height that `is_poison`, which at `f64`
  is NaN alone (`crates/geom-core/src/real.rs:3030`). Every height is then
  decided on one side, and the hull reads `Apart`.
- `classified` (l. 753–754) answers `Counted(Vec::new())`, no section,
  without having read the operand as finite. A poisoned `x` or `y` is
  refused only because `(c − inf)·0` is NaN.

So an operand that is not finite is answered as geometry. Whether the fix is
a finiteness check on the plane's frame in `SplineImplicitPose::served`
(l. 260), as the other doors make, or a hull that refuses a height that is
not finite, is the fix's call.

## Done when

`pair_section` refuses a plane whose frame origin is not finite on any axis,
`±inf` along its normal included, typed and before the hull; and a row runs
the fixture above at `z = +inf` and `z = −inf`.
