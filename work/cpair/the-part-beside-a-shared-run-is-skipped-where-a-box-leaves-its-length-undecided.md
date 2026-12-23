---
id: the-part-beside-a-shared-run-is-skipped-where-a-box-leaves-its-length-undecided
kind: issue
title: walk.rs longer reads an undecided length as short, so over a box a part beside a shared run is skipped with its meetings
status: open
opened: 2026-12-23
priority: P1
cost: E
---

Found by the class sweep of
`two-circles-boxed-from-a-tangent-to-a-crossing-read-one-meeting-with-the-ring-undecided`.
**Read, not driven.**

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

## Owed

First drive it: a box over which the part's length crosses the band, and
what `meet` answers there. Then an undecided length is read as a part, or
refuses.

**Closes when** a box holding a member with a second meeting beside the
run does not answer `Ok` without it.
