---
id: a-spheroids-meridian-in-the-band-is-read-off-its-images-plane
kind: issue
title: A spheroid's meridian in the band is read off its image's plane, and its area four times farther from the truth
status: open
opened: 2027-01-02
priority: P3
cost: E
---

`Stretch::edge` (`crates/geom-brep/src/props/curved/spheroid.rs`) reads a
meridian as the great circle of its ellipse's own frame. The stretch keeps a
plane through the axis, but one that leans off it, or stands off the centre,
by part of the band comes to another plane: the image's leans `c/a` times as
much.

The enclosure holds it, by the strip. At `f64` the measure is up to four times
farther from the spheroid's own than about the image's plane. Against 40
digits, ε = 1e-9, ratios 0.01 to 100, as the worst share of the face's size:

| faces with a closed form | area, this frame | area, the image's | nearer: this, the image's, alike |
|---|---|---|---|
| 26, a side or a parallel in the band | 3.6e-11 | 9.0e-12 | 1, 19, 6 |
| 177, none in the band | 5.2e-14 | 5.2e-14 | 24, 41, 112 |

Out of the band both are at the rounding. PR 12425 had the other frame and put
this one back, since it is a change of every scalar's values and that PR is of
a dual's rates, which are read about the image's own plane.

**True when done.** The closed form reads the image's plane (`Image::axis`),
with `f64` and `Interval` moved by it and no face newly refused.
