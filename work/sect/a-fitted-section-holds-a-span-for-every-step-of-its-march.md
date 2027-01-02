---
id: a-fitted-section-holds-a-span-for-every-step-of-its-march
kind: issue
title: A fitted section curve holds a span for every step of the march that found it, about twenty times what its certificate needs
status: closed
opened: 2026-12-24
priority: P1
cost: H
branch: sect/fitted-spans
closed: 2026-12-25
pr: 11224
---


Found on 2026-12-24 by the designers who weigh
`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`.
Every answer they weigh needs this one for the pairs that keep a fitted
section (a torus or a spline with almost anything), so it does not wait for
that question.

## What

`fit_branch` and `fit_loop` (`crates/geom-brep/src/ssi.rs`) interpolate a
cubic through every point of the march and make every point a knot. The
march's step rule (`SSI_STEP_DEVIATION`, `ssi/march.rs`) is a Taylor
remainder bound aimed at 0.02 ε, so one number does two jobs: how densely to
sample while the curve is followed, and how the curve is stored.

Every certificate and every later reader pays by the span: the tube, the
images on both faces, the edge's contact, the side reading, the feet. On
ball ∪ rod each loop holds 994 cubic spans, and those readers are nearly all
of the operation's 27.1 × 10⁹ instructions.

## Measured

A throwaway build that replaced the closed-loop fit alone, with every
certificate running as today at the same ε, on one thread, whole process
(callgrind):

| | spans a loop | 10⁹ instructions |
|---|---|---|
| ball ∪ rod, today | 994 cubic | 27.1 |
| ball ∪ rod | 270 cubic | 8.2 |
| ball ∪ rod | 64 quintic | 3.6 |
| ball ∪ rod | 48 quintic | 2.9 |
| ball ∪ stub | 96 quintic | 21.4 → 5.0 |
| two crossing cylinders, radii 0.5 and 0.3 | 96 quintic | 36.8 → 6.6 |
| ball ∪ torus | 96 quintic | 33.7 → 7.7 |

At ε = 1e-11 ball ∪ rod holds 3,143 spans and takes 7.6 to 8.4 s, and 0.56 s
at 128 quintic spans. A cubic's spans grow as ε^(−1/4), a quintic's as
ε^(−1/6). The probe is `probe-B.patch.txt` under
`analysis/design-fork/sect-ball-cylinder-latency/` on the branch of that
name. It spread its spans evenly from a count given by hand, and it is no
code to build on.

## What the fix has to be

- **Following a curve and storing it are two things.** The march's points
  are evidence, and are dropped after the fit. The stored spans come from
  the curve's shape and the tolerance.
- **The fit places its spans by measured miss**, at `f64`, against both
  surfaces between the knots: a span that misses is halved, and the rest are
  left alone. It aims well inside ε, since later readers compare the curve
  with other faces at the band. A near-tangent pose was seen undecided when
  the fit used most of ε.
- **Where the certificate refuses a span, that span is halved.** Today a
  sample is added.
- **One rule for every fitted curve**: loops, open arcs, a branch that ends
  at a node, and the images on spline walls, which take their knots from the
  carrier.
- Parameters come from the dense samples' arc length. Chords between a few
  points far apart are too rough for a quintic.
- **No certificate changes, and none is weakened.** They judge whatever
  curve arrives. A pose that certifies today and refuses after is a
  regression. So is one whose stop is no longer `Met`, or that a caller can
  no longer refine as far, or only at more work than main.

Open, for the lane to measure: the degree (5 looks right, and 7 was no
faster), how far inside ε to aim, and whether an edge that a file stated or
a caller supplied is to be left as it is (it is: only the kernel's own fit
changes).

## Text that goes with it

`crates/geom-brep/README.md` calls the closed form of a fitted loop "periodic
cubic" (C1, and C11 in other words) and says in C3 that more *samples* go
only where the certificate asked. The degree and what is added are details,
and are re-worded with the code. C1 gains no new rule here: whether a fitted
curve's size is a rule of the design is asked of Ev with the parent
question.
