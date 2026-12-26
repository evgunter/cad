---
id: a-spheroids-area-over-a-box-is-wide
kind: issue
title: A spheroid's area over a box of radii is enclosed up to thousands of times the box wide
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Found in the review of PR 11566. `mean_stretch`
(`crates/geom-brep/src/props/curved/spheroid.rs`) reads a spheroid's area
over its sphere face's as one form in which `c/a` stands many times, so
over a box of radii each is enclosed as if it moved alone. The enclosure is
right and wide. At `Sym` over `Interval`, with each radius in a box of
relative half-width `1e-6`:

- the area's width over the relative box times the largest radius squared
  reached 3 200, on an oblate face of 70:1;
- a strip of `1.4e-3` rad of azimuth on radii `(7.6, 13.9)` read `[0.0958,
  0.2382]`, 85 % of its middle, where the sphere's own was 6.4 % wide.

At points (`f64` records read at `Interval`) it is as narrow as the
sphere's to within a small factor. No verdict is wrong: a reader that
decides on the area over a box is undecided where a narrower one would not
be. The face's own width is not read off it.

What would close it: at fixed latitudes the mean grows with `c/a`, so its
values at that box's two ends enclose it in that variable; or a mean-value
form about the box's middle, bounded by the derivative that `Dual64`
already carries.
