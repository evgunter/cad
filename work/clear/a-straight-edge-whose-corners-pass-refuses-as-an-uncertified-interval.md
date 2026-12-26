---
id: a-straight-edge-whose-corners-pass-refuses-as-an-uncertified-interval
kind: issue
title: topo: a moved face whose corner leaves it past a straight edge's other end refuses as an uncertified interval
status: open
opened: 2026-12-25
priority: P2
cost: E
---


Found by the review of PR 11177, and the same on main. A slab under a lofted
wall that ends inside a trough: an end face moved out so far that the corner of
the end, the top and the wall runs past the slab's other side. The straight
edge between that corner and the side's own corner would run backward, and the
move refuses with `DescriptionUncertified` and `StatedInterval` decided
`Negative` (17 poses of 17, on both trees). The answer is right, and its words
read as a fault of the kernel's, where the fact is that the corner has left the
face.

For a spline carrier the door says it already: `turned_over`
(`crates/topo/src/replace_face.rs`) reads the run between a derived edge's ends
and refuses `ReplaceFaceError::MovedCornersPass`. It passes over every other
carrier, and an edge that was transported with one corner solved is not asked
at all.

To settle: read the run of a straight edge there too, on a derived edge and on
a transported one whose corner was solved, and give `MovedCornersPass`'s words
to the case. A closed form that closes stays out: its turn is chosen, so the
order of its two parameters says nothing.
