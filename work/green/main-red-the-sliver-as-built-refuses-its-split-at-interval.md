---
id: main-red-the-sliver-as-built-refuses-its-split-at-interval
kind: issue
title: main red: the drum's one-vertex sliver refuses its split at Interval as built, on the ring path's turn
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-26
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

## Closed (2026-12-26): re-blessed, the refusal is PR 11053's

Red on main `e5036646f6d` at every ε (default, 1e-6, least) with this
message (GREEN, lane A, round 10, locally). Not the compiler move: PR 11223
(`787ed6be337`) and its first parent both pass. Bisected on main's first
parents from there: green at `8aaacf15fff` (#11232), red at `1014c13b199`
(#11239). Between them, ATTEMPTS' PR 11053 (`d02f0ce8fd5`, "an agreeing
ladder answers past a rung only where every member leaves it undecided")
does not compile alone, #11237 is a log, and #11239 is PR 11053's one-line
compile fix. So PR 11053 turned it.

That is its rule as written: over a box, a rung kept in band is passed only
where every reading it left is a terminal sliver. The ring path's turn here
is kept in band (`[0, 1.665]`) with `terminal_sliver: false`, so the ladder
is undecided and the split refuses, as it already did in the two poses that
turn the drum's axis. GREEN's round 10 PR re-blesses: `lens_fixture::sliver`
takes that refusal at `Interval` in every pose, and
`every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_holds_against_the_closed_form`
reads its four `f64` poses and checks that neither unturned pose splits at
`Interval`. At least ε the mirrored pose at `Interval` refuses another way
(a minted edge's description uncertified, `CertifyRead::OnSurface1`); this
row never read turned poses at `Interval`, and still does not. Not from
nearpoint.
