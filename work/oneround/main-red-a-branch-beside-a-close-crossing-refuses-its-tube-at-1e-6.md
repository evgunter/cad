---
id: main-red-a-branch-beside-a-close-crossing-refuses-its-tube-at-1e-6
kind: issue
title: main red: a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature refuses its tube at eps 1e-6
status: open
opened: 2026-12-19
---


Found by PR 9607's fix pass running its diff's slow selection at
`CAD_TOLERANCE_EPS=1e-6` (release, `--profile ci --ignore-default-filter`),
and replayed on that PR's merge base `0f447bee6` (a clean worktree of
main, release): `geom-brep::all`
`m5_pr7_ssi::a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature`
is red on both, with the same panic
(`crates/geom-brep/tests/m5_pr7_ssi.rs:5574` on the base):

```
gap 1e-4 at ε 1e-6: ssi: at 14 rungs the uniqueness tube was a graph but not proved one arc; at the narrowest, a box of the chain holds 4 boundary solutions, not two: a second arc, or the locus leaving and re-entering the box's region
```

Green on both at the default ε. Not in
`work/green/main-red-eight-slow-rows-red-at-1e-6-on-main-c9cc651d9c.md`'s
list, and no open row names it. Not read further: at ε 1e-6 the branch's
1e-4 gap to the close crossing is a hundred ε, so whether the one-arc
ladder should prove it or the row should take the refusal there is open.
