---
id: a-join-meters-a-spline-sections-travel-at-its-slowest-and-reads-two-sites-as-one
kind: issue
title: The join meters the travel between two feet on a spline section at the whole carrier's slowest speed, and refuses two sites 0.34 m apart as one
status: open
opened: 2027-01-02
priority: P2
cost: M
---

Found by the review of PR 11599, and traced there.

## What

42 operations of the review's sweep that main refused as a limit end in
`JoinDesync { what: "two distinct sites have one foot on their carrier" }`, which
is documented as a kernel fault. Each is a block whose edge runs down a cone's ruling
toward the apex, 1e-6 to 1e-3 off it.

One of them traced (a cone with its apex at `(0, 2, 0)`, a block whose corner is on the
wall at `(0.1147, 1.7, 0.0966)`, its edge 1e-6 into the wall): every side that the corner
reads is right. The join then compares two sites at `(0.1147, 1.7, 0.0966)` and
`(0.2208, 1.4227, 0.1859)`, 0.31 m apart along the edge. Their feet on the section's carrier
are at parameters 0.498 and 0.073. The carrier is a spline whose knots run to 9.2e10, since
the section passes close by the apex.

`boolean::join::foot_travel` meters the difference, 0.42, at
`FootSpeed::between`, which for a spline is the floor of the speed over the whole carrier
(`FootCarrier::Whole`). That floor is near nothing on such a carrier, so the travel reads
`Zero`. A floor shows that two feet are apart and never that they are one, yet the `Zero` is
taken for a decided coincidence.

**With main of 2027-01-02 merged, the traced pose builds right, and others
of its family still refuse here.** At 1e-9, of 912 operations of that block
on that wall, 72 end in this `JoinDesync`, among them every operation with
the edge 1e-5 into the wall and the block rolled by 3.60 about it. Each is a
typed refusal, and none builds a body. Main refuses the same 72, one step
earlier and as a limit (`CurvedSectorSideUnsupported`, at the corner).

## Done when

Two feet that are apart on a spline section are read so, or the join refuses as a limit
where its floor does not show it, and `JoinDesync` is left for feet that are one; with a row on
such a section.
