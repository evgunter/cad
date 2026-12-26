---
id: a-rest-goes-stale-when-the-side-that-ended-it-is-merged-away
kind: issue
title: An edge at rest up to a side goes stale when a union merges that side away
status: open
opened: 2026-12-25
priority: P3
cost: M
pr: 11174
---


A record of a line edge in a planar face is held by the parts that the
face's sides cut the edge into, and a part rests where the edge is on the
plane at both of its ends (`census.rs`, `on_plane` and
`run_in_plane_face`; PR 11174). A bar's ridge that is on a brick's top up
to the brick's side, and is decided off the plane beyond it, so rests on
that top. Unite a second brick, flush with the first, and the side is
gone: the part now ends where the edge is off the plane, the record is
stale, and the union refuses, `CarryRefused { Stale }` or
`ResultInvalid { StaleContactDeclaration }` by the order of the members.

**It takes a near miss**: a slope of a few ε over the length of the part.
In the fixture the ridge starts half an ε off the plane and 30 to 100ε
from the side: 16 unions of 80 at ε 1e-9. All 16 were refused before
PR 10816 as well. No volume was wrong. The probe is
`rv10_side_gone.rs` on `splice/review2-11174-extra-record-row`.

**A way in**: the carry consumes a record whose edge no longer rests by
the rule where the side that ended the rest was merged away. The at-rest
gate has to read the result the same way.

**Beside it**, with that rule and without: in 16 of the unions of this
fixture that build at 1e-9, where the ridge descends into the second
brick, the whole census of the finished body says
`BoundaryCrossesItselfUndecided { PieceInBand }`, at the ridge's start
half an ε over the top. The volume is right. The body is finished, and
its own census cannot decide it. Main before PR 10816 said the same on
the 4 of the 16 that it built.
