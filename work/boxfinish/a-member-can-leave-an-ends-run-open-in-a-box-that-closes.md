---
id: a-member-can-leave-an-ends-run-open-in-a-box-that-closes
kind: issue
title: A member can leave an end's run open at f64 in a box that closes
status: closed
opened: 2026-12-25
priority: P2
cost: M
closed: 2026-12-27
branch: boxfinish/an-ends-run-is-one-question
---


**A box about two conics closes, and a member of it answers alike but leaves
`EndRunRead::Run` open** (`crates/geom-brep/src/curve_pair/span.rs`; asked by `joined_to_ends`,
`crates/geom-brep/src/curve_pair.rs`): how far the stretch about a decided end runs along the
other curve. The answer and the verdicts are the box's. Where the member is the middle, the
document's own build at `f64` has an open reading that its box has not.

**Main leaves the same.** It does so where one way alone is read, so
`curve_pair::by_either_way` is no part of it.

**Counts.** The re-read of PR 11110 found 4 such boxes among 17,300 closed ones, over plain
`Interval` and at ε = 1e-9; radii 0.03 to 0.3 m. Two of the four close at `Sym<Interval>` too,
the drive's scalar, and in one of them the middle is open. Three more runs of its draw of pairs
nearly in one plane (`hunt_level`, `either_way_rows/review_hunt.rs` on `review/either-conic`;
`CAD_FUZZ_SEED` of 0x401, 0x402 and 0x403, 240 s each) closed 19,837 boxes and found 17
with a member open so; the middle in 5, of radii 0.01 to 4.5 m. The draw of
`a_box_with_nothing_open_records_as_its_members_by_either_way` met none in 16,109, and can: it
draws a fresh seed each run, and its failure names this row.

**A pose, open at the middle.** Two circles of radius 1.003218893195643, tilted 1.06e-7 from one
plane:

- centre `(-0.061939236447135934, -0.9780580017066176, 0.16159753117016984)`, axis
  `(-0.3039748440821503, 0.17396167921619105, 0.9366624943540311)`, zero direction
  `(0.946956565830461, 0.16278361165814478, 0.27708258372931044)`, span
  `(1.4035439837993628, 1.4059159818585947)`;
- centre `(0.04580392156327484, 0.9977850614504076, -0.1704002544898111)`, axis
  `(-0.30397483837842093, 0.17396178381377644, 0.9366624767786643)`, zero direction
  `(-0.0536987824431527, -0.9847524042988313, 0.16546644068146885)`, span
  `(-0.001185999029115759, 0.0011859990301157518)`.

The first moves along `(-0.9006560294549043, -0.19449178896774494, -0.38857645403530644)` by
±4.69087374603983e-10.

**A second kind, whose cause is known: the box closes by the other way.** Two conics across
planes are read by a first way, and by the other where it refuses (`curve_pair::by_either_way`).
A box can refuse by the first and close by the other, where each member answers by the first and
leaves `PairWindowRead::On` open. Read by the box's way, the member answers alike and leaves
nothing open, so the box is right. `either_way_rows::the_way_a_box_closes_by_closes_its_members`
holds one, and the drawn row passes such a member. A member's own build still has the open
reading, since an answer over one does not send the reader on to the other way. The pose above
is not of this kind: main leaves it open where one way alone is read.

**Why**: both answered. The member's first bound of the run did not decide and was halved, and it stayed open
beside the answer, as in `an-ends-run-is-left-open-over-a-box-whose-members-all-close`. The run is one question on
the record now, and the pose above leaves nothing open at its middle
(`curve_pair::end_run_rows::a_member_that_halves_an_ends_run_leaves_nothing_open`).

**Closes when** the pose above leaves nothing open at its middle, or its box is open with it.
