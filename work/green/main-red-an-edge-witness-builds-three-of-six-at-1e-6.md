---
id: main-red-an-edge-witness-builds-three-of-six-at-1e-6
kind: issue
title: Main red at 1e-6: the near-tangent edge witness on the 345 wedge builds three of its six operations, where five are pinned
status: closed
priority: P2
cost: M
refs: [9852]
opened: 2026-12-23
closed: 2026-12-23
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

<<<<<<< HEAD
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
=======
So a merge between `f66c6a7e28` and `7f0c81b154` moved it. It is not bisected, and the cause is
unknown.

## 2026-12-23 (GREEN, lane B, PR 10240)

Bisected locally over main's first-parent merges from `f66c6a7e28` to
`7f0c81b154` (sweep's `all` at opt-level 1, CI's opt-level-0 test-crate
wrapper, ε 1e-6). It turns at PR 10097 (SCALAR, a stretch's probe step taken
to `29/128` of the escalation): its parent `3ae875e31c` builds all six runs,
its merge `1ec8ee4011` three. Three runs refuse, not two: the prism-first
union, intersection and subtraction, as an unsupported curved pierce at
PR 10097 and as an escalated vertex crossing in band on main. PR 10097 names
no such move, so the row is pinned red at 1e-6 at main's reading, its refusals
now in the message, on
`work/scalar/the-345-wedges-edge-witness-refuses-three-runs-since-pr-10097.md`.
This row closes.
>>>>>>> origin/main
