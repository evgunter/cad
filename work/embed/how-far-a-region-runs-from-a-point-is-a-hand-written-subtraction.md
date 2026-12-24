---
id: how-far-a-region-runs-from-a-point-is-a-hand-written-subtraction
kind: issue
title: How far a region runs from a point is read from the world's origin and the point's own height subtracted by hand, in some twenty readers
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10538
priority: P1
cost: M
branch: embed/a-covers-range-is-read-from-a-point
---


`Cover::range_along(dir)` (`crates/geom/src/cover.rs`) bounded `x · dir` over a
region with `x` read from the world's origin, and nearly every reader wanted
how far the region runs from a point `p`, so it took `p · dir` off afterwards.
Two numbers as large as the distance out are rounded and then taken from each
other: the length is out by that distance times the width of `dir`. Where
`dir` comes from a short piece its width grows as the piece shrinks, and a run
between two section edges half a metre off the origin read nothing
(`a-run-between-two-section-edges-reads-nothing-off-the-origin-however-far-it-is-cut`).
Each new reader copied the subtraction (`curve_face::pose::lies_in_plane`
and `draft::turned` did while this was being built), and `near_run::Chord::curved` held three
readings of one length, each brought in to mend the one before.

**The mend.** The reading takes the point, `Cover::range_along(p, dir)`, and
each kind of cover takes `p` off its stored points (a control point, a centre,
an apex) before it reads them along `dir`. `Cover::support_from(p, dir)` is one
end of it. The door that read from the origin is gone, and
`extent::cover_range_from`, which subtracted on its callers' behalf, with it.
`Chord::curved` reads that range alone where a piece's rate does not certify.

**The same shape through a box or a span** (searched: a `box_in`, a `support` or
a span whose reader takes a point's height off later, the first two found by the
review of PR 10538): `shell::cover_box_in` and `locus::Section`'s extents took a
box in a frame's rows and then a point's height; `solid_contain::FaceReach::past`
took the point asked about off a span read once; `separating::apart_by` read two
items from the origin along the chord between their anchors, whose width grows
as the two come together. Each now reads from a point beside the region.

**Who still reads from the origin**, and says so: a comparison of two regions
along one exact direction (`clearance`'s `Hull::support`), a
plane held as `(n, c)` (`offset_axial::supports_scope`), and coordinates
(`Cover::box_in`, `Cover::support`, the session box).

**What it does not reach.** An arc held at its centre still adds its radius to
the centre's height, so its rounding is the direction's width times the radius,
not the arc's own length; and a patch's centre, a slab's or a wall's axis
origin and a frustum's apex can stand far off the region too
(`a-covers-range-is-rounded-at-its-pieces-stored-point-however-far-off-the-region-that-stands`).

| row | red with |
|---|---|
| `geom::cover::tests::range_from_rows::a_covers_range_from_a_point_holds_it_and_is_as_tight_far_out` (17 covers, at `f64` and `Interval`, at the origin and 1e3 and 1e4 out) | any kind read from the origin and the point's height taken off; a kind that leaves the point out |
| `geom_brep::extent::near_run::rows::an_edge_is_parted_from_its_own_curve_run_on_however_far_out` | the range read from the origin; a piece run back by its own length |

**Review tier: single, full, letter M** (EMBED orchestrator, before the build).

**Measured (2026-12-24).**

- `Chord::curved`, against PR 10420's reading: the row's six curves, each at four distances out, take the same
  cuts. Of 2,898 random pairs, half of them an edge against its own curve run on
  past a gap, 2,893 take the same cuts, 2 fewer and 1 one more, and 2 fall short
  of PR 10420's low end, ten thousand units out with the edges under a nanometre
  apart. The rate test stays: without it 301 fall short.
- A run of 40 cuts between two splines of 400 spans: 65.5 ms, against 91.9 with
  PR 10420's reach and 65.5 before it. Of 60 spans, 17.9, 21.5 and 17.9.
- The tour's 84 bodies: the same verdict on each. Four take up to five more
  splits in some 1,900. The questions' time in all is 303 s against 330, on a
  shared box.
- Three rows moved, none on a bound that got looser. In two a pair held in the
  band is refused at the band or at its bracket's budget by the bracket's last
  digits, and the rows now take either
  (`a-pair-in-the-band-is-refused-at-the-band-or-at-its-budget-by-the-brackets-last-digits`).
  `step-import`'s leaning top stood 0.99999999999992 ε off by its own numbers and
  was read as 1.0000000002: the fixture now stands off the edge.
