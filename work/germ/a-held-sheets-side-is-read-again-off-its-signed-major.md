---
id: a-held-sheets-side-is-read-again-off-its-signed-major
kind: issue
title: A held sheet's side is read again off its signed major radius
status: open
opened: 2026-12-02
priority: P3
cost: E
---


Filed by GERM's S3c lane (`germ/sizes-s3c`, PR 8043), from the S3c review.

## Measured

`geom::SpindleSheet` holds the side of the axis its `R` lies on
(`SheetSide`), decided where the sheet is minted. No production reader
reads it. Five readers take the side from `geom::meridian_side(R)`, the
unit sign of the signed major radius:
- `geom-brep/src/props/curved.rs` (×2, the meridian's out-direction and
  `torus_meridian_orient`);
- `geom-brep/src/pcurve_cache.rs` (×2);
- `geom-brep/src/pcurve_cache/projected.rs`.

Each sits in an arm the torus and the sheet share. It reads `(R, r)` through
`Surface::revolved_radii` or the or-pattern's own pair, and a torus's side is
`+1`.

The answer is the same. A held sheet's `R` is `±|R|` on its decided side,
`|R|` past the band, so `meridian_side(R)` is that side at `f64`. At
`Interval` the enclosure of `|R|` excludes zero, so it is the point `±1`.
Nothing is decided twice: `unit_sign` is no band decision.

## Owed

Route the shared arms through a side the carrier hands out: `+1` for a
ring, `SheetSide` for a sheet. For example, `revolved_radii` could hand back
the side beside the two numbers. Then `meridian_side` retires or stays as the
reading of a bare number.
