---
id: a-point-against-a-solid-reports-a-general-route-it-no-longer-takes
kind: issue
title: A point against a threaded body is reported as reading every cell of the thread, which it no longer does
status: open
opened: 2027-01-02
priority: P3
cost: E
---

`solid_contain::face_geo`'s spline arm in `crates/topo/src/solid_contain.rs`
reports `"a point against a solid"` to
`geom::surfaces::screw::screw_took_general_route` for every screw's wall. It no
longer lists the wall's cells there: `ChartCells::of` answers `Uncut` for a
screw's wall, whose one stretch bounds every window of the trim, and
`ChartCells::about` cuts only the cells near the ball that is asked. So the
report comes whatever the reader does.

That leaves the stage unguarded. The screw's tests pass over that one name
(`none_but_a_ray` in `crates/sweep/tests/sections_swept_along_a_screw.rs`), so
one that lists every cell again would pass them. Three comments there and in
the closed row `a-line-meets-a-screw-wall-in-its-flat-section` still say that
the cells are listed for the whole wall.

One way still reads every cell: `about`, where
`geom_brep::screw_stand::screw_rows_near` answers `None`.

Read in the code, and not timed: whether anything else in the stage still
grows with the turns (the trim's chains, which hold each edge of the face, are
the place to look) is not known.

## Done when

The report is made where every cell is cut and nowhere else, `none_but_a_ray`
is gone, and the screw's tests hold a point against a solid to no general
route at one turn and at twenty. `a_reader_of_a_screws_turns_is_seen` then
needs another reader to show that the guard fires.
