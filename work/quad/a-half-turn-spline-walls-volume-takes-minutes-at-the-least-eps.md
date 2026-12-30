---
id: a-half-turn-spline-walls-volume-takes-minutes-at-the-least-eps
kind: issue
title: The volume of an egg's half wall between two edges in one plane takes minutes at the least ε
status: open
opened: 2026-12-29
priority: P2
cost: M
---

An egg on two half walls (cubic half turns, weights 1, 1/3, 1/3, 1), cut along
the two edges between them, comes back as two halves of one wall and one plane.
Release, one half's `measure` at `test_support::pinned_resolution`, on
`splice/pole-split`:

| ε | time | volume against the closed form 2.0740834770 |
|---|---|---|
| 1e-6 | 0.06 s | off 1.5e-4, bound 1.3e-3 |
| 1e-9 | 10 s | off 1.4e-7, bound 1.4e-6 |
| 1.37e-12 | not done in 275 s | |

The same egg cut at 30°, where each half has two part walls, measures in 0.02 s
at 1e-9, off 3e-10 with a bound of 8e-7. One half of a quarter spheroid (a net)
cut at 30° takes 42 s at 1e-9, the other half 0.01 s. No answer is wrong.

Not traced. The slow ones have an edge whose image is a line of the chart at a
parameter that is no dyadic, or run the whole of a half-turn span.

`a_plane_through_a_spline_walls_pole_splits_it.rs` reads its volumes at a micron
for this reason, and `an_egg_of_two_half_walls_…` still takes 26 s.
