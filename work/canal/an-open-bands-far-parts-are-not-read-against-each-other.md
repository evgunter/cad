---
id: an-open-bands-far-parts-are-not-read-against-each-other
kind: issue
title: Whether an open edge's band runs into a far part of itself is not read
status: open
opened: 2026-12-29
priority: P1
cost: S
parent: a-fillet-along-two-crossing-cylinders-refuses
---

`growth/apart.rs` (`crates/geom-brep`) shows of a closed edge's band that no
two stations far apart along it have their arcs meet. An open edge's growth
is handed on without it (`Run::grown_ball`). Nothing wrong is built from one
today: `grown_reach` (`crates/sweep/src/blend/reach/grown.rs`) refuses an
open run at its ends.

The argument there is of two balls that touch. An open band has two more
places where it may begin to meet itself: the arc at its start and the one at
its end, whose points may be met by any part of the band and need not be met
square.

## Done when

The end arcs are read against the band's other stations at every size, or
shown not to be met, and a growth over an open edge carries the same promise
as one over a closed edge.
