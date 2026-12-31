---
id: a-join-reads-its-long-edges-declared-range-off-the-short-piece-it-kept
kind: issue
title: An edge joined from a piece some √ε long and one some metres long refuses as uncertified: its declared range is run on from the short piece
status: open
opened: 2026-12-29
priority: P1
cost: E
---

## Pose

At ε 1.37e-12, `y` from the touch: a post of radius 1.0 m, seams at 0, `z` from −3 to 3,
kept over the plane `z = 2y`, and a stub of radius 0.5 m inside it, seams at 0.7, `z` from
−`h` to 0, `h` = 1.19e-7 m. They touch along the ruling through the origin, which is the
post's own seam.

`A ∪ B` refuses `Euler(DescriptionUncertified)`: `MappedSource`, sample 0, 2.794e-9 m. So
does `A ∖ B` for a post of radius 0.6 m kept over `z = 0.3y` and a stub of 0.5 m outside
it. In 1,944 operations on such poses at that ε, 55 refuse so, every one with the post's
seams at 0 and `h` at 1.2e-7 or 9.5e-7 m; none at 1e-9 or 1e-6.

## Cause

`joined_spec` (`crates/topo/src/edge_join.rs`) restates the kept edge's declared range over
the joined span as `mc.restrict((a − t0) / span, (b − t0) / span)`, `span` the kept edge's.
Where the kept piece is the short one, that extrapolates: the ends' rounding is divided by
`h` and multiplied by the joined length.

| ε | `h` | miss | miss × `h` |
|---|---|---|---|
| 1.37e-12 | 2^−23 | 2.794e-9 | 3.33e-16 |
| 1e-11 | 2^−22 | 1.397e-9 | 3.33e-16 |
| 1e-10 | 2^−20 | 3.492e-10 | 3.33e-16 |

3.33e-16 is the 3 m of the joined edge at one unit roundoff (1.11e-16). The curve is right,
and only the record of where it came from is off. Read from the code and the numbers; no
cure was tried.

## Shape of a cure

Restate the declaration of the longer piece, or of whichever holds the far end best, over
the joined span. The certificate that refuses is right to.

## Done when

The poses above give their volume at 1.37e-12, both orders, and a join's declared range is
off by the joined length's rounding and not by its ratio to a piece.

