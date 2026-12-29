---
id: a-line-spans-gate-is-open-over-a-box-at-the-least-eps
kind: issue
title: A profile's line span is left open over a box of 1e-6 at the least ε, by a margin twice that ε wide
status: open
opened: 2026-12-29
priority: P3
cost: M
---

`profile::Gate::LineSpan` is left open once on the document
`bell_on_a_stepped_rod` (`editor-core`'s
`a_half_ball_on_a_rod_certifies_interval.rs`) at ε 1.37e-12, over a box of ±1e-6 of
the bell's top, enclosed in ±2.23e-12. Over ±1e-9 at that ε nothing is open, nor at
either width at ε 1e-9 and 1e-6. It is the last reading open there.

The top `h` moves two corners of the bell's outline, 1e-6 of it, and the margin is
some 1e-6 of that again. Which segment it is, and where the second order comes from,
was not looked at. A narrower box closes it, so a drive splits the leaf: at this ε it
costs leaves, and no certificate.

**Done** when the wide row asks at the least ε what it asks at the others.
