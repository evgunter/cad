---
id: an-offset-corner-of-a-round-edge-past-the-middle-of-a-round-wall-refuses
kind: issue
title: An offset corner where a circle or an ellipse edge meets a round wall refuses once it slides past the middle
status: open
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

**What may cure it.** The table's searched place is a bracket that holds one crossing. The corner's Newton, started inside that bracket and
ended inside it, is at that crossing: the bracket names which, and the Newton places it.

**Done** when a rod with a round groove across its rim shells past the middle of the groove, with the volume of the same rod and tool cut
afresh, and over a box the place is each member's or stays open.
