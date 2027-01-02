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

## Surveyed (2027-01-02)

Stage 2 is built (`crates/profile/src/path/pose.rs`), **the pen only**. The
heading turns step by step as it did. A heading held as one summed angle was
built too, and came out: a sum near π is rounded at π's size (up to 2.2e-16 rad
at every turn), and a fall divides that by its slope, which put a 10 km outline
at 1:10000 about 190ε off at 1e-9. A ray turned in place keeps a small sine to its own last
place.

**The drawings.** A nearly level outline, folded back every 300 m by two turns
of about 90° and a leg of 1 to 2 m down, in reaches of a tenth of the run
between 10 and 100 m, each fall drawn at random within 30% of the nominal.
Each corner, as stored, is read against the one that its written `f64` numbers
fix, worked at 160 bits. 400 drawings a cell. The program is at
`analysis/lever-drawn-corners/README.md`. No drawing was refused.

**Worst corner, in units of 1e-9 m**, y near 600 m. Near y = 0 every cell of
0.01 or more is the same to about 15%. The corners are the same numbers at
every ε, where the headroom `(K − 1)·ε` is 9000 at 1e-6, 9 at 1e-9 and 0.012
at 1.37e-12:

| Start and run | 1:200 | 1:1000 | 1:2000 | 1:5000 | 1:10000 | 1:50000 |
|---|---|---|---|---|---|---|
| every height, headings by deflection, 0.1 km | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 |
| every height, headings by deflection, 1 km | < 0.001 | 0.0038 | 0.0053 | 0.018 | 0.032 | 0.12 |
| every height, headings by deflection, 2 km | 0.002 | 0.01 | 0.018 | 0.036 | 0.079 | 0.39 |
| every height, headings by deflection, 10 km | 0.021 | 0.091 | 0.18 | 0.47 | 0.96 | 4 |
| height at start and close, 0.1 km | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 |
| height at start and close, 1 km | 0.0011 | 0.0044 | 0.0074 | 0.015 | 0.029 | 0.14 |
| height at start and close, 2 km | 0.0029 | 0.0087 | 0.018 | 0.052 | 0.088 | 0.43 |
| height at start and close, 10 km | 0.046 | 0.099 | 0.23 | 0.62 | 0.99 | 4.8 |

Under 0.001 in every cell: heights with each heading typed afresh as a pair,
and nothing written after the first point. Corners of 0.4 to 1.2 rad with 10 m
legs, 10 km of them: 0.011.

**What passes the headroom:**

- at 1e-6 and 1e-9, **nothing drawn**, out to 10 km and 1:50000. The most is
  about half of it;
- at 1.37e-12, 1 km at 1:5000 and flatter, 2 km at 1:2000 and flatter, and
  10 km at every fall. Nothing at 0.1 km, at 1 km to 1:2000, or at 2 km to
  1:1000.

**The same with main's pen**, rounded at 600 m on every leg. Heights written at
every leg read alike. The other start passed the headroom at 1e-9:

| Start and run | 1:200 | 1:1000 | 1:2000 | 1:5000 | 1:10000 | 1:50000 |
|---|---|---|---|---|---|---|
| height at start and close, 0.1 km | 0.064 | 0.37 | 0.68 | 1.8 | 3.1 | 20 |
| height at start and close, 1 km | 0.11 | 0.36 | 0.8 | 1.8 | 4.5 | 20 |
| height at start and close, 2 km | 0.12 | 0.64 | 1.5 | 2.7 | 5.9 | 33 |
| height at start and close, 10 km | 0.28 | 1.2 | 2.3 | 6.2 | 15 | 72 |

**What the sum buys at `Interval`**, the last corner's widest box, 60 drawings
a cell:

| Drawing | pen and summed heading | pen only |
|---|---|---|
| every height written, 1 km at 1:10000 | 36 | 2.7 |
| the same, 10 km | 2990 | 1570 |
| 40 corners of 0.4 to 1.2 rad, 10 m legs | 0.004 | 51 |
| 80 such corners | 0.018 | 2e7 |

On the drawings with real corners the two are level at `f64`, under 1e-12 m.
A compensated sum in two parts is as good as the pen only at `f64`, and its
boxes are far wider than either (1280ε in the first row).

**Ruled by the orchestrator:** stage 2 is the pen only, with the heading turned
step by step. For `Interval`, one direction held as two readings is a row of
its own (`a-heading-at-interval-widens-at-every-turn`).

**What is left of stage 3.** At 1e-9 and 1e-6 no outline measured would be
refused, so the question is only whether a long, flat outline may refuse near
the least ε.
