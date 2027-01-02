---
id: a-loop-whose-corners-part-has-a-rate-that-its-enclosure-misses
kind: issue
title: A sphere or spheroid face's rate misses where its loop's corners part by part of the band
status: open
opened: 2027-01-02
priority: P2
cost: M
---


At `DualInterval` the rate of a face's area and of its flux can leave out the
truth where two edges of its loop end apart at their corner, inside the band,
and one of them or the corner's stored point moves alone. The sphere's reading
charges nothing for such a corner (`sphere_region`,
`crates/geom-brep/src/props/curved.rs`), and a spheroid's face reads its
region by the sphere's.

**Measured** by PR 12453's review, on 60 faces of two sections exactly on
their spheroid, `c/a` from 0.2 to 5, the second section turned 5e-10 about the
axis so that only the corners part. The truth closes the loop by chords
through the stored points, as `SphereLoop::gaps` does.

| What moves alone | area's rate misses | flux's rate misses | by at most |
|---|---|---|---|
| the first corner's stored point | 1 of 60 | 57 of 60 | 3.3e-10 |
| the second's | 0 | 56 | 2.9e-10 |
| one end of an edge | 59 | 59 | 2.0e-9 |
| a whole edge, turned about the axis | 59 | 59 | 1.6e-9 |
| a section or the ratio, the loop kept closed | 0 | 0 | |

At ratio 1 the same loops read as `Surface::Sphere` give the same rates to
4e-15, so the miss is the sphere's own. A miss is as large as the gap, times
how fast what moves does. No value was seen to miss.

Where an edge also stands off its spheroid, what the strip is charged
(`Stretch::slack`) is wider than the miss on most faces, and hides it.

Related: `work/nearpoint/a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings.md`,
an edge off the sphere where this is a corner that parts.

**True when done.** A sphere face's rates and a spheroid's hold the truth of
the loop closed through its stored points, whichever of its numbers moves, and
the *Not yet* marks that link this row are gone.
