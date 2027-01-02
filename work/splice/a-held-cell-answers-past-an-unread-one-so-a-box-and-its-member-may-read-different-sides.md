---
id: a-held-cell-answers-past-an-unread-one-so-a-box-and-its-member-may-read-different-sides
kind: issue
title: A record's first held cell answers past an unread one, so a box may read the sides of another cell than its member does
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Read off the code, and not shown by an example.

`census::rests_in_planar_face` (`crates/topo/src/census.rs:17580`) reads the
cells of an edge in turn and answers with the first that the face holds. A cell
left unread before it leaves nothing on the record, since the question was
answered. Over a box, the first cell may be unread where a member has it held:
the box then hands on the second cell's lengths, and the member the first's.

`confirm_edge_face` (`census.rs:17403`) reads the edge's sides along the one cell
it is handed (`run_sides`). A member may be refused for its sides along the
first cell, and the box pass along the second, with nothing on the record to
split it. The answer's type says nothing of which cell it was, which
`k_stats::Answer` asks of a reader whose attempts can hand on different values.

**Only an edge with a wall that can turn about it can part.** A plane, a cylinder
and a cone hold one tangent plane along a line edge, so such an edge has the same
sides along every cell (`walls_stand_still`). It takes a wall of another kind, as
a spline.

`run_in_plane_face`, which the function replaces, answered the same way, so this
is older than it. At `f64` there is one member and nothing to part.

**Done** when the answer says which cell it is, or the unread cells before it
stay on the record, or a proof says that the sides are the same along every held
cell; with a row at `Interval` that is red without it.
