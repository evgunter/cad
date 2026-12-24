---
id: a-caller-that-hands-the-turn-reader-a-doubled-loop-is-not-ruled-out
kind: issue
title: No proof that every caller of the loop turn reader hands it a loop that is run once
status: open
opened: 2026-12-24
priority: P3
cost: E
---

The area's proof in `crates/topo/src/loop_winding/turn.rs` takes the loop to wind round no point twice, and round none the other way. `loop_winding.rs` ("Why each loop bounds a region") says for each caller why that holds. Two of the reasons are not shown:

- **A ring run**, for the join's ring lane (`boolean::join::ring_run_turn`) and the fate cut. The reason given is that the run is a stretch of one loop of a face, and that its chord crosses none of the face's edges. Two rows in `boolean/join.rs` plant a run that goes twice round, a triangle and a circle. No public door is known that makes one, and none is shown not to.
- **Check 6**, which is asked of bodies that may break the premise. The page says so.

What the reader then says:

- *twice round one ring*: the area and what it is held against both double, so it reads as the ring run once does. Both planted rows read right;
- *several turns that cross each other*: each piece that the turns close in between them adds up to `π·ε²` that the area is not charged, so a thin one could be read with no point ε off every edge. The turn read is still the way that it winds;
- *round some point the other way*: the lobes' areas cancel. It is refused as crossing itself where the search finds a point in each, or one that the area denies. Else it reads the way of the larger lobe, by the area.

To close it: show that a run handed over winds round nothing twice, from what the reduction records of it, or have the two callers say so when it does.
