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

## Whoever lifts the cap reads the face's sense in the same change (2026-12-25)

From PR 11121's review, finding 2. `Trim::place` counts a ray's crossings of the
outline and never asks which side of it the face is on. On a chart closed both
ways the face may be the rest of the surface round its loop, and then the
reading says `In` of the hole and `Out` of the face. The cap is all that stands
before it: with `COPIES` at 25 the review read `In` for a point in the hole and
`Out` for three in the rest, and the census had **no finding** for a rest and an
opposed patch elsewhere, which share an area. The path is `one_record_overlap`
(`crates/topo/src/census.rs`), which goes on from the region door's
`RestOfSurface` to the faces' own reading.

No finished body gets there today: check 6 refuses a spline's rest
(`CurvedSenseInverted`), rightly or not.

Other readers that take a spline face's trim for the face:

- the mesher's spline arm, whose doc says that it takes the polygon's
  orientation unchecked (`crates/mesh/src/trimmed.rs`): on a rest it would mesh
  the hole. Read, not run;
- `farthest_inside` and `none_within` (`crates/topo/src/spline_region.rs`), the
  ray test in `crates/topo/src/solid_contain.rs` and
  `crates/topo/src/boolean/slit.rs`: found by a search for the trim's users, and
  not read for this.

**Owed with the cap:** a row with a rest on such a chart, a point in its hole
reading out and one in the face reading in. The ring of
`crates/topo/tests/the_rest_of_a_closed_surface_is_no_chart_region.rs` is such a
spline.
