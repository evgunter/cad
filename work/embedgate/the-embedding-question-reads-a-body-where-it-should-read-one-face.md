---
id: the-embedding-question-reads-a-body-where-it-should-read-one-face
kind: issue
title: The embedding question's readers take a whole Body where they read one face, so a reader that takes a field the carry leaves out, or walks to a neighbouring face, makes a carried answer stale with nothing red
status: open
opened: 2026-12-22
priority: P2
cost: H
refs: [the-carrys-face-comparison-is-a-second-list-of-what-the-embedding-question-reads]
---

## What

The carry (`crates/topo/src/carry.rs`, `same_face`) compares everything two
bodies store of a face but the fields it leaves out by name. A new stored
field, or a new tier-3 fact, does not compile until it is compared or left
out. The question's readers still take a whole `&Body`, so two changes are
caught by nothing:

- a reader starts to use a field that is left out by name today (an edge's
  description or authority, the certificate's sample count or its locus's
  other surface, a vertex's `emanating`, a provenance, a row's or an
  approximating slot's support);
- a reader walks from the face to a neighbouring one.

Either makes a carried answer stale with no test red.

## Done when

The readers the question reaches take a value of one face, which is what
the carry compares, and cannot reach the body through it.

## Whose files

`injective.rs` reads no `Body` already. The readers that do, with the
programs `work.py territory` names for each (2026-12-22):

- the windows and the walk, `clearance.rs`: EMBEDWALK;
- a cell's region, `cell_region.rs`, and the loop's lift,
  `pcurves/lift.rs`: CHARTTAIL;
- the point doors, `contain.rs`: INSIDE, REACHHOLD; `containment.rs`: none
  named;
- the region readings behind them, `sphere_region.rs`: ORBIT;
  `spline_region.rs`: SPLICE; `region.rs`, `torus_region.rs` and
  `ruled_region.rs`: none named;
- the face's cover and chart window, `cover.rs`: none named;
- the depth gap, `census/depth_gap.rs`: ATREST, CENSUSREAD, HELDRECORDS.

Each serves callers outside the question too.
