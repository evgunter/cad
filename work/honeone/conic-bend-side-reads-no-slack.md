---
id: conic-bend-side-reads-no-slack
kind: issue
title: A conic tied with a plane descends by geom_brep::conic_bend_side on the band alone, so over a cone's slack it reads no side
status: closed
opened: 2026-11-02
closed: 2026-12-28
pr: 11980
priority: P3
cost: E
---


Left by `the-cone-takes-a-bounds-side-from-the-one-bound-side-reading` (review n4).

`bound_side::Tie::descend` decides a tie's parting on the caller's `link::metric::Reading`, but a conic tied with a plane face is descended by its certified lift (`geom_brep::conic_bend_side`), which decides inside geom-brep on the band alone and returns a verdict without its margin. Over a positive slack (a side handed to a cone, `link::Cone::given_reading`) `Tie::descend` therefore reads that arm no side at all (`Unresolved::Slack`), however far the lift clears the band: a conservatism that gives up decided sides at a cone site. Today the only cone-site reader is recl's held face (a plane), where a conic flank tied with it is that case; the suites meet none (the PR's decision diff). Lane 2 hands every sheet's side in through the same descent, so it will meet more.

Owed: `conic_bend_side` returns its lift's margin, or takes a slack, so the descent decides it over the slack as it does a parting (`Distance::departure`), or a statement that the case stays refused; a row of a conic flank tied with a held plane, its lift clearing band and slack, read `Leaves` over the slack.

Moved from ONEREAD to HONEONE on 2026-11-20, by `git mv`, when ONEREAD merged into HONEONE: ONEREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

## Closed

`geom_brep::conic_bend_over` takes the slack, and the descent decides the lift past it. Rows, both in `crates/topo/src/`:
`bound_side.rs`'s `an_arc_off_a_plane_reads_the_side_the_slack_leaves_it`, for a cone's plane whose apex stands off the point, and
`boolean/cone_fuzz.rs`'s `a_curved_bound_tied_with_a_sheet_reads_its_bend_against_the_exact_oracle`, through `given_side` for line
cones of half-planes and a held plane, where a bend that reads no side over the slack is an error now.
