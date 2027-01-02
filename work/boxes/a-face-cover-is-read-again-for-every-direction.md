---
id: a-face-cover-is-read-again-for-every-direction
kind: issue
title: The narrow phase and the aimed covers read one face's cover again for every direction they ask of it
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Split from `sphere-window-re-reads-the-loop-on-every-reach`, closed by
`boxes/one-chart-window`, whose subject (the walk that read cost) is gone.

**What.** The face cover holds in every frame, so a reader that asks
many directions of one face needs one read. Two readers take one per
direction: the narrow phase (`separating::apart`, a cover for each item it
is handed) and the aimed covers (`cover::face_cover_toward`), whose
support slab is the aim's but whose `face_cover` is not.

**Measured.** One window read on the sweep suite's sphere faces is about
123 µs in an unoptimized test build (PR 10081). How often one face is read
again within one operation is not measured.

**Done when** the repeat count is measured on a boolean-heavy suite, and
either a caller that asks many directions hands one cover down, or the
count shows it is not worth it. No cache may outlive the body it was read
from.

**The narrow phase, since `boxes/tilted-circle` (2026-12-24).**
`separating::apart` reads each face's cover once a pair, which took its
reads to a quarter over random unions, differences and intersections of
balls and bricks. A face is still read again for every pair it is in and for
every aim (`cover::face_cover_toward`), by the carrier doors' balls
(`carrier_pair::face_ball`), and at every membership query
(`solid_contain::selection_ball`).

**What it is worth.** Both reviews of PR 10437 measured the read's cost:
80 random double cuts take 16% longer in a release build with projected
images read by rate, and 150 ball-by-ball cases about 10% longer in a dev
build. A cover read costs 37 to 39 µs against 7 µs, and an operation makes
about 118 window reads (22,397 over some 190 operations). A cover read once
a face within an operation takes nearly all of that back.

- 2026-12-24 (BOXES orchestrator): P4 to P2. PR 10437 made a tilted cut's
  cover some five times dearer to read, and whole boolean operations on
  such balls about 16% slower. Reading each cover once per operation is
  what both of its reviewers name as the recovery.
- 2026-12-25 (SECT): it is much of the cost of three `sweep` rows at ε
  1.37e-12, `a_rod_crossing_a_cones_side_at_a_tangency`'s rod along z and
  its two narrow cones, which take three to four hours each. In 4 of 9
  stack samples of them, a point query's `selection_ball` was reading a
  cone face's cover again: `cone_hull_may_miss_apex` lifts each loop
  (`Lift::decided`), which projects a section edge of some 4,400 spans to
  the chart. The runs are in
  `work/green/main-red-seventeen-slow-rows-no-row-holds-at-d35fffba5b.md`.

## Read 2026-12-26 (nothing run)

Which readers still read afresh, now that some hold what they read:

- `face_boxes` boxes hold each face's cover and box, "both read once with the
  rest" (`of_face`, `crates/topo/src/face_boxes.rs`), and `FaceBalls`
  (`crates/topo/src/face_balls.rs`) holds each face's ball for one sweep. The
  census makes a `FaceBalls` for each of its searches.
- A membership query reads covers afresh only in the `SelectionBoxes::None`
  arm (`crates/topo/src/solid_contain.rs`). A selection made by
  `SolidFaces::near` or `SolidFaces::finishing` takes them from the boxes.
  `SolidFaces::of` starts with none, so `point_in_solid_of`, which selects
  afresh on each call, reads every face's cover at each query. The boolean's
  `shell_witness` calls these two only on an error path (`inside_out_operand`)
  and in a debug-only check (`debug_assert_contacts_undecisive`), so a debug
  build's timing includes reads a release build does not make.
- `carrier_pair::glue_extent` calls `face_ball` directly for every moved face.

So for membership the handing down exists, and the step is which selections
can be given boxes. The narrow phase and `glue_extent` were not followed to
their callers.

## 2027-01-01 (PERF)

On a cone face with a vertex at its apex the lift is not read any more:
`cone_hull_may_miss_apex` asks the vertices first, and one on the apex answers.
In samples of four slow `sweep` rows with such faces, that question was half of
the running time, and each row takes 42 to 55% less with it. A cone face
clear of its apex still lifts its loops at every read, which is this row's.
