---
id: a-plane-does-not-march-against-a-curved-spline-wall-over-a-box
kind: issue
title: A plane's section of a curved spline wall is marched at f64 alone, so over a box no cut across such a wall certifies
status: open
opened: 2026-12-25
priority: P2
cost: H
design: true
---


**What happens.** The section of a plane and a spline wall has no closed form, and `geom_brep`'s section
table marches it. The march runs at `f64` alone. At a box's scalar the section refuses
`SectionError::NoMarch { scalar: "symbolic" }`, so every leaf at every width refuses.

**Where it was seen.** A loft with one curved wall, cut upright or on a slant, and united with a block flush
under it (rows 1 and 4 of `a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does`, which
has the harness). The flat walls of a loft are SECTARMS'
`a-lofts-flat-wall-is-stored-as-a-spline`, and need no march.

**The question** is what a box's certificate is of such an edge: what holds for every member of a curve
that each member would march for itself. Not weighed. P2 by the band's own example (error propagation),
and since the `f64` run of the same cuts leaves readings open
(`work/attempts/a-cut-or-united-lofts-searches-leave-their-prunes-open-at-f64.md`), so this alone certifies
none of them.
