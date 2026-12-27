---
id: a-block-through-a-lofts-side-refuses-over-a-box-at-a-crossing-against-its-edge
kind: issue
title: A block through a loft's side refuses over a box: whether a crossing stands on its edge reads from zero up to a share of the box's width
status: open
opened: 2026-12-25
priority: P2
---

Group 6 of `boxfinish/a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does`,
whose refusal had no row. Printed with its harness on main 1af34a5644 with PR 11030,
at `Sym<Interval>`, over a sixteenth of each box about the nominal:

| document (united and cut out alike) | box ± | refuses in `Crossing(OnEdge)` over |
|---|---|---|
| frustum | 1e-7 | `[0, 1.77e-9]` |
| frustum | 1e-3 | `[0, 1.77e-5]` |
| curved | 1e-7 | `[0, 2.25e-9]` |
| curved | 1e-3 | `[0, 3.34e-6]` |

On the frustum the upper end is a fixed share of the box's width, 0.28 of its half
width, and the lower is zero. So it reads as the distance between two enclosures of
one place, which no width but the band's own settles. **Not traced**: which crossing
and which edge, and whether the two are one point by construction.

At `f64` the same documents also leave the carrier walk's and the pair walk's
readings open
(`a-cut-or-united-lofts-searches-leave-their-prunes-open-at-f64`).
