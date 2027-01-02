---
id: a-shallow-drawn-legs-end-is-fixed-only-as-well-as-its-pen
kind: issue
title: Where a drawn leg meets a line at a shallow angle, its end moves by the pen's and the heading's rounding over the sine, and no rule says what the step should do
status: closed
opened: 2026-12-25
closed: 2027-01-02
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

**What an `f64` build asks is not asked yet**: a leg whose end rounding
still moves past ε (one from a pen that came by lengths or turns, or one to a
traced line) is built, with no refusal.

The readers of one rule: `editor-core`'s `trace::ray_to`, `profile`'s
`run_to_coordinate` (which forms the quotient and does not ask), `geom-core`'s `least_turn`, and `profile`'s fillet half turn each write
`reach · sine − lever` by hand, with their own arm and their own handling of
zero. `profile/src/path.rs`'s `resolve_taken` forms such a quotient and asks
nothing (by inspection, unsure).

Signed: (LEVER orchestrator)

## Weighed (2026-12-25)

Three designers, four rounds, agreed at the end (reports on
`analysis/design-fork/lever-1225`). An outline is a cache of its program
(DESIGN `[intent.stored]`), so its corners are the ones that the written
numbers give, and what a face or a frame holds is taken as stored. No length
of the present geometry can say how well a pen is fixed, so the rounding reach
is not asked. In order:

1. **The written coordinate is kept.** `at_x` and `at_y` become targets that
   `profile` resolves, and the false "never reaches" goes (PR 11210).
2. **Numbers depend on what was written near them.** Today a pen is held from
   the sketch's origin and is rounded at 600 m on every leg, and
   `UnitVec2::turned_by` multiplies a heading's width at every turn. A pen
   becomes the last written coordinate and the displacement since, and a
   heading one summed angle. In a model, a canal of 8 reaches at 1:10000 at
   600 m goes from 2.2ε off to 0.0003ε, and its enclosure from 9.1ε to 0.003ε.
   This refuses nothing, and needs no answer from Ev.
3. **Then, and not before 2, a question for Ev.** May an `f64` build replay the
   outline at `Interval` and refuse where the end's enclosure passes the
   headroom `(K − 1)·ε`? The two other coherent states are stages 1 and 2
   alone, with the harm below written down, and double-double arithmetic for
   outlines, which refuses nothing. Asked once 1 and 2 stand, with the refused
   class measured on the crate at 1e-9 and at a fine ε. The models put it at a
   run of about a kilometre with no height written on the way, closing at
   1:5000 or flatter, and wider in proportion as ε shrinks.

**The harm that 3 stops**, run on the crate by two of them: a wall whose
corner ends such a leg stands 17ε to 160ε from a block typed against its true
place, and their union is two solids, with no refusal.

**Not cured by any of it:** the leg onto the flat side at y = 600. The step is
exact from the stored numbers. The sketch's frame carries the last place of
600 m (`a-sketch-frame-slid-back-from-600-m-keeps-its-rounding`).

## Closed (2027-01-02)

Stage 1 is built, and the pen of stage 2: a corner is its last written numbers
and the steps since, summed once. Its one summed heading is not: a sum near π
is rounded at π's size. Stage 3 is declined by the orchestrator. The survey is
in `analysis/lever-drawn-corners/README.md`. What is left, and is **not**
cured:

- a shallow leg after long ones is still off in silence, as on main:
  `a-shallow-leg-after-long-ones-ends-past-the-headroom`;
- the leg onto a flat traced side far from the origin:
  `a-sketch-frame-slid-back-from-600-m-keeps-its-rounding`;
- the readers of one rule:
  `a-quotients-rounding-reach-is-asked-by-hand-in-two-places-and-not-at-all-in-three`;
- a heading at `Interval`: `a-heading-at-interval-widens-at-every-turn`.
