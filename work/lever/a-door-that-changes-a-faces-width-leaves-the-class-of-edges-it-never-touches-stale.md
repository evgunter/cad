---
id: a-door-that-changes-a-faces-width-leaves-the-class-of-edges-it-never-touches-stale
kind: issue
title: A door that trims, widens or moves a face leaves the stored class of edges it never touches stale, and the body refuses at rest
status: open
opened: 2026-12-24
priority: P1
---

An edge between two faces is stored under a class, a tangency or a
corner, that is read over the narrower face's run across it
(`crates/geom-core/README.md`, "What a tilt proves"). A door that trims
or widens a face moves that run, and so can move the class of an edge
that it never touches. No door reads such an edge again. The edge then
rests under one class and is read under another, and tier 3 refuses the
body.

Found by a review of PR 10486, at ε = 1e-9. The body is a strip `w` wide
and 3 high beside a unit wall, turned 500ε off it, so that the two part
by `500ε·w`: smooth under 2e-3 wide, a corner past 2e-2. Rows, in
`crates/topo/tests/a_doors_change_of_width_moves_an_edges_class.rs`:

| door | the strip | what happens | row |
|---|---|---|---|
| `replace_face_offset` of the far wall | 1e-3 wide, moved out by 0.1 or 0.5 | **returns `Ok`** with the crease stored `OnPair`; tier 3 reads a corner and refuses the body | `a_far_wall_moved_out_leaves_its_crease_stored_smooth`, and at `Interval` |
| `split` by a plane | 1 wide, cut down to 1.9e-3, 1e-3 or 1e-4 | refuses at rest: stored `Intersection`, read smooth | `a_corners_strip_cut_down_refuses_at_rest` |
| `subtract` | the same | the same | the same |

- All of these build on `oneround/ev-definite-sign` at `f6b5e79ea0`, with
  neither PR 10099 nor PR 10486. The cuts refuse with PR 10099's meter
  alone. The meter brings the loss in, since a class that depends on how
  wide a face is depends on every door that changes it.
- A union that widens a strip builds, in both orders, with the corner
  stored (`a_smooth_strip_widened_by_a_union_is_stored_a_corner`).

It is a design consequence and not a call site that was missed: either
each door that changes a face's width reads that face's other edges
again, or a description that no longer matches its class does not refuse
the body. PR 10099's comments of 2026-12-24 put that question with the
meter. No cure is built before it is answered.

P1: it is marked *Not yet* beside the rule, and a cut of an ordinary body
refuses.
