---
id: a-corners-newton-widens-its-bracket-to-a-graze-at-interval
kind: issue
title: At Interval a corner on a conic refuses as a graze where f64 finds it: the Newton's bracket widens step by step
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`analytic_root` (`crates/topo/src/offset_derive.rs`) finds a corner on a moved
surface by a Newton, and carries its parameter `t` as a bracket at `Interval`.
Each step is `t − f(t)/g(t)·d(t)`, with a wide `t` on both sides of the minus,
so the bracket grows instead of closing in. Where a chord moves far it grows
until the sine between carrier and surface holds zero, and the step reads as
a graze (`CornerVerdict::Graze`), though the two cross plainly.

Measured 2026-12-27, a plane that moves across an ellipse at `Interval`: 153
of 1,500 chords read as a graze, each on a sine whose bracket is wide, at the
16th to the 24th step. `f64` finds the root of the same chords. A review of
PR 11527 counted 8,894 of 20,000, over harder chords. Nothing is served wrong:
the offset, the shell and the draft refuse at `Interval` what they make at
`f64`.

**Cure, tried on the same chords:** each step starts from the middle of the
last bracket. All 1,500 are then found. The place is then a point and no
enclosure of the root, so what reads it as one has to be looked at first; the
door already checks that the place lies on the surface (`on_surface`).
