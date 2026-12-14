---
id: a-built-carriers-sense-is-read-at-the-printed-middles-angle-on-a-circles-axis
kind: issue
title: step-import's running_with reads a built circle's sense at param_near of the printed middle, an arbitrary angle where that middle lies on the circle's axis
status: open
opened: 2026-12-14
priority: P3
cost: E
---


Found by CONIC's `conic/axis-nearest` sweep of `Curve3::param_near`'s
readers (2026-12-14). Suspected from the code, not measured.

`step-import` `build.rs` `running_with` reads the built carrier's sense
at `param_at(&built, mid)`, the printed carrier's middle. On a circle,
`param_at` is `param_near(mid, 0.0)`. Nothing checks that `mid` lies on
the built carrier before `decide(STEP_BUILT_SENSE, ..)`. A printed
middle on the built circle's axis, where every point of the circle is
equally near it (`Curve3::equidistant`), reads the angle `0`. The sense
is then decided at an arbitrary point. `on_description` refuses
afterwards, since the gap is large, so the worst case is the wrong
refusal kind (a reversal, or `STEP_BUILT_SENSE`, ahead of the gap
refusal), not a wrong body. **The repair to weigh:** refuse on
`Curve3::equidistant(mid)`, or read the gap before the sense.
