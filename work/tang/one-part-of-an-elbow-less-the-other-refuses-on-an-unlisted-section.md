---
id: one-part-of-an-elbow-less-the-other-refuses-on-an-unlisted-section
kind: issue
title: One part of an elbow cut across its joint less the other, and their common part, refuse: the section of the straight's cylinder and the bend's torus is not listed
status: open
opened: 2026-12-29
priority: P2
cost: M
---

From PR 12142 (`splice/elbow-joint`). An elbow is a straight pipe that runs into a
bend, cut in two lengthwise across its joint. The two parts unite since that PR.
One part less the other, which is the part itself, and the two's common part, which
is empty, still refuse with `FallbackExtentUnsupported`, as on main.

Neither operation has an edge that crosses a face, so the no-crossings path asks for
the section of each pair of faces whose boxes meet. The straight's cylinder and the
bend's torus are tangent along the joint's circle, and past it they cross along an arc
that leaves the circle at the two points where `κ_rel` is zero. The section value does
not list that pair. PR 11498 (`tang/nested-rim-overlap`, open) lists it.

**Owed**, once that is in: both operations in both orders at the three ε, on the
elbow of `crates/sweep/tests/an_elbow_unites_with_what_is_cut_from_it.rs`. The parts
share only points of the circle, so a listed crossing has still to be shown clear of
the two faces.
