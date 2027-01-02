---
id: an-offset-corner-of-a-round-edge-past-the-middle-of-a-round-wall-refuses
kind: issue
title: An offset corner where a circle or an ellipse edge meets a round wall refuses once it slides past the middle
status: dispatched
opened: 2026-12-28
priority: P1
cost: M
---

**What happens.** A moved corner is sought along its edge from its old place. Where a round groove or boss slides along the edge by more than
half its own width, the search lands on the other corner's place, and the corner's own is taken from the crossing table (`own_crossing`,
`crates/topo/src/offset_derive.rs`). The table solves a line against a wall in closed form. A circle or an ellipse against a cylinder or a torus
it finds by a search, and `own_crossing` places no corner by one: the offset refuses with `CornerVerdict::Unsupported`, "the corner's own
crossing of the moved surface is found by a search, which this door does not place a corner by".

**Measured (2026-12-28,** in the review of PR 11964**):** rods with a round groove or a boss across the rim, and rods cut aslant, whose edge is an
ellipse. Every pose drawn whose search landed on the other corner refused, 41 on a cylinder and 14 on a torus where the words were counted,
though most of the bodies cut afresh. On a straight edge the same slide builds.

One of each, at ε 1e-9, on a rod of radius 1 m, with main's reading and with the PR's alike; both cut afresh in their moved places:

- **A rim.** The rod is 1 m high. A round groove of radius 0.354 m is cut 9.0e-6 m deep into its end face over a point of the rim, its axis
  level and 0.90 rad from the rim's tangent. Shelled by 0.0111 m it refuses (`ShellError::Face` over `CornerSection`). So does a groove of
  0.394 m, 5.3e-6 m deep at 0.92 rad, where the rod's wall alone moves out by 0.0113 m.
- **An ellipse.** The rod is cut by a plane 0.455 rad off square. A round groove of radius 0.535 m is cut 2.6e-5 m deep over a point of the
  ellipse, at 0.85 rad from its tangent, and every face moves out by 0.0369 m.

**On a joint of two rods (2026-12-29,** in the review of PR 12060**).** Two rods are united, the joint is cut by one tilted flat, and the flat
is moved out. The flat's edges are ellipses on the rods. Over 90 joints, of the moves whose direct cut keeps the same vertices, edges and
faces, 60 are served and 47 refuse, each typed. Four of the 47 say that the crossing is found by a search, which is this row. The others are
not traced, and are listed here because they come from the same ellipses and not from the joint's loops: `MovedEdgeOffRegion` 34,
`MovedCornersPass` 5, `CornerSection` with `NoRoot` 3, `VertexDisagreement` 1. The family is `tilted 2` of
`crates/step-import/examples/probe12060.rs` at 99bde7e2e2f3. Flats parallel to both rods, whose edges are lines, are all served.

**What may cure it.** The table's searched place is a bracket that holds one crossing. The corner's Newton, started inside that bracket and
ended inside it, is at that crossing: the bracket names which, and the Newton places it.

**Done** when a rod with a round groove across its rim shells past the middle of the groove, with the volume of the same rod and tool cut
afresh, and over a box the place is each member's or stays open.
