---
id: a-shortened-edge-loses-its-selection-past-a-union-or-an-intersect
kind: issue
title: an edge selected at a union or an intersect refuses once an edit upstream shortens it
status: open
opened: 2026-12-25
priority: P2
---

Left by PR 10961. N1 (`crates/editor-core/src/names/README.md`) says that a
union and an intersect pass on the names of what they keep, and that an edge
shortened in one piece keeps its selection. Past a cut, a blend, a shell and
every operation that carries a table over it does. Past a union and an
intersect it refuses, and what is left is offered (`NameTable::offer_left`,
`names/table.rs`). It is loud, and main refused the same before.

**Run:** a plate, a hole, a union with a block apart, and the plate's top
front edge selected at the union. A fillet of the upright at the edge's end,
put in below the hole, shortens the edge, and the selection refuses.

**A profile that holds a hole of a face meets it too** (FACELOOP's U2, PR
11597): cut a notch into a plate's hole, unite the plate with a lug that
touches nothing near it, and draw on the plate's top the hole that the
notched edge picks out. It refuses as `FaceLoopFault::Unfollowed`, so any
union after a cut takes the hole's old edge from every such profile. The
hole is found by an edge that it has now. The row that holds it is
`a_shortened_edge_refuses_past_a_union`
(`tests/a_faces_loop_on_any_body.rs`).

**Why it is not carried.** The descent of a member's edge through the fold is
not on record:

- a fold's step records what became of the edges of its first operand alone
  (`name_boolean_edges`, `names/emit_topo.rs`), so nothing says what became
  of the member that the step joins;
- `name_union`'s end passes name an edge by what the finished body and the
  members' geometry show (`Flush`, `names/emit_union.rs`), and not by the
  descent of the steps, so the two would have to be shown to agree.

**The work.** Record the descent of both operands at each step, compose it
for each member through the steps after it (`EdgeDescent::then`), and hand
the members' records on in `name_union`, as `pass_on_kept` does for the body
that a cut of several tools continues. `Left` already answers nothing where
a stretch has no fate, so a gap in the record refuses.

**What it must not do** is read the edge by its line. PR 10961 did, and an
edge in two stretches of which a blend had named one resolved to the other.
The row that holds that is
`a_divided_edge_refuses_past_a_gather_whatever_a_blend_named`.
