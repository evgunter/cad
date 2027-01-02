---
id: a-found-meetings-ring-and-a-spans-ends-read-a-boxs-touch-as-one-place
kind: issue
title: Over a box, a found meeting's ring and a span's ends read a touch or a searched foot as if every member's were there
status: open
opened: 2027-01-02
priority: P2
cost: M
---

Over a box, a crossing's root is its whole bracket, which holds every member's. Two places are
one number each, with how far a member's own can lie from it beside them (`Candidate::members`,
`crates/geom-brep/src/curve_pair/pose.rs`): a **touch**, which is its bracket's middle, and a place
on the second curve, which is a **foot** found by a search. That distance is charged where meetings
are joined, parted or put in order (`MeetRead::Order`). Two readers in `crates/geom-brep/src/curve_pair.rs`
leave it out:

- **The ring of a found meeting** (`Found::ring`, `MeetRead::Same`), for a touch. `Found::offer` hands
  it the bare point. A touch kept as a span's end (`Hit::End`) loses its distance too, so what is
  offered later cannot charge it.
- **A span's ends** (`Found::read_placed`, `SpanRead::EndChord` and `SpanRead::EndSide`), for a touch and
  for a foot. The distance is put on the meeting after its place is decided.

**So an enclosure there does not hold its members.** An ellipse with semi-axes of 0.325232 and
0.135091 m, a circle of radius 0.247104 m that touches it from inside and slides by 1e-10 m either way, and an
arc that ends some 10 ε past the touch: the distance is read as 9.90059e-9 m, and the members' are from
9.754e-9 to 1.0046e-8 m, on both sides of the band's outer edge at 1e-8.

**No wrong answer was found.** 9,612 boxes swept by such a place, 1,810 of them answered, agree with their members.

**`EdgePairPose::TouchAlike`** reads two curves' tangents at a touch's one place. On paper it could differ
between members only at the tip of a very sharp ellipse. No case was built.

**Done when** both readers charge that distance, or a proof says why they need not, and the same is
said of `TouchAlike`.
