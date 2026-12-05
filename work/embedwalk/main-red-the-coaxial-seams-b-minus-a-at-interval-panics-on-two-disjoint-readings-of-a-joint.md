---
id: main-red-the-coaxial-seams-b-minus-a-at-interval-panics-on-two-disjoint-readings-of-a-joint
kind: issue
title: On main the coaxial seam's B − A at Interval panics in the window's extent: a joint's two readings of one real are disjoint (meet_readings' debug assertion)
status: open
opened: 2026-12-05
priority: P1
cost: M
---


## Finding

From `embedchart/grid-on-line` (2026-12-05), on main `bbb6b10a0`, dev
profile at opt-level 1 (debug assertions on, as `ci.yml` builds).
`sweep::all a_reflex_corner_on_a_cells_side::the_coaxial_seam_refuses_at_interval`
and the `Interval` half of the off-grid seam row panic:

```
meet_readings: two readings of one real are disjoint,
[-0.5235987755983028, -0.523598775598293] and
[-0.5235987755983187, -0.5235987755983146]: one spelling is wrong
```

at `geom_core::Interval::meet_readings` ← `clearance::extent_of` ←
`boundary_of` ← `window_of`, at `Interval`, on the coaxial seam's
`B − A` (`A ∪ B` refuses typed first in every pose). The census door
(`TMP_GATE`) meets it on the tube `A` alone. `v = −0.5236` is the seam's
shared parallel (`−π/6`); the two readings are a joint's two rows'
enclosures of it, about `1.6e-14` apart. Both rows are in the slow set,
so the PR gate runs them only on a PR that edits their file, and the
nightly. The meet is loud by design off any singular set since
`embedchart/extent-sliver` (this log's 2026-12-05 note): which spelling
is wrong (a row's stored value, its lift, or the joint read as one where
it is not) is not traced.

**Reproducer:** `cargo nextest run -p sweep --test all -E 'test(=a_reflex_corner_on_a_cells_side::the_coaxial_seam_refuses_at_interval)'`.
