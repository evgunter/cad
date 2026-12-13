---
id: main-red-a-band-costs-the-larger-of-its-bounds-runs-out-of-depth
kind: issue
title: main red: editor-core m10_5_clearance_interval::a_band_costs_the_larger_of_its_bounds_not_their_sum panics, the lower bound running out of depth
status: open
opened: 2026-12-12
priority: P1
---


Found by EMBEDCORNER's `embedcorner/coincident-tie-to-gate` (PR 8844).
Its hosted closure probe ran with the slow set on. This row is red on
the branch's merge base with main, `7f7d3e3258`, with that tree's
`crates/topo/src` checked out, so it is main's.

`crates/editor-core/tests/m10_5_clearance_interval.rs:1589`:

```
the lower bound runs out of depth: HOLDS over the whole box and both carrier windows
  1 candidate pair(s); 1 discharged (0 of them vacuously, off the face, 0 by a local certificate, 0 by kind), 0 violated, 0 within, 0 refused, 0 split, 0 abandoned
  discharged at cell diameters 2.24499443206437 … 2.24499443206437 (deepest subdivision 0)
```

It is not traced to a merge. `work/clear/log.md` last describes the
row's bounds (`≥ 0.5 − 2·escalate`, `≤ 0.5 − escalate`, at a depth dial
of six).
