---
id: a-unions-stacked-coaxial-walls-finish-as-one-face-or-two-by-member-order
kind: issue
title: A union of two stacked coaxial cylinders and a slab finishes the lower wall as one face in three member orders and as two faces split at z = 0.5 in the other three
status: open
opened: 2026-11-02
priority: P2
cost: M
---



## Finding

Measured by the dual review of PR 6387 (REFS, `reads/holdings`):
`topo::nary_boolean(NaryOp::Union, ..)` over three members:

- coaxial cylinders X (z 0 to 1) and Y (z 0.5 to 1.5), each a
  two-arc prism (`sweep::test_support::cylinder_of_arcs_at(2, ..)`, one
  radius, one centre);
- a slab spanning both, z 0.9 to 1.1.

The finished body differs by member order. In three orders the lower
wall is one face per half-cylinder. In `[2, 1, 0]`, `[1, 2, 0]` and
`[1, 0, 2]` each such face is two faces, split at z = 0.5, the height
where Y's bottom rim met X's wall. A boolean's output stage leaves
maximal faces (`docs/DESIGN.md`'s merge stage), so one of the two
spellings is a merge the fold missed: the co-cylindrical pieces on
either side of the dead rim are not glued (`crates/topo/src/merge_faces.rs`,
the fold steps in `crates/topo/src/boolean/nary.rs`).

PR 6387 changes no geometry. It reads holdings after the door has
built the body, from records the body already carries, so this is the
fold's own behaviour on `origin/main`. Its holdings are exact in every
order, and only the face count differs.

## Three stacked cylinders and a post (2026-12-24, PR 10527)

Three cylinders of radius 1 and height 2, standing on one another, and a
post through the upper two from the height 1.5 up, as one union in all 24
member orders (`n6.py col3` and `ext3` on the branch
`borders/ring-through-a-wall-review`; member 0 is the lowest cylinder, 3 the
post):

| Cylinders | Main `a49f608ca5` | PR 10527 |
|---|---|---|
| full revolves, one seam each | refuses all 24 | 11 faces in 18 orders, 10 in 6 |
| extruded circles, two arcs each | 16, 14 and 14 faces, in 12, 8 and 4 orders | 16, 14, 11 and 14 faces, in 10, 6, 6 and 2 orders |

The six orders that stand apart on the branch are those that list the
lowest cylinder last. The step before it has the upper two and the post
alone, and there the post has opened the wall, so the whole wall is one
face, the cuts the author wrote included. The lowest cylinder then joins
a wall that is already one face. In every other order its closed wall is in
the run before the wall is open, and the run is skipped for its period. On
main the step before it skips too, since it takes the edges that meet round
a vertex for a closed period.

So the merge at each fold step decides what the finished body should: it
would have to run on the finished body alone, or read which cuts an author
wrote, for the orders to agree.
