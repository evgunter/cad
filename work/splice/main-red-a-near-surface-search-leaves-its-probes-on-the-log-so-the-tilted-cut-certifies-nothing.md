---
id: main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing
kind: issue
title: Main red: the search for where a span leaves a surface records its undecided probes on the node, so the tilted cut certifies no leaf
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: scalar/a-searchs-probes-are-not-the-bodys-questions
---


Found by PR 10008, measured on main `344dffef6e` alone (editor-core's
slow set, default ε). Red there, green at `6659421d51`:

- `a_tilted_cut_is_read_through_the_door_interval`, four rows. At ±0.025
  the cut certified whole; all 64 leaves of it are now refused `Budget`,
  undecided. One of the four fails at `f64`: the witness's verdict vector
  changed (`the_tilted_cuts_certified_set_ends_short_of_its_real_change`).
- `a_gather_carries_its_finished_members::at_the_pair_the_census_between_carried_members_finds_the_overlap_in_one_place_and_none_apart`:
  "door shut, apart", the census escalates and finds nothing definite.
  **Not traced**, and it may be another cause.

**The cause read for the first group.** `near_surface`
(`crates/geom-brep/src/curve_face/stretch.rs`, since `93b54b7baf`, PR
9799) halves between a probe read on and one read off to find where the
span leaves the surface. A probe not decided past the band "is not, and
the probe steps on", so its undecided reading is part of the search and
not a question the answer rests on; but it is decided through
`k_stats::decide`, and its escalation stays on the node. The halving goes
toward the band's edge, so over a box some probe nearly always lands
there. Inferred for main's own leaves, whose deciding predicate was not
printed. With PR 10008 the same leaves name it: refused at once,
`SliverTerminal { curve_face_near_surface }`, the tighter reading lying
wholly in the band.

It is beside
`a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently`,
the same loop's stopping rule, and that repair does not touch this.

**A repair to weigh.** The search as one question of the reader door
(ERROR-DESIGN E6, a reader owns its attempts): the run's end recorded,
its probes superseded.
