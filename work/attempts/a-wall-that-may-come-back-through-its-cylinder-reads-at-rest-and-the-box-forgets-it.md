---
id: a-wall-that-may-come-back-through-its-cylinder-reads-at-rest-and-the-box-forgets-it
kind: issue
title: A wall that may come back through its cylinder reads as at rest, and the box forgets the undecided reading
status: open
opened: 2026-12-25
priority: P1
---

`wall_comes_back` (`crates/topo/src/census.rs:6048`) asks whether a wall that
leaves a curved face clear is through that face's cylinder again. Its yes is an
answer of its own: `wall_beside` says `Beside::Behind`, and the touch reads
`TouchSides::Crossing`. Anything else is `false`, an undecided `WallBack` or
`SpanGap` among it, and the record is spliced superseded: the touch then reads
`TouchSides::Rest`.

So a box whose reading straddles the turn may say at rest over a member that
says crossing, with nothing on the record to split it. This is kind (a) of
`a-one-sided-tests-other-road-may-answer-otherwise-and-the-box-forgets-the-reading`,
through no door. Its own doc says that a clear wall is one "not decided to meet
again on that cylinder", and names one in band as not told.

**By reading alone.** No box has been drawn, and no body is known to certify
wrongly.

Found by a read of 40 or so calls of `splice_superseded` and `supersede` in
`geom`, `geom-brep` and `topo` for an undecided end that gives an answer. The one
other found is `curve_pair::pose`'s `beside`, which is in
`a-second-one-sided-door-in-the-pair-poses-drops-the-reading-that-tells-one-line-from-two`.
The rest read as a prune, as the naming of a refusal already made, or as handing
the open reading on.

## Done

Boxes whose far meeting stands where `SpanGap` and `WallBack` turn are drawn
against their members (`geom_core::test_support::members`), and a reading that
parts them is on the record.
