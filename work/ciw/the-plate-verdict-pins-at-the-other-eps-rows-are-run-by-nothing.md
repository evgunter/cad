---
id: the-plate-verdict-pins-at-the-other-eps-rows-are-run-by-nothing
kind: issue
title: The tour's plate-verdict pins at ε = 1e-6 and the least ε are run by nothing, so one was wrong for two days and nothing said so
status: open
opened: 2026-12-26
priority: P3
cost: E
---


`tolerance::tests::the_plate_verdicts_hold_their_bits`
(`demos/tour/tests/tolerance.rs`) pins the plate's verdicts at three ε rows. The
gate and `nightly.yml`'s "demos tour suite" run the tour's suite at the default ε
alone, and the nightly's other-ε step runs `demo-tour certified` and one teapot
row. So the 1e-6 pin and the least ε's are checked only by whoever sets
`CAD_TOLERANCE_EPS` by hand.

It has cost something. PR 10173 (`d5a70ea64da`) made a bound hold up to ε short
of it, as DESIGN `[verdicts.bound]` says, and 19 of the 512 sampled plates went
from unevaluated to holding at 1e-6. The new answer is right and the pin was not
taken again, so the row was red at 1e-6 on main from 2026-12-24 until a lane ran
it by hand on 2026-12-26.

The row takes some six seconds alone at an ε, with the suite already built. Run it
in the nightly's step "the tour's certified cells at the other ε rows".
