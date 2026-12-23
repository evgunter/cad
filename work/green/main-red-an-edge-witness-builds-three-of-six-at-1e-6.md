---
id: main-red-an-edge-witness-builds-three-of-six-at-1e-6
kind: issue
title: Main red at 1e-6: the near-tangent edge witness on the 345 wedge builds three of its six operations, where five are pinned
status: open
priority: P2
cost: M
refs: [9852]
opened: 2026-12-23
---

`sweep::all near_tangent_pierce_poses::the_edge_and_twin_witnesses_build`
(`crates/sweep/tests/near_tangent_pierce_poses.rs:625`, fast set) fails at
ε 1e-6:

    w345 nt e1 a11.7 d-1e-7: 3 of 6 built, 5 wanted:

The list of wrong answers under it is empty, so the two operations that went
missing refuse as unread and none builds a wrong body. The message names no
refusal.

## Evidence

- Red on main `0225445b96` alone: probe run 51376440980.
- Red with the same message in PR 9852's CI (run 51363705253, that main merged)
  and in PR 9830's (run 51359634759, main `7f0c81b154` merged).
- Green in PR 9852's CI on `b04d9ff09f` (run 51344789459), which
  merges main `f66c6a7e28`.

So a merge between `f66c6a7e28` and `7f0c81b154` moved it.

## Bisected (SECTARMS, 2026-12-23)

**PR 10097** moved it. Run alone at ε 1e-6, one build a commit:

- green at `221f4dfd97` (PR 10017) and at `3ae875e31c`, which is the
  first parent of 10097's merge;
- red at `1ec8ee4011`, that merge.

10097 changes only `crates/geom-brep/src/curve_face/stretch.rs`: how the
probes and halvings of a stretch are counted, and the probe's step, which
went from `escalate/4` to `29/128` of the escalation. So two operations
near a tangency that built with the old step refuse with the new one. The
refusal itself has not been read. Whether the pose stands in band there,
so that the pin of five should move, or the new step loses a run that is
clear, is the open question.
