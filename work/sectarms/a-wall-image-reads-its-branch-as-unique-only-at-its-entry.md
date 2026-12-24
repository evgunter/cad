---
id: a-wall-image-reads-its-branch-as-unique-only-at-its-entry
kind: issue
title: A wall's image reads its branch as the one within the band only at its entry: two sheets that meet within the band along the span are not read as ambiguous
status: open
priority: P2
opened: 2026-12-09
cost: M
---



Filed by the `sectarms/one-image-function` lane (PR 7537), from its
second review.

## What

`geom_brep::carrier_image` reads how many sheets of the wall lie within
the band of the carrier once, at the path's entry
(`carrier_image::entry`, `crates/geom-brep/src/carrier_image.rs`): the
all-answers inversion (`geom::NurbsSurface::invert_within`) there, and
`ImageRefusal::AmbiguousBranch` where it answers several feet farther
apart than the band's zero. From the entry the path is followed by
continuation (`carrier_image::follow`), each foot held to the band of
the carrier.

That makes an `Ok` image sound: every foot is the carrier's to the
band. It does not make the branch the only one. Where two sheets of the
wall come within the band of each other away from the entry (a fold
whose gap closes along the span, two sheets that touch), the path stays
on the sheet it entered on and nothing reads the other. The same
carrier on the same wall still has one image, since the entry is a
function of the carrier; what is not established is that no second
image within the band exists.

The module docs say so at the entry's clause ("What the entry's reading
establishes").

## Done when

The image is refused as an ambiguous branch wherever along the span a
second sheet lies within the band of the carrier farther than the
band's zero from the path's foot, or the docs name the stretch of the
span the uniqueness is read on and why that suffices. A row on a fold
whose gap closes to within the band away from the entry.

- 2026-12-23 — P2, unbanded until now: no body is known to reach it, and
  the image it gives is sound.
