---
id: the-crossing-note-clears-on-a-stretch-that-misses-the-face
kind: issue
title: rest::crosses clears its in-band note on a point extrapolated through two unread offsets; clear it where the whole stretch that can meet the plane misses the face
status: closed
opened: 2026-12-11
closed: 2026-12-24
priority: P2
cost: M
refs: [8333, 8972]
---


From the re-weighing of what a drawn direction is levered at (PR 8972; a
designer's round-3 and round-4 reports, on
`analysis/design-fork/what-a-drawn-direction-is-levered-at`).

Where a piece's end is in the band of another face's plane, the base
still computed where the line through the piece's two ends meets that
plane and did not refuse where that point fell decidedly outside the
face. The claim behind it is "wherever this piece meets that plane it is
outside the face, so the unread side does not matter". That is sound
where the piece's other end is decidedly off the plane, and a quotient
of two unread numbers where both ends are in the band.

PR 8333's fix pass keeps the base's reading through one named clearing
door (ruled 2026-12-11): refusing the point outright moved 43 of 3,812
battery bodies and two suite rows from Rest to refused (the lane's
measurement).

**The form to measure and, if it holds, build:** clear the note only
where the whole stretch of the piece on which the plane can be met
decidedly misses the face. The stretch is the one `Cone::crossing`
builds (from the in-band end to `between(end, other, w/(w + |o_other|))`,
`w` the width the side refused at), tested by `Sector::misses`; no
extrapolated direction is made, and `Dir::meet` refuses everywhere.

**Owed:** run it over the 43 bodies and the two suite rows. Any body it
does not hold was decided by the base on noise, and is listed with both
ends' offsets and reported to Ev before the change lands (Ev's condition
on PR 7140).

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

## Closed (2026-12-24, tracker clean-up): merged into `a-piece-in-band-at-both-ends-clears-its-note-on-an-extrapolated-point`

One reading, `rest::crosses`' clearing of its in-band note; that row holds the pinned body and `crosses_rows.rs` cites it, and this one's form to build is carried there.
