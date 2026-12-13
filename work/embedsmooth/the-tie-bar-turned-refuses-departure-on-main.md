---
id: the-tie-bar-turned-refuses-departure-on-main
kind: issue
title: the_tie_bar_turned_is_embedded is red on main: the tie bar's T ∪ P turned refuses Departure on 1v9/3v1 across 6v7
status: dispatched
opened: 2026-12-12
priority: P1
cost: M
---

## Finding

From `embedsmooth/reflex-carrier` (2026-12-12). `sweep::all
a_torus_wall_corner_against_its_cutting_plane::the_tie_bar_turned_is_embedded`
(a slow-set row, `crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs:340`)
is red on main. The panic is:

```
the tie bar's T ∪ P turned about a generic axis: Refused(Uncertified { a: FaceKey(1v9), b: FaceKey(3v1), shared: Edge(EdgeKey(6v7)), arm: Departure })
```

**Evidence that it is main's.** A hosted probe of the row on a head whose
tree is main `7a955e622a` exactly (run `48596672433`, the branch's commit
`d15a8f9a53`) is red with this panic. The same panic shows on PR 9049's
slow-set job, both before and after that PR merged main of 2026-12-12.
The row was pinned embedded by PR 8575 (`7d37af6024`), so a change
since then moved it. That change is not bisected. The same probe found
31 other slow-set rows of `sweep` and `topo` red on main (the probe's
log), outside this row.

**Why it matters now.** The gate runs a slow-set row on any PR that
edits its file. Every PR that touches this test file is red there
until the row is fixed or re-pinned.

