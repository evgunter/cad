---
id: a-pencils-cut-moved-leaves-its-loop-self-meeting-undecided-at-the-least-eps
kind: issue
title: A pencil's cut, moved, leaves its loop's self-meeting undecided at the least eps 1.37e-12
status: closed
closed: 2026-12-29
pr: 12144
opened: 2026-12-25
priority: P2
cost: E
closed: 2026-12-28
---


## What

`sweep::all self_intersection_proves_injectivity::a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:12573`) is red at the least ε,
1.37e-12, and green at 1e-12, on main `f0c54b3c50` (run locally):

    moved is not a finished body: NotFinished { findings: [LoopSelfMeetingUndecided { face: FaceKey(8v3), loop: LoopKey(8v3), parts: [Edge(EdgeKey(10v5)), Edge(EdgeKey(14v1))], why: Escalated(… Enclosure { lo: -2.07e-12, hi: 2.07e-12 } … zero: 1.37e-12 …

It passed at 1e-12 in the 12-24 nightly and failed at the least ε in the 12-25 one. So it turned
when PR 9580 (ONEROUND, the admission floor) moved the least ε the gate runs from 1e-12 to
1.37e-12; no kernel line moved it. Pinned red at the least ε at main's reading, on GREEN's
`main-red-fourteen-nightly-rows-no-row-holds-at-977a256b55`.

## Fix

The moved pose's loop meeting reads an enclosure about ±2e-12 wide around nought against a zero
of 1.37e-12. Read whether that width is the pose's (then the row asks at a size this ε cannot
decide, and should say so at the least ε) or the reader's (then narrow it). Unpin.

## Reproduce

    CAD_TOLERANCE_EPS=1.37e-12 cargo test -p sweep --test all -- --exact \
      self_intersection_proves_injectivity::a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose

## Two more rows of the same loop (GREEN, lane B, 2026-12-26)

The same loop on `FaceKey(8v3)`, parts `EdgeKey(10v5)` and `EdgeKey(14v1)`, is left undecided at
1.37e-12 (margins about ±3.8e-12) in two more rows of
`crates/sweep/tests/self_intersection_proves_injectivity.rs`, both green at 1e-12 on main
`a3c1da3fa4f`, and both pinned at the least ε on this row:

- `a_section_seam_is_chosen_without_refusing_at_interval` (`:12111`, from CONIC's PR 9138): the pencil's cut toward −π/4 at `Interval`;
- `a_flap_through_a_pencil_cuts_wall_at_its_seam_vertex_never_holds` (`:12688`): "the cut splits".

The fix here unpins all three.

## Read 2026-12-26 (nothing run)

- Question: is the width the pose's? Not only. Both sibling rows refuse on
  the cut as built, with no pose applied: the flap row's pin is
  `the cut splits: Finish(ResultNotAtRest ...`, raised by
  `pencil_cut((1.0, 0.4, 0.7), false)`, and the section-seam row asks
  `pencil_cut` alone, at `Interval` for the leg this row names. So a fix or
  a re-pin aimed at the moved pose would leave those two red.
- Whether each fails at `f64` or `Interval` is not said by the pins of the
  first and third rows. That is the first thing to print.
- The refusal is recorded by `Arm::pair` (`crates/topo/src/loop_crossing.rs`),
  through `meet_or_apart_unlogged`: a fault of `geom_brep::curve_pair::meet` stands
  unless `apart_past_ends` shows the two arcs apart past the ends they share.
  `apart_past_ends` answers `false` for "not shown", so either of the two may
  be the reader to narrow.

## Resolution (EMBEDGATE, 2026-12-29, PR 12144)

All three rows pass at 1.37e-12 on main `aae50539f22`, and are unpinned. The
loop's meeting is decided there now; which change narrowed it was not traced.

PR 11603 reads as well which side of the one edge the other keeps to, about the
surface's own normal along it (`crates/geom-brep/src/curve_pair/on_face.rs`), and
all three rows pass with it too.
