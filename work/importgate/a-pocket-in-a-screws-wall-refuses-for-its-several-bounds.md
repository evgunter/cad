---
id: a-pocket-in-a-screws-wall-refuses-for-its-several-bounds
kind: issue
title: A face with several bounds on a wall that goes round more than once refuses though its chart is read
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found while merging main's screw sweeps into PR 11743. Two rules meet here:

- A spline wall that lies on a cylinder, and that an edge goes round more than
  once, stays the spline, and refuses where it has several bounds
  (`goes_round_again`, `crates/step-import/src/entities.rs`): the cylinder's
  chart is one turn, and at the time no spline's chart was read for which bound
  is outer.
- PR 11743 reads a point's place on a spline wall by the wall's own feet
  (`one_foot`, `crates/step-import/src/chart.rs`), and says so where the wall
  passes the point twice.

A thread's crest passes no point twice, so a pocket or a cross hole in it could
be read. Not tried: no such body was built for this row.

**The flanks refuse for another reason**, which is the row
`trimmed-lane-inner-rule-has-no-composite-arm` (CURVE): they lie on no cylinder, so
their bounds are read, but a polynomial wall of degree 5 has no rule for its volume
once a second bound trims it. The crest is written at the same degree, so it needs
that rule too. Shown on a two-turn spring with a pocket written into its file by
hand, since the kernel does not cut one. Before the face itself refused, that
file took 51 s to build and then failed the at-rest gate: "the kernel cannot yet
measure a face of this kind".

## Done when

A screw's crest with a pocket in it, written by our own export, comes back; and a
wall stated twice round the same cylinder, with a pocket, still refuses
(`a_face_on_the_same_surface_that_goes_round_again_decides_for_both`).
