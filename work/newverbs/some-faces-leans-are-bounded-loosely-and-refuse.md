---
id: some-faces-leans-are-bounded-loosely-and-refuse
kind: issue
title: FaceLean's bound from above is loose on some faces, which refuse though they lean one way
status: open
opened: 2026-12-24
priority: P3
cost: M
---

`topo::query::face_lean` (`crates/topo/src/lean.rs`) bounds how far a
face runs sideways as it leans, from below and from above, and
`GeomPred::FaceLean` refuses with `SelectionRead::FaceLeanStraddle` where
the first is within the band and the second past it. The refusal is
honest and names the face, but on these the face's lean is not in doubt.

- **A torus pulled off its axis** (`run_above`, the `Ring` arm). Where a
  steepest line may bend with the hole faster than it bends with the
  tube, nothing bounds its run to second order, so what is left is the
  greatest sine times the longest that the line could be. The outer half
  of a tube bent `δ` past half a turn, pulled by its own end, runs back
  by about `δ²` and reads up to `δ`
  (`a_run_its_bounds_do_not_settle_refuses_as_a_straddle` in
  `crates/editor-core/tests/a_face_leans_against_a_pull.rs`, which wants
  another body once this is closed).
- **A sliver at a silhouette** on a sphere whose edges cross it (`Below`,
  `sought`). The points that the bound from below is read at are sought
  from the corners and along the edges, and a part that leans between two
  of them can hold none.

## Owed

A second-order bound on a torus at every pull, from the sine's fall along
the steepest line where the hole's bend wins, and points sought where the
sine is greatest on the face. Then the *Not yet* in
`docs/SELECT-DESIGN.md` §1 goes.
