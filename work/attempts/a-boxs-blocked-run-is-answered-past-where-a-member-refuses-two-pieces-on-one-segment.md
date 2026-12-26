---
id: a-boxs-blocked-run-is-answered-past-where-a-member-refuses-two-pieces-on-one-segment
kind: issue
title: Whether a run at a shared corner is blocked is answered yes over a box past a run that a member refuses, which only a caller that goes on from a yes would certify by
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by the box row of `boolean::insert::blocked` (PR 11125, 2026-12-25), and
measured by that PR's review.

`blocked` asks whether some run at a shared corner holds another pair's cut, and
any run that does answers past one read in band
(`geom_core::ladder::climb_any_found`). At a member of the box the run that was
passed over may stop the ladder with a fault. There are two:

- `strut_tree` refuses two struts of one code whose ends tie at both ("two
  dangling null edges with one segment and one code: two pieces of one operand
  overlap at the point");
- `tied_held` refuses two runs tied at one end whose other ends only the tie's
  reading orders ("a limit, not a broken invariant").

**The question alone certifies past either** where the box's witness does not
meet the tie: 23 of 25,041 drawn boxes hold a refusing member, and one of them
certifies. A ladder on main before the question did the same.

**No Boolean does.** `choose_starts` is the only caller, and it settles only
where every run answers no. Each no has read the other pairs' cuts against both
ends of its run, decided over the whole box, and a pair's two starts have the
same cuts. So every choice compares the same cuts, each comparison reads at a
member as it did over the box, and a fault, which is a pattern of them, is met
over the box or at no member. The argument is at `blocked`. It was drawn too:
13,411 boxes given a choice of starts, none with a member that refuses or
chooses otherwise, at three ε.

**Rows** (`topo`, `boolean::insert`): `starts_rows`, both faults by hand and by a
draw, and the choice of starts;
`held_cut_question_rows::a_box_answers_past_two_struts_on_one_segment_that_a_member_refuses`;
and `overlapping_pieces_rows::a_boolean_refuses_pieces_that_overlap_from_one_corner`,
which drives a block's corner against such an operand over 3 boxes with two
members each. All refuse, by other readings, so that row does not reach this one.
The operand's own check accepts the pair.

**What is left**: a second caller of `blocked` that goes on from a yes. There is
none today.
