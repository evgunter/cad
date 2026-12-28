---
id: a-member-answers-over-a-reading-its-box-closes-the-other-way
kind: issue
title: A member answers by the first way over a reading that it leaves open, where its box closes by the other
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [a-member-can-leave-an-ends-run-open-in-a-box-that-closes]
---

Two conics across planes are read by a first way, and by the other where it refuses
(`crates/geom-brep/src/curve_pair.rs`, `by_either_way`). A box can refuse by the first way and close
by the other, where each member answers by the first and leaves `PairWindowRead::On` open. Read by the
box's way, the member answers alike and leaves nothing open, so the box is right.

**What it costs.** A member's own build at `f64` has an open reading that its box has not: an answer
over one does not send the reader on to the other way.

**A pose**: two very thin ellipses that touch end on, `w` = 5.881340155059655e-11 m, in
`curve_pair::either_way_rows::the_way_a_box_closes_by_closes_its_members`, which holds the box to its
members by the box's way. The drawn row beside it passes such a member.

Not known: how often a draw meets one.

**Closes when** a member of such a box leaves nothing open, or the box is open with it.
