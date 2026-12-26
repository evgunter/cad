---
id: a-wall-that-may-come-back-through-its-cylinder-reads-at-rest-and-the-box-forgets-it
kind: issue
title: A wall that may come back through its cylinder reads as at rest, and the box forgets the undecided reading
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-26
---

`census::wall_comes_back` (`crates/topo/src/census.rs`) asks whether a wall that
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

**Drawn, 2026-12-25**, through the whole gate at `Sym<Interval>`: a block with a
unit bore, and a square plug whose side runs past the bore at its far end by a
length that the box moves. At `f64` the gate finishes it up to 42 ε past and
refuses from 44 ε. Of 81 boxes that finished with nothing open, 43 held a member
that refuses. In the seven compared, the gate's record at the box's middle was not
the box's, for readings that have nothing to do with the wall, so none of those
seven would have certified as a leaf. No document is known to.

**It does certify wrongly** (review of PR 11310). A bore in two halves, the far
one's sag 21 ε more, and a plug whose side is a chord of half width `v`: the box
`v` in [0.04761, 0.04763] finishes with nothing open, its 2,841 verdicts all those
of its middle at `f64`, and members from 0.0476 to 0.047615 refuse.

Found by a read of 40 or so calls of `splice_superseded` and `supersede` in
`geom`, `geom-brep` and `topo` for an undecided end that gives an answer. The one
other found is `curve_pair::pose`'s `beside`, which is in
`a-second-one-sided-door-in-the-pair-poses-drops-the-reading-that-tells-one-line-from-two`.
The rest read as a prune, as the naming of a refusal already made, or as handing
the open reading on.

## Cured

What the search goes without is gathered as it goes (`k_stats::Wanting`), and
where the wall is not shown through and a smaller box may settle some of it, one
reading stays on the record, so the leaf splits. A number leaves nothing.

- **A zero lets the search go on as a sign does**: the second meeting on the other
  cylinder is one. So a reading from the zero into the band's gap parts a box's
  members, though none of it is past the band.
- **Of a run's place against the face's boundary it does not**: on the boundary
  and in band of it are both not inside. That one reading is passed over there.
- **A run left unread beside one that answers** is handed on
  (`line_runs_through_faces`), since another run may be the one that the walls
  share.

Each has a row beside
`a_box_whose_wall_may_come_back_leaves_it_undecided`.
