---
id: an-open-rim-reading-beside-a-decided-one-sends-an-edge-to-its-departure
kind: issue
title: Where one of an edge's two faces decides which side of a rim it leaves to and the other is open, a box answers neither and reads the departure
status: open
opened: 2026-12-25
priority: P2
cost: E
---


Two readers of PR 11116 ask both of an edge's faces one thing through `climb_agreeing`:

- `leaves_a_rim` (`crates/topo/src/boolean/sectors.rs`): which side of the partner's face a
  sector's bound leaves a junction's rim to;
- `off_the_rim` (`crates/topo/src/boolean/reduce.rs`): on which side of the partner's carrier an
  edge is that is clear of the rim between its ends.

**What happens now.** Since PR 11053 a rung open over a box is answered past only where every
member leaves it open. So where one face decides and the other is open, both answer `None`, the
open rung stays on the record, and the caller goes on: the first to the touch's second order or
the bound's departure, the second to the crossing reading.

**Why the open one cannot disagree, by reading.** Each rung stands on its own glue. The face's
carrier touches the partner's along the rim and is on one closed side of it everywhere else, and
that side was read before the ladder. The edge is on both faces, so on both carriers. A member
that decided the open rung for the other side would have one edge on both sides of one surface,
which is a broken invariant and no second answer. The one exception is an edge no longer than
about `√(4εR)`, `1/R` the two carriers' relative curvature across the rim: that one can lie within
`ε` of the partner all along, and either side is then true of it within `ε`. So the side is the
deciding face's at every member, and the open rung says nothing against it. `side_of_all`
(`crates/topo/src/boolean/mod.rs`) had this case, and PR 11240 gives its certificate as the reason.

**What that does not close.** Where neither face decides, the reader goes on to another reading,
which is
`work/attempts/two-ladders-in-a-row-certify-past-a-rung-that-the-box-and-its-witness-both-leave-open.md`.
A member may then answer by the rim where the box answers by the next reading. Where that one
decides a side past the band, the glue makes the two sides one. Where it holds in band
(`InBandDeparture::Holds`) or abstains, nothing here says that they agree.

**Seen:** no pose with one decided and one open. The poses of PR 11116 and 11225 were not counted
for it, and no row reads either ladder over a box.

**Closes when** both readers answer by the face that decides, with the glue given as the reason
and a row over a box for each, or it is shown that no edge comes there with one of the two open.
