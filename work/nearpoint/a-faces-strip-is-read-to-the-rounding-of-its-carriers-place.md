---
id: a-faces-strip-is-read-to-the-rounding-of-its-carriers-place
kind: issue
title: A face's strip is read to the rounding of its boundary's carriers, so a small face of a large sphere is known to the radius' rounding
status: open
opened: 2027-01-02
priority: P3
cost: M
---

## What

`[geom-brep.face-anchored.strip]` (`crates/geom-brep/README.md`) makes a
face's flux depend on where its boundary stands off its surface, to the first
order. The boundary's points come from their carriers' records, and round at
the carrier's radius and at its distance from the world origin. So the strip,
and with it the flux, is known to that rounding, however small the face is.

On a sphere of radius `R` the shape term's miss at `f64` is about `u·R` of the
face's area. Measured against 50 digits
(`crates/geom-brep/tests/a_sphere_face_reads_no_datum_at_a_lever.rs`,
`REFERENCES`), for small faces at home:

| `R` (m) | the shape's miss, over the area |
|---|---|
| 10 | 1.8e-15 |
| 250 | 4.1e-14 |
| 1e4 | 5.3e-13 |
| 2e5 | 3.5e-12 |

The `Interval` flux at `2e5` is up to 4.9e-10 of the area wide. A reading that
took the boundary to be on its sphere was 2e-14 of it wide there, and held no
strip. A plane's strip has the same law.

Nothing is wrong: every enclosure holds the real. It is a displacement of the
boundary by a few picometres on a sphere of 200 km.

## What bears on it

- The stand-off `h` is a difference of two lengths near `R`. Read from the
  records without rounding (`geom_core::exact`), as the anchor's own offset is
  (`.shape`), it would be known to its own last digits where the record states
  it: a circle's centre, its axis and its radius.
- The circle's axis is a unit vector only to its rounding, so the points it
  gives stand off by `u·ρ` whatever is done with `h`. A cure has to say which
  points a stored circle has.

## Done when

The stand-off is read from the records without rounding at the radius, or this
row says why a face is known no better than its carriers' points.
