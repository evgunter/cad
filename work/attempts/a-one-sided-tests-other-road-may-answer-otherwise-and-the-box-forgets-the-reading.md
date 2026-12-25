---
id: a-one-sided-tests-other-road-may-answer-otherwise-and-the-box-forgets-the-reading
kind: issue
title: A one-sided test's other road may answer otherwise than the test, and the box forgets the reading between them
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
---


## The finding

`k_stats::one_sided` (`crates/geom-core/src/k_stats.rs:3799`) reads a test
and records nothing: shown, the caller prunes or answers; not shown, it goes
a longer road, whose reading must hold "whichever way the test would have
gone". That is a duty on the caller, which the door cannot check.

`solid_contain::curved_edges::passes` (`:389`) does not meet it. It asks
whether a ray's point is clear of an edge's carrier. Shown, the answer is
Clear; not shown, the point is carried to the ray's closest approach, which
may answer Met. Both hold of the ray, and they are two answers. Over a box
whose reading lies across the band's outer edge, some members are clear at
the point and the others go on, and nothing on the record says so.

Shown by the review of PR 11018 (`attempts/review-curved-edge-sign`): a line
edge 5 ε from the ray, points 2 to 14 ε along it. The box and its middle read
Met; the members from 9.2 ε on read Clear. On main the carrier's own
escalation still refuses such a leaf at whole rays, and PR 11018 takes it off
the record. No body is shown to come out wrong.

## What is owed

- A table of every caller of `one_sided` and `prove_one_sided`: can the
  longer road answer otherwise than the test, or refuse where it answers?
- For each that can: boxes whose ends sit where the test turns, against their
  members, a member that refuses counted.
- A door that makes the caller say which of the two it is, if that is small.

**On main too, at one ray against one edge** (2026-12-25, main at 3ce352c898):
an edge met within ε, whose box and middle leave the same verdicts, holds
members that read Clear and leave none. The line x = 1 along y, the ray square
to it and 0.7 ε off, its point 9 ± 1.3 ε along: at 10.3 ε the member is
clear. No solid's side is shown to differ, and whole rays of that kind are
being drawn.

`passes` itself is mended in PR 11018, on the door that this row asks for.

Done when each caller is shown sound, or keeps a reading that straddles.
