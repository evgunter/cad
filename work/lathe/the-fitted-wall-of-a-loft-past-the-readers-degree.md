---
id: the-fitted-wall-of-a-loft-past-the-readers-degree
kind: issue
title: A loft whose exact wall has too high a degree to be read is built as a fit certified within eps
status: parked
priority: P1
cost: H
blocked_on: [a-lofts-refined-arc-sub-walls-crease-between-their-sections]
opened: 2026-12-24
---

Decided with PR 10406; the rule is `crates/sweep/README.md`, "What a loft's
wall is". P1: a leaf of the lily demo has 17 angles, and without the fit it
keeps a wall that its sections' weights move.

- **The wall**: an `Approx` that holds the sections as what it approximates,
  a polynomial fit within ε by a certified bound and not a sampled one, exact
  at each strut, its cap rims certified against the sections' curves. The
  probe's fit (`lathe/loft-probe`) is Hermite pieces in every section at
  degree 7, interpolated along the loft. Its bound was sampled only.
- **STEP**: export refuses `Approx` faces
  (`work/export/approx-face-has-no-step-printer.md`). It has to write this one
  before the fit lands, or a body that exports today no longer would.
- **The limit's rule** (Ev): a body is not refused for the form of a wall
  where the other form would build it with room to spare. A set of lofts at
  and about the limit is built, cut and measured in both forms, at more than
  one ε, with the share of each budget that they used. Where the form that
  the rule picks runs out, the other must not end well inside its budget. If
  one breaks that, the limit moves; if no degree satisfies the set, the
  choice may read more of the sections than the degree.
- **Known short**: the fit's volume at three angles, uncut, ended at ±1.9e-5
  for about 1e-5 asked, where the exact wall met it.
