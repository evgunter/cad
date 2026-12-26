---
id: a-coplanar-touch-a-box-cannot-place-is-recorded-as-a-decided-zero
kind: issue
title: A coplanar touch whose directions a box cannot tell apart is recorded as Crosses:Zero, which reads as a decided zero
status: open
opened: 2026-12-25
priority: P2
cost: M
---


**Two conics in one plane touch, and a box cannot tell which way round the two run there.**
The candidate is then `Root::Unread` (`contact`, `crates/geom-brep/src/curve_pair/pose.rs`),
and the meeting `MeetingKind::Undecided` (`crates/geom-brep/src/curve_pair/kind.rs`). It
leaves no escalation. The answer's record says `MeetAnswer::Crosses` with `Sign::Negative`
(`Meeting::says`, `crates/geom-brep/src/curve_pair.rs`), which reads as decided. It was
`MeetRead::Crosses` with `Sign::Zero` when this row was opened, as its title has it.

**A member decides it**, and says `Zero`: a touch, with its two sides. So the leaf's
record parts from its member's with nothing open, and the driver refuses a leaf that it
could split. Before the pair was one question the kind was not on the record, and the
answers differed as they do now.

Found by the review of PR 11110. Read, not met in a document.

`MeetingKind::Undecided` is also the answer where two crossings are one meeting, which no
split decides. The two causes need telling apart: only the first is a cue to refine.

**Closes when** a box over such a touch leaves its undecided directions open, and a row
holds it against a member.
