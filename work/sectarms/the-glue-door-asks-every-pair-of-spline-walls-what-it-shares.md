---
id: the-glue-door-asks-every-pair-of-spline-walls-what-it-shares
kind: issue
title: The glue door asks every pair of spline walls what it shares, met or not
status: open
opened: 2026-12-30
priority: P2
cost: E
---

Decisions recorded in one operation at ε 1e-9, B's top at `z = 2 ± 1e-6` over
a box (`1 ± 1e-6` in the last pose), on PR 11582 and on main at `c8c1a1d7fdf`
(735 commits past the main that is merged in there). A is the square
`[−1, 1]²`, `z` from 0 to 1, and every body is a loft with straight walls:

| B | recorded, PR | main | | left open, both |
|---|---|---|---|---|
| `[−1, 1]²`, on A's top | 21799 | 19511 | +12% | 2289 |
| `[0, 1] × [−½, ½]`, on A's top | 5147 | 4426 | +16% | 368 |
| a diamond clear of A, `(1.6, 1.6) ± 1` along each axis | 438 | 54 | × 8 | 23 |

The counts are the unions'; the intersections' differ from main's by the same
numbers. **No more is left open**, so a lane that splits its box where a
decision is open splits no more often than it did. All of these refuse over
a box, on both sides alike.

What is added is `PcurveMintRead::SharedSide` (about seven tenths of it),
`SplineKnownRead::StretchEnd` and `SharedCorner`: `spline_known::add_shared`
probes each edge of one wall against the four sides of the other, for every
pair of faces that the glue door reads. The guard used to ask only the pairs
that it came to, so the walls of two bodies that stand apart cost nothing.

`SharedSide`'s probes are a scan for the image that fits. An edge whose hull is
clear of the other wall's has none, and one such reading for a face pair would
spare the rest.

**Done when** the lofts that stand apart record what they did before, and the
stacked ones within a tenth of it.
