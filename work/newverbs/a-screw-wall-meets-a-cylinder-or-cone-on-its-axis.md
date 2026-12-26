---
id: a-screw-wall-meets-a-cylinder-or-cone-on-its-axis
kind: unit
title: A thread is cut by a cylinder about its axis, so a crest can be turned down and a hole drilled out
status: parked
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P1
cost: H
blocked_on: [a-screw-wall-cut-square-keeps-its-screw]
---

A cylinder about a thread's axis meets its wall in columns of the wall's
chart, known from the flat section (`geom_brep::screw_stand`,
`ScrewStand::Columns`). A crest is turned down, a hole drilled out, a blank
between root and crest is cut by a die, and a plain shank of such a radius
is joined on the thread's end. A shank or a tool may stop anywhere along the
thread.

Three parts of it have rows of their own:

- a cylinder exactly as wide as the crest or the root
  (`a-cylinder-as-wide-as-a-threads-crest-refuses`);
- a cone, for a chamfered end and a countersunk mouth
  (`a-thread-is-cut-by-a-cone-on-its-axis`);
- the time that a long thread's columns take
  (`a-long-threads-column-is-certified-chord-by-chord`).

**Review: dual, letter H.**
