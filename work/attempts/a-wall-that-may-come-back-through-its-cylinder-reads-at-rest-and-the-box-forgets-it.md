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

**Drawn, 2026-12-25**, through the whole gate at `Sym<Interval>`: a block with a
unit bore, and a square plug whose side runs past the bore at its far end by a
length that the box moves. At `f64` the gate finishes it up to 42 ε past and
refuses from 44 ε. Of 81 boxes that finished with nothing open, 43 held a member
that refuses. In the seven compared, the gate's record at the box's middle was not
the box's, for readings that have nothing to do with the wall, so none of them
would have certified as a leaf. No document is known to.

Found by a read of 40 or so calls of `splice_superseded` and `supersede` in
`geom`, `geom-brep` and `topo` for an undecided end that gives an answer. The one
other found is `curve_pair::pose`'s `beside`, which is in
`a-second-one-sided-door-in-the-pair-poses-drops-the-reading-that-tells-one-line-from-two`.
The rest read as a prune, as the naming of a refusal already made, or as handing
the open reading on.

## Cured (`attempts/a-wall-that-may-come-back`)

The search keeps the first reading that parts the box's members: one left undecided
over a box that reaches past the band, or whose bound a smaller box may loosen.
Where the wall is not shown through, that one stays on the record, so the leaf
splits. A box wholly in the band has no member that shows it through, and leaves
nothing. A point scalar never does
(`a_box_whose_wall_may_come_back_leaves_it_undecided`).

**What it still leaves needlessly**: a box whose readings straddle the band on the
far side, where the wall ends short of the point by about K·ε. One split settles it.
