---
id: a-window-meters-a-whole-way-by-its-slowest-part
kind: issue
title: A way across a window is metered whole by the window's slowest part, so a point clear of a side on a fast part reads in band
status: open
opened: 2026-12-24
priority: P2
---

## Seen (PR 10869's review, 2026-12-24)

`Trim::arms_over` and `window_arms` (`crates/topo/src/spline_trim.rs`) take
one least arm a channel over a whole window. Where an outline's side lies on
a knot or a seam at which the chart's speed changes, a point on the fast side
reads `InBand` until it clears the band at the slow side's speed. With speeds
of 2.8 and 1.2 m a unit, a point 10.1 or 11 zeros off a side on the seam is
refused, though it is past the band's end. Of 1,188 points posed about the
band on such charts, 36 were refused so at 1e-9, 42 at 1e-6 and 40 at
1.37e-12; at 30 zeros all were decided. It is a refusal, not a wrong answer.

## Owed

Each part of a way metered by the arm of the cell that it crosses, for every
window, through the one reading that `Trim::place` and `Trim::ring_shift`
share.

- The row `a_seam_reads_as_a_knot_where_the_speed_changes`, whose points on
  the fast side then clear at their own speed, on the knot and on the seam.
