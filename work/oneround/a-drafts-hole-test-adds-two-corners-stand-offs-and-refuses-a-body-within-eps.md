---
id: a-drafts-hole-test-adds-two-corners-stand-offs-and-refuses-a-body-within-eps
kind: issue
title: A draft refuses a prism with a hole whose cap is stored more than half an ε off: the hole's place is read off a plane through a corner
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`point_in_loop` (`crates/topo/src/containment.rs`, `certify_plane`) asks that a
loop and the point asked about lie on one plane, and takes that plane through
the loop's first vertex. A body holds each corner on the face's plane to ε, so
two corners on opposite sides of it may stand up to 2ε apart, and the reading
is then in the band (`LoopRead::Plane`). The face is within what a body may be.

**Who meets it.** The draft door asks it of every changed face with a hole
(`draft.rs`, `rings_nest`), and refuses as `PassUnread`. Before PR 11883 the
draft put the corners back on the cap's plane first, which hid it; now a corner
keeps what it stood off a plane that holds. Other callers of `point_in_loop`
were not looked at.

**One body.** A unit box 0.5 high with a square hole through it, its top's plane
tilted about its middle so that it stands 0.9ε above one side's corners and
0.9ε below the other's, its four outer walls drafted 0.1 rad from the floor. It
is a body at rest. The draft reads 1.8ε and refuses, at each ε. It builds
without the hole, and with the hole at 0.4ε. Main at `63f2a17db78` builds each.

**How often.** 3,000 random drafts at each ε, on prisms stored up to 0.9ε off:

| ε | built on main, refused with PR 11883 | refused on main, built with it |
|---|---|---|
| 1e-9 | 34 | 237 |
| 1e-6 | 39 | 9 |
| least | 24 | 943 |

All 97 are of this class. The least stand-off among them is 0.53ε. It needs a
corner more than half an ε off, since two have to add to more than one.

**The cure, not tried:** read each point against the face's own plane, which
every corner is on to ε. `point_in_loop` takes the face's frame already and
uses its axis alone. `certify_plane` says that a wrong plane is a different
region, so a caller that passes a frame whose origin is not on its face has to
be ruled out first.

`work.py territory` names no owner for `containment.rs`, so the row is here.

Done when the body above drafts at each ε, and a point or a loop that is off the
face's plane past the band still refuses.
