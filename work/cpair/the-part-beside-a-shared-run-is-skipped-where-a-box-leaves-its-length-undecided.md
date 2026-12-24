---
id: the-part-beside-a-shared-run-is-skipped-where-a-box-leaves-its-length-undecided
kind: issue
title: walk.rs longer reads an undecided length as short, so over a box a part beside a shared run is skipped with its meetings
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
branch: boxfinish/a-part-of-undecided-length-is-a-part
---

Found by the class sweep of
`two-circles-boxed-from-a-tangent-to-a-crossing-read-one-meeting-with-the-ring-undecided`.
**Driven** (below).

## What is wrong

`crates/geom-brep/src/curve_pair/walk.rs` `beside_the_run` walks what is
left of a span past a run that it shares with another. It skips a part
whose cut lies at the span's own end, unless `longer` answers true. Its
doc says that the part "may be longer than the band", but it returns
`surely(.., Positive)`, which is true only where that is *decided*. Over a
box a length that straddles the band answers false. The part is then
skipped as no part, and a crossing where it comes back to its cut
(`returns`) goes unread at the members where the part is there.

It needs a part that closes on itself, since the place must read the cut
at the kept end: two copies of one spline that share a run up to a point
the curve comes back to.

## Driven, and closed

The cubic `(t² - r², t³ - r²t)` crosses itself at `t = ±r`, so its loop grows
with `r` while the two parameters' chord stays identically zero. One span from
`-r`, its copy from `r`, `r` boxed over `[1e-10, 0.1]` (`Sym<Interval>`): `meet`
answered `Ok` with nothing beside the run, and `f64` reads a crossing there at
`r = 0.1`. The answer left one `curve_pair_walk_part` escalation on the log, so
no leaf certified on it (`drive.rs` counts a node with one undecided, though it
succeeded). It reached whoever reads `meet` over a box directly.

At `Interval` alone the skip was sound to about `12 ε`. That is argued, and
searched by the review of PR 10117 with no counterexample, and no row holds it:
with the start and the cut enclosed apart, a chord in the zero over the whole
box keeps the whole part that near its cut.

The length read was the arc at the *span's* greatest speed, which says nothing
of whether the part goes anywhere. At `f64` a short part of a slow start was
then walked, and its kept end read as a crossing: 14 of 480 pairs of near ends,
all among the 285 whose ends lie within the zero.

`walk.rs` `leaves` now asks whether the part leaves its cut, by its middle and
else its pieces, and a part that may at some members only is refused. Rows:
`a_loop_beside_a_run_that_a_box_grows_from_nothing_refuses`,
`a_loop_near_the_bands_edge_is_no_part_a_part_or_refused`,
`a_loop_short_of_the_bands_edge_is_the_runs_end`,
`a_loop_near_a_narrow_bands_edge_is_no_contradiction`,
`a_part_whose_middle_lies_at_its_cut_is_a_part`,
`a_refused_part_keeps_the_other_parts_crossing`,
`a_short_slow_part_beside_a_run_is_no_crossing`.
