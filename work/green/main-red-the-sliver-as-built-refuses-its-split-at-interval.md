---
id: main-red-the-sliver-as-built-refuses-its-split-at-interval
kind: issue
title: main red: the drum's one-vertex sliver refuses its split at Interval as built, on the ring path's turn
status: open
opened: 2026-12-25
priority: P1
cost: M
---



`topo`'s `splitting::lens_rest_rows::every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_holds_against_the_closed_form`
fails on main at `8cbdcbd95b`, on a clean worktree at the default ε, in 10 s:
`crates/topo/src/lens_fixture.rs:177`, "the sliver as built, at Interval:
splits: Join(Escalated ..)" at `topo::RingPathRead::Turn`, whose margin reads
`[0, 1.665]`.

The fixture allows that refusal only in the poses that turn the drum's axis
off `z`
(`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`).
As built it split.

**When it turned.** It passed at ε 1e-9 on PR 11180's branch merged with main
at `b04718b38`, and fails there with main at `8cbdcbd95b`, so the change is
among main's merges between the two. Not bisected. The compiler's move to
1.97.1 (PR 11223) is in that range.

**Done when** the row is green on main at each ε, or the change that turned it
is named and the fixture's exception says why the pose as built refuses too.

**A second row is red the same way.** `topo::all`'s
`a_sliver_whose_wall_closes_a_lens_at_one_vertex::at_interval::a_sliver_whose_wall_closes_a_lens_at_one_vertex_reads_it_in_every_pose`
fails in the same fixture at the same line, with the same margin, at ε 1e-9. It
is red with main's own `edge_join.rs` as well (PR 11488's lane, 2026-12-26).

Found by NEARPOINT's plane strip lane, PR 11180.
