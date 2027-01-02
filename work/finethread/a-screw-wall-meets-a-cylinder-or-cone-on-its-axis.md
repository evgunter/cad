---
id: a-screw-wall-meets-a-cylinder-or-cone-on-its-axis
kind: unit
title: A thread is cut by a cylinder about its axis, so a crest can be turned down and a hole drilled out
status: parked
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P1
cost: H
blocked_on: [a-screw-wall-meets-a-cone-on-its-axis, a-cylinder-as-wide-as-a-threads-crest-refuses]
---

A cylinder about a thread's axis meets its wall in columns of the wall's
chart, known from the flat section (`geom_brep::screw_stand`,
`ScrewStand::Columns`). A crest is turned down, a hole drilled out, a blank
between root and crest is cut by a die, and a plain shank of such a radius
is joined on the thread's end. A shank or a tool may stop inside the thread,
at a whole or a half turn among the rest.

What it does not serve has rows of its own:

- a cylinder exactly as wide as the crest, the root or another corner of the
  section (`a-cylinder-as-wide-as-a-threads-crest-refuses`);
- a cone, for a chamfered end and a countersunk mouth
  (`a-screw-wall-meets-a-cone-on-its-axis`);
- a thread too fine for the tolerance
  (`a-thread-is-seldom-cut-at-a-loose-tolerance`);
- a flank within a hair of square to the cylinder
  (`a-rim-that-meets-a-cylinder-nearly-square-refuses`);
- a window in a long wall, whose place is read by the wall's cells
  (`a-window-in-a-screws-wall-is-placed-by-the-walls-cells`);
- a radius a hair off a corner of the section, and a round wire that is grazed
  (`a-cylinder-that-grazes-a-section-is-undecided`);
- the time that a long thread takes
  (`a-long-threads-column-is-certified-chord-by-chord`), and at a tight
  tolerance (`a-long-threads-chords-are-placed-among-its-rows-by-a-general-reader`).

**Review: dual, letter H.**
