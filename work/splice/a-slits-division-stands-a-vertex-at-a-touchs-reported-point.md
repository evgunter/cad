---
id: a-slits-division-stands-a-vertex-at-a-touchs-reported-point
kind: issue
title: A slit's division stands a vertex at a touch's reported point, and later corner readings take tangents there
status: open
opened: 2026-12-24
priority: P2
---

Found by OVOID's `ovoid/meeting-kind` lane (2026-12-24), in its audit of
the readers of `curve_pair::meet`. Read in the code, with no pose that
shows it.

`divide` (`crates/topo/src/boolean/slit.rs`) splits an edge and the edges
that it crosses at the points `crossing_named` reads from `meet`. It asks
for a recorded meeting, and not for its kind, so a touch divides the two
edges as a crossing does, at the one point the meeting reports. That point
is arbitrary within the touch's arc. The vertex it stands there is a corner
from then on. Every later corner reading (`corners_meet`, the splitting
orders) takes the four edges' tangents at it, which part by up to about
`√(2zκ)` where the point is off the extremum and by nothing where it is on
it. So the sectors about that vertex can depend on which point was
reported.

`curve_pair::MeetingKind` now says whether the meeting is a touch. The
question to settle is what the division does with one: refuse it by name,
or stand the vertex and carry the touch's order with it.

**Done when** a row divides at a touch with its reported point moved to
either end of the arc, and the divided body's corner readings do not move.
