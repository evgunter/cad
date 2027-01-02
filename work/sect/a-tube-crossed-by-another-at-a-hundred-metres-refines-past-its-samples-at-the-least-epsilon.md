---
id: a-tube-crossed-by-another-at-a-hundred-metres-refines-past-its-samples-at-the-least-epsilon
kind: issue
title: Two half tubes of radii 100 and 60 m that cross refuse RefinementExhausted at ε 1.37e-12 since PR 11224
status: open
opened: 2026-12-29
priority: P1
cost: M
---

At ε 1.37e-12, the least the kernel is run at, the section of two spline half
tubes refuses `RefinementExhausted` at 20,000 samples, `Stalled`, and read
before PR 11224. By bisection over main's first parents, that merge
(2db5e2c2fe7) is the first to refuse. At 1e-9 and 1e-6 the pair reads.

**The pair.** A half tube about `z` is the degree-(2, 1) net of two quarter
arcs, knots 0, ½, 1. The first has radius 1 and `z` from −1.5 to 1.5. The
second has radius 0.6 and `z` from −1.7 to 1.7, turned 1.57 about (0.02, 1,
0.03) and moved by (0.03, 0.09, 0.05). Both are then scaled by 100. It refuses
so in four placements: as drawn, turned π/4 about `y`, 0.7 about (0.3, −0.5,
0.81), and 1.9 about (0.9, 0.2, −0.4).

In a fifth (2.6 about (−0.35, 0.6, 0.7), moved by (3, −2, 5)) it refused by a
seed outside the domain, which is
`a-crossing-settled-again-past-its-side-refuses-the-section`'s.

Not looked for: which bound stalls. An ulp of 100 m is 1.4e-14 m, a hundredth
of this ε.

## Done when

The pair reads its section in all five placements at 1.37e-12, or it is shown
that no `f64` fit at this size holds that ε, and the refusal says so.
