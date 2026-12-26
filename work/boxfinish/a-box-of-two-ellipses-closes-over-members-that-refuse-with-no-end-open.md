---
id: a-box-of-two-ellipses-closes-over-members-that-refuse-with-no-end-open
kind: issue
title: A box of two ellipses nearly in one plane closes over members that refuse with their ends decided and nothing open
status: open
opened: 2026-12-26
priority: P2
---

`curve_pair::either_way_rows::a_box_with_nothing_open_records_as_its_members_by_either_way`
(`crates/geom-brep/src/curve_pair/either_way_rows.rs:412`) is red at ε 1e-9 with
`CAD_FUZZ_SEED=0x2826478649864df5 CAD_FUZZ_EFFORT=1`: "a member that refuses", ten times, all on
one pair. Drawn on 2026-12-26 over main `986323f1e8a` with SECTARMS's check 9 branch, which
changes only visibility in `geom-brep`, and replayed there. Plain main at `1dd45bbf6b6` is
red on it the same way. Two runs on fresh seeds passed.

**The pose.** Two ellipses in planes about 6e-7 apart in tilt, both of major semi-axis
0.4376216085940493: one of minor 0.39738884953280446 over `(0.5479698916296456,
3.9537265918529103)`, the other of minor 0.044826144900758355 over the short span
`(0.32474559427300154, 0.3250704228252229)`. The first moves by ±2.133627847340607e-10. The seed
prints the rest.

**What is read.** The box answers with nothing open. All five members tried (both ends, the
middle and two drawn) refuse, by either way. Each has every `SpanRead` decided, `open` empty,
and `geom_core::DoorRead::Unanswered` Zero as its last verdict.

**Not the rows beside it.** In `a-member-can-leave-an-ends-run-open-in-a-box-that-closes` the
member answers, and in `an-end-far-out-reads-in-the-gap-at-f64-where-its-box-decides-it` an end
is open. Neither is so here.

**Not known:** which question the member's door leaves unanswered, and whether the box's answer
is right for those members.

**Closes when** the seed's box and its members answer alike, or the box is left open with them.
