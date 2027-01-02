---
id: a-thin-band-of-a-wide-cylinder-reads-its-interval-flux-to-its-rims-own-rounding
kind: issue
title: A thin band of a wide cylinder, and a needle, read their interval flux only to their rims' rounding: 7.2e-3 and 1.65e-7 of the face's area
status: open
opened: 2026-12-24
priority: P4
cost: M
---


Found by the review of `nearpoint/cylinder-axis` (PR 10382, 2026-12-24),
which closed
`an-interval-cylinder-reads-its-anchors-offset-at-the-axis-origins-distance`
with these two widths standing.

## Measured

At `Interval`, over records of
`crates/geom-brep/tests/a_cylinder_face_reads_no_datum_at_a_lever.rs`,
each enclosure holding its 60-digit reference
(`scripts/oracles/cylinder_strip_mpmath.py`):

- a seamless band 1 km in radius and a micrometre high, turned and moved
  600 m: flux about the world origin `7.2e-3` of its area wide, and
  `5.8e-3` about its own vertex. At home, `2e-12`. With the strip read
  (2027-01-02) it is `1.5e-2` about the world origin;
- the needle drum's wall, `r = 10.5e-12` and 1 m high: `1.65e-7` of its
  area wide.

The anchor's offset from the axis is not what they charge: it reads
`4.5e-12` and under `3.3e-16` wide.

## What it is

Inferred from the sizes, not traced term by term. The band's two rims
bound vector areas of `π·R²`, 3e6 m², that cancel to nothing, and each
rim's points round at their own coordinates, about `1e-13` m over a
kilometre of radius. The needle's rims' points round at up to a metre
against a radius of `1e-11`. So each width is its rims' own evaluated
points', and not a datum's lever. No body is known to refuse for it.

## Cure

A pair of rims about one axis cancels by structure, at the level
difference between them, without their points: a band's vector area is
its rims' centres' and turns'. Trace the terms first.
