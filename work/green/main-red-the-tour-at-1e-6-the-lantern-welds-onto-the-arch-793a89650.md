---
id: main-red-the-tour-at-1e-6-the-lantern-welds-onto-the-arch-793a89650
kind: issue
title: main red: demo-tour eps_regression::tour_runs_green_at_eps_1e_6 at 793a89650, the lily's lantern does not weld onto its arch (CurvedPairUnsupported, cone against torus)
status: open
opened: 2026-12-06
priority: P2
cost: M
---



Found by the one-walk unit (`boxfinish/one-walk`) running `demos/tour`'s
suite for its two-tree differential. Red on a clean worktree of
`origin/main` at `793a89650` and on the unit's head alike (local,
`CARGO_PROFILE_{DEV,TEST}_OPT_LEVEL=1`, line-tables debug); no open
row names it.

## Measured

`demos/tour` `eps_regression::tour_runs_green_at_eps_1e_6`
(`tests/eps_regression.rs`, `assert_green`): the `demo-tour` binary at
`CAD_TOLERANCE_EPS=1e-6` exits 101, panicking in the lily's wall probes
(`demos/tour/src/lily.rs`, `wall_probes`, the `expect` at line 2195):

```
the lantern welds onto the arch: CurvedPairUnsupported { op: Some(Union),
site: InteriorLoopGuard, operand: A, face: FaceKey(5v1), kind: Cone,
other_face: FaceKey(3v1), other_kind: Torus }
```

The stdout before it reports the weld circle as found (off-spine
`0.000e0`, normal `1.943e-16`). The default-eps and 1e-12 rows of the
same file are green on both trees. Unmeasured: whether the nightly's
1e-6 row reaches this line, and which change since its last green
night moved it.
