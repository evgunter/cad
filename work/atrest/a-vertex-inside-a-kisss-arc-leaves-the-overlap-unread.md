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

Each is a refusal and none a wrong answer. A third pose, one vertex within the
arc beside the end of an unread window, was unread too. It answers since
`touch_arc::reads` asks the two carriers whole about the point.

Both refusals are the boundary pass's own, before `touch_arc::reads` is asked,
so its reading of a shared run
(`a-line-that-two-turned-faces-share-is-left-open-between-its-two-copies`)
leaves them as they are.

**Done when** the first answers `Ok(false)`, or is shown to be a limit of the
band.
