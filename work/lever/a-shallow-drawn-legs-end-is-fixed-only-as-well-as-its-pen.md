---
id: a-shallow-drawn-legs-end-is-fixed-only-as-well-as-its-pen
kind: issue
title: Where a drawn leg meets a line at a shallow angle, its end moves by the pen's and the heading's rounding over the sine, and no rule says what the step should do
status: open
opened: 2026-12-25
priority: P1
cost: H
design: true
---

Found by the review of PR 11210 (`lever/trace-reach`, probes on
`lever/trace-reach-review` at 6729a002da). A step that ends where the
heading meets a line (`line_to(at_x)`, `line_to(at_y)`, `line_to(on_trace)`)
places its end at a quotient by the rate at which the heading crosses that
line. All figures at ε = 1e-9 and `f64`.

- **On main, `at_x`/`at_y` refuse by a squared slope.** 0.1 m rising 10 µm,
  and 1 m rising 10 µm, are refused "the heading never reaches the
  coordinate", which is false. PR 11210 cures the reason, and has to say
  something about shallow legs in its place.
- **Asked at the run's rounding reach** (the PR's first head), a leg is
  refused where `max(|to|, |from|, len) / rate` passes it. That refuses falls
  that people draw, and that main builds exactly: 1:5000 over 900 m, 1:10000
  over 500 m, 1:5000 over 100 m at elevation 600 m (0.09ε off). A direction
  typed as two numbers has a relative rounding, and does not move the end by
  a roundoff over the rate.
- **It also builds what is misplaced.** Where the pen was itself computed
  from long pieces (900 m up and back), a 1 m leg at slope 1e-6 ends 23.6ε
  from the corner that the written numbers give, and at 5e-7 47ε. The pen's
  present coordinate does not show what it was computed from.
- **`line_to(on_trace)` asks nothing**, on main too. A 1 m leg onto a flat
  side at y = 600 ends 1.1ε off at slope 1e-4, 11ε at 1e-5, 114ε at 1e-6 and
  1136ε at 1e-7.
- **At `Interval`** some of these documents refuse in a later extrude, in
  words that call it a kernel defect.

The readers of one rule: `editor-core`'s `trace::reach` and `trace::ray_to`,
`geom-core`'s `least_turn`, and `profile`'s fillet half turn each write
`reach · sine − lever` by hand, with their own arm and their own handling of
zero. `profile/src/path.rs`'s `resolve_taken` forms such a quotient and asks
nothing (by inspection, unsure).

Signed: (LEVER orchestrator)
