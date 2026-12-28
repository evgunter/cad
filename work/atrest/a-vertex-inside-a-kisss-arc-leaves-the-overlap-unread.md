---
id: a-vertex-inside-a-kisss-arc-leaves-the-overlap-unread
kind: issue
title: A vertex inside a kiss's arc leaves the overlap of the two faces unread
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found on `atrest/overlap-midpoint-in-an-arc` (2026-12-24), by throwaway rows
at the default ε. The upper half of the unit circle, and an arc of radius 0.4
that touches it from outside. `overlap` (`crates/topo/src/boolean/overlap.rs`)
says `Ok(false)` with no vertex near the touch, and with one within the arc.
It refuses in these poses, where the faces share nothing:

- **Two vertices within the arc**, on one face or one on each, 0.6 to 1.8 arcs
  apart: the meeting of the short edge between them with the other face's edge
  refuses in band (`OverlapRefusal::Meeting`).
- **A vertex past the arc's end and not yet clear**, where the two stand 1 to
  10 ε apart: in band, as any vertex there is.
- **One vertex within the arc, beside the end of an unread window**: the
  meeting is `MeetingKind::AtEnd`, which gives no arc, so `piece_witness`
  takes no corner's "yes" there (`touch_arc::reads`,
  `OverlapUnread::TouchUndecided`).

Each is a refusal and none a wrong answer. The third would answer if a meeting
at an end carried the arc of the touch that its end lies in, the fix that
`an-edge-that-stops-inside-a-kisss-arc-reads-shared-material` recommends.
The distrust in `touch_arc::reads` goes with it.

**Done when** the first and the third answer `Ok(false)`, or the third does and
the first is shown to be a limit of the band.
