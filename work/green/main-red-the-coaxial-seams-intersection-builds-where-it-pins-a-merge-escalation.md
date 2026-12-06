---
id: main-red-the-coaxial-seams-intersection-builds-where-it-pins-a-merge-escalation
kind: issue
title: main red: germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc's A ∩ B builds where the row pins a merge escalation
status: closed
opened: 2026-12-05
priority: P1
cost: M
closed: 2026-12-05
branch: green/sweep-pins
---


## Finding

`sweep::all germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`
(a slow-set row, `.config/nextest.toml`'s `ci` filter) fails on main at
its last loop, the `A ∩ B` / `B ∩ A` pin
(`crates/sweep/tests/germ_circle_torus.rs`, the `escalates at the merge`
assertion, line 569 at `e503d293f`):

```
panicked at crates/sweep/tests/germ_circle_torus.rs:569:9:
A ∩ B: escalates at the merge: None
```

`r.err()` is `None`: `topo::intersect` now builds the intersection, where
the row pins `BooleanError::Merge` with
`MergeCoplanarError::Escalated { decision: NeighbourCoincidence, .. }`.
Every assertion before it (the three volumes by inclusion and exclusion,
tiers 1 to 3 on each) passes.

**Evidence.**
- The nightly of 2026-12-04 (run `47273645186`, main `2d018a0675`), job
  `full suite (eps 1E-06, slow set included)`: `FAIL` on this row, the
  same panic. The default-eps job of that run was killed at its budget
  and wrote no report.
- Locally on main `e503d293f` (dev profile, opt-level 1), and on
  `embedchart/reflex-present` alike (that unit does not touch the
  merge): the same panic.
- Both EMBEDCHART designers of the reflex-corner unit saw it in their
  containers (`briefs/fix-reflex-present.md` on `embedchart/briefs`).

**Not traced**: which merge turned it, and whether the intersection
that now builds is right (the row's comment pins the escalation as the
merge's answer to the neighbour coincidence; a body that builds and
validates may be the better answer, in which case the pin is what moves).
The decision is the row's re-pin or a merge fix, by whoever traces it.

Filed by `embedchart/reflex-present` (EMBEDCHART), 2026-12-05.

## Closed

Bisected to PR 7941 ("tier 3 checks maximal faces", first-parent merge
`641b6f38f1`). With `probe.yml` at default ε this row passes at
`3a83e08114` (run 47580139706, which is red on `review_curved` alone)
and fails at `641b6f38f1` (run 47581085514). That PR's
second fix pass made the torus pair's locality witness
(`carrier_pair.rs`, `torus_pair_witnessed`) read each face's
boundary-edge midpoints as well as its vertices. That is the
`carrier_torus_witness` this row's escalation cited: the seam's faces
have every vertex on circles both tori share, and the PR changed the
witness on purpose so that such tori are decided apart and their
booleans build (its torus lens).

Re-blessed by GREEN's `green/sweep-pins`. `A ∩ B` and `B ∩ A` now go
through the row's own checks: they build, pass tiers 1 to 3, and have
the inclusion–exclusion volume `va − vol(A − B)` to 1e-9 relative. That
check is not independent of the intersection: `A − B` and `A ∩ B` keep
the same faces of `B` inside `A`, so their volumes sum to `va` for any
split. It catches a dropped, doubled or mis-split face, not a swapped
classification. The union and `B − A` rows share that weakness. STRUT's
P3 `the-coaxial-seam-rows-have-no-closed-form-volume` asks for an
independent closed form. The mechanism was read off PR 7941's diff, not
traced. Measured on the branch: run 47582483059 (default ε) and run 47582485152 (1e-6).
