---
id: a-full-turn-over-a-wide-direction-is-called-a-kernel-fault
kind: issue
title: A sound sketch with an ellipse's full turn over a wide direction is refused as a kernel fault
status: open
opened: 2027-01-02
priority: P2
cost: E
---

`PairUnread::Span` (`crates/profile/src/meeting.rs:34`) is documented and worded as a kernel fault: a
segment's own checks are said to leave no range of its direction so wide that its frame is undecided.
The checks of a full turn read no direction, so a sound sketch gets there.

**Input**, through the public doors, in a `Sym<Interval>` session: `ellipse((0, 0), (cos t, sin t), 1, 0.6)`
with `t` a parameter over `[0, 2]`, beside `ellipse((0.5, 0), (1, 0), 5, 4)`, by
`ConstructedProfile::validate`. Also over `[0, 3.2]` and `[0, 7]`. It refuses with
`MeetingUnread { why: Span(Ellipse(Frame(Escalated))) }`, and `is_defect` has the message blame the kernel.
Every member of the box validates or is refused on its own merits, and a narrower range of `t` decides
the frame, so the refusal is an escalation and the way out is a narrower range.

**The record is right**: the pair is named undecided, with the frame's escalation and its own
(`a_pair_of_a_segment_that_is_no_span_is_undecided`). So a driver that splits the box goes on. What is
wrong is what an author is told.

**Not as simple as handing on the escalation** (`EllipseInvalid::escalation`) as `PairRefusal::Undecided`:
that refusal says that whether the two segments meet is undecided and ends by asking for them to be
parted (`MEET_ENDING`), which would not help here.

**Done when** the refusal of such a sketch names the ellipse's direction and asks for a narrower range,
and `PairUnread::Span` is reached by kernel faults alone.

Found by the review of the held spans (2026-12-27 to 2027-01-02).
