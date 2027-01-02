---
id: a-boxs-lever-off-a-cones-cover-parts-by-what-the-cover-decided-about-the-apex
kind: issue
title: A lever read off a cone face's cover parts a box from its members by what the cover decided about the apex
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found while curing PR 11871's first review finding, by reading; no document is known to
reach it.

`cone_hull_may_miss_apex` (`crates/topo/src/cover.rs`) decides, off the face's lift, whether a
cone face's cover may leave its apex out. A box that leaves the lift open keeps the apex, on no
escalation, and a member that decides it leaves the apex out, with the lift's verdicts on its
record (`cover.rs`, `constraint`). The two records differ with nothing open, so the leaf is
refused as `Parted` and no smaller box is tried for that reason.

**A wedge's reach no longer parts by it** (`WedgeReach::cover_read`): a definite sign is taken
there at the bound from below, which reads no cover. A reach's bound from above is read in
`geom-brep` alone, and there only a Zero is taken at it. **Five readers lever a sign of either side
at the cover itself**, and keep the verdicts, since without them a box could read a definite
sign at its longer arm where a member is in band at its own, on one record:

- `boolean/join.rs`, the held-off plane and cone: the arm from the cover's centre, and the
  cone reach's window (`face_cover`, two calls);
- `chord_join.rs`, the section table's plane and cone (two calls);
- `face_reach.rs`, the region that the carrier doors lever their tilts over;
- `faces_meet.rs`, the region that a face pair's touch is read over;
- `offset_axial.rs`, the frame's region from above.

**A cure** is `ReachBounds` there too: the sign at a bound from below, and the cover's only
over a Zero. Then the step that the reach has holds for each. Or the box says that the lift is
open, which splits the leaf where only the cover's length is at stake.

**Done when** each of the five reads alike in a box whose lift is open and at its members, or
leaves the box open, with a row for each over a cone face away from its apex.
