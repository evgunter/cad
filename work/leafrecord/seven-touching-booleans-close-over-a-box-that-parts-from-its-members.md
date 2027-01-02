---
id: seven-touching-booleans-close-over-a-box-that-parts-from-its-members
kind: issue
title: Seven touching Booleans close over a box whose record parts from its members', by five readings
status: open
opened: 2026-12-28
priority: P1
---

**A box closes with nothing open though some member of it leaves another record**, with the same body or the same refusal
each time. In six of the seven the members themselves part: the box records as its nominal does, and a member within it
decides one reading the other way. No word is left that a smaller box would help.

Found in the review of PR 11980 among 415 chosen poses at ε 1e-9: a rod whose rim touches a block's side at a shared
corner, one length of the rod boxed by ±1e-10 or ±2e-10 about a gap of 0 to 0.7 zeros. Measured at `59bcff3a390` against
the members at −1, 0, 1, 0.37 and −0.71 of the half-width, whole records. The review found them on main too. The scenes
are `boxed` in `probe/rv-11980/` on `boxfinish/an-on-carrier-gap-over-a-box`, by seed.

| seed | the gap, the half-width, what moves | the first difference, a member against the box |
|---|---|---|
| 38 | 0.7 zeros, 2e-10, the rod aslant in x and z | `geom_brep::PlacementRead::ChartPlacement` `Negative` against `Positive` |
| 43 | 0, 2e-10, the rod in y | the same |
| 63 | 0.7 zeros, 2e-10, aslant in x and z | `topo::GermJoinRead::FootAhead` `Positive` against `Negative` |
| 566 | 0, 2e-10, aslant in x and z | the same |
| 475 | −0.4 zeros, 2e-10, aslant in x and z | `geom_brep::EntersRead::Enters` `Negative` against `Zero`, and the box goes on to `SectorOrder2` |
| 548 | 0, 1e-10, the rod's radius | `geom::CarrierRead::PieceClearBy` `Positive`, twice, which the box does not ask, before `PairWalkRead::HeldEnd`; every member alike, refused `EdgeInFace` |
| 256 | 0.4 zeros, 2e-10, aslant in x and y | `geom_brep::EdgePairPose::FoundRun` `Zero` against `TouchZero` `Positive` |

- **256** is `a-pose-that-asks-whether-the-found-meetings-are-all-leaves-which-road-answered-on-the-record`'s (READ: its
  two roads by name).
- **548** may be `a-line-and-a-conic-can-leave-a-window-held-at-an-end-read-otherwise-over-a-box`'s, whose window is read
  by `HeldEnd` too. Not checked.
- **38, 43, 63, 566 and 475** have no row by these names. Whether the box's sign is wrong for the member, or the two read
  another quantity under one name, is not looked at.

**Closes when** each seed's box records as its members do or is left open, or has a row that names its cause.
