---
id: a-loft-whose-walls-pass-through-each-other-between-its-sections-ships
kind: issue
title: A loft whose walls pass through each other between its sections is built and passes tier 3
status: open
opened: 2026-12-28
priority: P0
cost: M
---

## Finding

**A loft builds, and passes tier 3, on a body whose walls pass through each
other by up to 0.16 m.** Both sections are simple polygons and only the ones
between them cross themselves. Nothing on main asks: tier 3 reads a loft's
walls edge by edge, and main's finish does not ask whether the boundary is
embedded.

The body is a row's fixture: `fold_at_a_struts_end(1.0, [100.0, 1e3], bands)`
at `bands` 0.2 and 0.5, in
`crates/sweep/tests/a_lofts_turns_against_its_slices.rs`, asked by
`a_fold_within_a_band_of_a_struts_end_is_its_vertexs`. The row reads how a seam
turns, expects `loft_body` to return `Ok`, and does not ask whether the body is
sound.

- **Foot**, `z = 0`: (−98, 0), (2, 0), (2, 2), (−103, 2), (−98, −1).
- **Head**, `z = 1`: (1, 1), (1 − 1e-6, 1 − 2.3e-10), (−2, 0), (1, −1).
- **Struts**, foot to head by index: 0–0, 1–0, 2–1, 3–2, 4–3.

A ruled wall's section at a height is the segment between its two struts'
points there. Computed from the numbers above in exact rationals, apart from
any reader of the kernel's, the sections cross so (wall 0 runs from strut 0 to
strut 1, and so on round):

| `z` | walls 0 and 2 meet at | walls 2 and 4 meet at | least distance from an end of either of walls 0 and 2 to the other wall |
|---|---|---|---|
| 1 − 1e-9 | nowhere | nowhere | |
| 1 − 1e-7 | (0.999999, 1.0) | (0.99999, 0.999997) | 2.0e-7 |
| 0.999 | (0.9948, 0.999) | (0.901, 0.9688) | 1.9e-3 |
| 0.95 | (0.197, 0.95) | (−3.95, 0.464) | 0.099 |
| 0.75 | (−17.75, 0.75) | (−23.75, 0.592) | 0.158 |
| 0.5 and below | nowhere | nowhere | |

The two values of `bands` agree to every figure shown but the third one's
last. So this is no fold within a band of a vertex: the crossing starts beside
the strut's end and runs down a quarter of the loft and more.

The at-rest gate (`embedgate/gate`, with merge 6) refuses both bodies as a
crossing of walls 0 and 2, at a point 1.05e-6 from the strut's end, and is
right.

## What is owed

- **The body refused**, which the at-rest gate does
  (`work/embedgate/the-at-rest-gate-certifies-embedding.md`).
- **A sound fixture for the row**, or the row asking its body for the seam
  alone, by name, so that no row calls this body whole.
- **A row whose loft crosses itself between two simple sections** in ordinary
  proportions, refused as a crossing. None was looked for here.
