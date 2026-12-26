---
id: a-touch-of-three-sheets-reads-the-third-at-the-other-probes-distance
kind: issue
title: The census's tangent link reads a third sheet's side at an end carried out to the other probe's distance, past where the sheets run
status: open
opened: 2026-12-25
priority: P2
cost: M
---

By reading, from the review of PR 10991 (its m5), and not shown.

`link::Cone::winds_from` reads each other sheet's side at `w`, an end carried out
to the other probe's distance (`Picture::carried`). Two sheets that lie within ε
of each other as far as they run can be read apart there. A Boolean's gathered
cone had that defect
(`a-long-edge-over-a-tied-seam-is-named-by-a-wedge-that-no-solid-holds`), and its
cure (`Cone::end_on_sheets`) is a gathered cone's alone. The census's tangent
link is a cone of directions too, and `Cone::reads_over` reads its references at
the probe's distance as before.

What to find out: whether a touch of three sheets, two of them tied, is read
wrong through the census. If so the same extent serves:
`link::Sector::runs_along`.
