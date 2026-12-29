---
id: a-side-that-holds-part-of-a-lofts-corner-edge-refuses
kind: issue
title: A flat side that holds part of a loft's straight corner edge refuses the union and the loft less the tool
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-29
branch: sectarms/a-loft-splits-by-a-plane
pr: 12272
---

Found by the review of PR 11583. A tool with the triangular section (0, 0),
(3, 3), (0, 3) holds part of the corner edge at x = y in its slanted side:

| Loft, square half-widths at z | Tool's z | Union, loft less tool |
| --- | --- | --- |
| 1, 1.5 at 0, 2, degree 1 | 0.5 to 1 | `EdgeInFace { SplineFace }` |
| 1, 1.4, 1 at 0, 1, 2, degree 2 | 0.5 to 1.5 | `EdgeInFace { SplineFace }` |

The same at eps 1e-6, 1e-9 and 1.37e-12, and in both orders of the union. It
builds where the tool runs on past the rim.

Read, not traced: the corner edge carries a spline, also where it is straight,
and `chart_beside` (`crates/topo/src/boolean/slit.rs`) reads no spline carrier.
Its control points all lie in a plane that has the wall on one side.

## 2026-12-29: closed

The reading was right. `chart_beside` reads a spline carrier now where a
plane holds its control points: the plane through their chord and the
farthest of them, or the pencil about the chord where they all lie on it.
Both poses build in both orders at eps 1e-6, 1e-9 and 1.37e-12, at the
volumes of the closed forms
(`crates/sweep/tests/a_block_whose_side_holds_part_of_a_lofts_rim.rs`).

A loft that turns has walls that twist at its corner edge, and some of its
answers stop at a later reading
(`a-block-on-a-turned-lofts-corner-edge-refuses-in-one-operand-order`).
