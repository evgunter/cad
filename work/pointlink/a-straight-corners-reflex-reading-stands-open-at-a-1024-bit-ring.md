---
id: a-straight-corners-reflex-reading-stands-open-at-a-1024-bit-ring
kind: issue
title: Fourteen draws still refuse at SectorRead::Reflex at a 1024-bit ring, straight at every member
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Found by the certification draws (`probe/leaf-draws`, never merge) at ε 1e-9,
with the drive's ladder and its ring attempt at 1024 bits. Of 1,600 draws 14 are
refused with `geom_brep::SectorRead::Reflex` as the first reading open. In each,
the `f64` builds at eight points of the box, both ends among them, all succeed
with the nominal's record whole. Named `<seed> #<index>`:

| operation | draws |
|---|---|
| the split after a subtract | 1 #13, 2 #121, 3 #203, 3 #253, 4 #281 |
| the subtract | 2 #157, 4 #196, 4 #243, 4 #288, 4 #341 |
| the union | 4 #60, 4 #142, 4 #233 |
| the second split | 4 #310 |

The half-widths run from 1.3e-3 to 9.4e-3 m. At 2048 bits as many stand open, so
it is not the coefficient's width alone. The cause has not been looked for.

**Done** when 4 #310 certifies, or this row says why its corner is not straight
as an expression.
