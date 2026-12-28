---
id: a-point-query-on-a-spline-chart-closed-both-ways-stops-on-its-work-cap
kind: issue
title: A point query on a spline chart closed in both channels stops on its work cap wherever the point is
status: open
opened: 2026-12-24
priority: P2
---

## Seen (PR 10869, 2026-12-24)

`Trim::place` answers `Near(Stopped(Work))` on a trim closed in both
channels, for every point tried, on the seams and off them. The charts were
flat ones with both periods stated: no spline torus was built. The refusal
is typed, and no wrong answer was seen.

`Trim::copies` (`crates/topo/src/spline_trim.rs`) reads the query at every
whole number of periods that can bring it onto the outline, and refuses when
there are more than `COPIES` (9) pairs. `periods_onto` gives one spare number
at each end of each channel, so an outline well inside one period already has
about four a channel, sixteen pairs. A ring's place on the same trim is read
(`Trim::ring_shift`), since it does not go through `copies`.

## Owed

A point placed on a chart closed both ways. Either the cap is put on the
copies whose box meets the outline's reach, the spares dropped first where
they do not, or the cap allows for two closed channels. The cost of a query
on a chart closed in one channel stays as it is.

- A row on a chart closed in both channels: a point in, a point out, and one
  in the band, on the seams, at their corner and off them. The cases closed
  both ways of `a_point_on_a_closed_charts_seam_reads_as_it_does_off_it`
  skip `place` until then.
