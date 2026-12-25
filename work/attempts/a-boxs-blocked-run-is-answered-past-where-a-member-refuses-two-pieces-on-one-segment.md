---
id: a-boxs-blocked-run-is-answered-past-where-a-member-refuses-two-pieces-on-one-segment
kind: issue
title: Whether a run at a shared corner is blocked is answered over a box past a run that a member refuses, where two pieces of one operand overlap on one segment
status: open
opened: 2026-12-25
priority: P1
cost: M
---



Found by the box row of `boolean::insert::blocked` (PR 11125, 2026-12-25), in 2
of the boxes of an earlier draw.

`blocked` asks whether some run at a shared corner holds another pair's cut, and
any run that does answers past one read in band (`geom_core::ladder::climb_any`).
At a member of the box the run that was passed over may stop the ladder:
`strut_tree` refuses two struts of one code whose ends tie at both, as an
invariant ("two dangling null edges with one segment and one code: two pieces of
one operand overlap at the point"). The box has then answered where that member
refuses. A ladder on main does the same.

**Witness**: `topo`
`held_cut_question_rows::a_box_answers_past_two_struts_on_one_segment_that_a_member_refuses`,
which holds both poses and asserts what happens. In both, the box's own middle
member refuses too, so neither certifies.

**The operand's own check does not rule it out.** `AtRestPolicy::finish` accepts
a body of two solids that overlap in a thick wedge from one shared corner, at
`f64` and over a box.

**No Boolean was seen to certify by it.** `topo`
`overlapping_pieces_rows::a_boolean_refuses_pieces_that_overlap_from_one_corner`
drives a block's corner against such a pair: 54 boxes with three members each,
and all refuse. The refusals come from other readings, so the row does not reach
this one, and shows nothing of what it would do.

Open: a document that hands a Boolean an overlapping operand was not looked for;
and whether the pair's search refuses every such operand ahead of `blocked` was
not shown.
