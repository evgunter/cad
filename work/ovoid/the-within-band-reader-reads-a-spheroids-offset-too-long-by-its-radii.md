---
id: the-within-band-reader-reads-a-spheroids-offset-too-long-by-its-radii
kind: issue
title: The within-band reader reads a curve's offset from a spheroid too long, by up to the ratio of its radii
status: open
opened: 2027-01-02
priority: P3
cost: M
---

**A curve well within ε of a long spheroid is not read on it.** The within-band reader (`geom-brep`'s `within_band`, its enclosure stage) gives a bound on the offset that is longer than the offset, by about the ratio of the radii at a spheroid's equator.

Seen on circles level with a spheroid's parallel, whole turns half of ε off at the most, at ε 1e-6 and 1e-9:

| Equatorial, polar | Latitude | Read as |
|---|---|---|
| 1, 1.5 | 0 | 0.75 ε, and lies |
| 1, 1.5 | 1.2 | 0.54 ε, and lies |
| 2, 7 | 0 | 1.75 ε, refused (`KernelLimit`) |
| 2, 7 | 0.5 | 1.55 ε, refused (`KernelLimit`) |

It also keeps an arc within ε refused where its conic's turn is not (`curve_face::pose::lies_past_the_gap`, which asks this reader): at 0.98 of ε, arcs on the 1 × 1.5 and the 2 × 7 stay refused at the equator, and those on a 1 × 0.6 are answered there and refused nearer the pole.

Not traced: whether the bound is the distance between the images on the sphere, scaled back at its most.

## Done when

The bound on a spheroid is the offset to a rounding's order, or the ratio that it may be long by is stated where the reader is, and the circles above read `Lies`.
