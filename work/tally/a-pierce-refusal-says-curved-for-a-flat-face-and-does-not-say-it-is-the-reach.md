---
id: a-pierce-refusal-says-curved-for-a-flat-face-and-does-not-say-it-is-the-reach
kind: issue
title: CurvedPierceUnsupported is raised on flat faces too, and a refusal past the reach does not say so
status: open
opened: 2026-12-26
priority: P3
cost: E
---


Found by the review of PR 11397, which corrected the doc and the sentence and
left the name.

- `BooleanError::CurvedPierceUnsupported` (`crates/topo/src/boolean/mod.rs`) is
  raised where an edge meets a **flat** face too: beside its boundary, with a
  `TrimUnread`, and where the edge stands past the reach that the plane's stored
  point is read within. The name says *curved*, and `BooleanErrorKind` repeats it.
- Where the cause is that reach
  (`geom_brep::AnalyticRung3Refusal::PastReach`, raised by
  `curve_face::pose::within_reach`), the Boolean's refusal does not carry it. It
  says that the Boolean cannot settle where the edge passes, and offers the
  coincidence levers. What would help is that the bodies are too large, or stand
  too far apart, for the tolerance (`geom_brep::recourse::PAST_REACH_RECOURSE`).

Wanted: a name that is true of both kinds of face, or two variants, and the
reach named in the payload where it is the cause.
