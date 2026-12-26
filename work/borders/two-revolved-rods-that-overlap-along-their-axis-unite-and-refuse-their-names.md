---
id: two-revolved-rods-that-overlap-along-their-axis-unite-and-refuse-their-names
kind: issue
title: Two full revolves of one radius that overlap along their axis unite, and the union refuses for a name
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## Witness

Two rods, each one full revolve of radius 1 and height 2 about one axis, the
second one higher by 1. Their union builds and refuses in both member orders,
with the seams at one azimuth or 90 degrees apart, and so do two bored ones:

> name emission failed: no naming rule covers this construction; the recipe and
> its result are sound: edge ... does not lie between two faces as the result's
> incidence reads it, and a seam is named from tw(o)

Through Python at `f64` and the default ε, on main `2fbbdaef7aa` and on PR 11252
alike. The same two rods as extruded circles build in both orders, one body on
that PR.

## Where

`NotTwoFaces` in `crates/editor-core/src/names/emit.rs`, raised by the union's
seam namer in `crates/editor-core/src/names/emit_union.rs`. A full revolve's
wall is one face with a wrap edge, which has that face on both its sides. Read
from the message: the wall that both rods make keeps such an edge, which is no
seam between two parents, and the namer has no rule for it where it is no whole
edge of one member. Not traced.

## Done when

Both orders build with one set of names, wherever the two seams stand.
