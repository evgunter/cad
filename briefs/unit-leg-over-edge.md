# A leg read across an edge's plane reads the edge

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/leg-over-edge`, from `origin/main`. It is in the lane's name; push only there.

**The row** is `work/embed/a-region-reads-an-edges-plane-for-its-trim-though-the-edge-stands-off-its-torus.md` on main: the defect, the figures, and why it is not only the root's place. The probe that found it is on `embed/leg-over-edge-probe` (PR 9992's fix pass pushes it; if it is not there yet, start by reading).

**Read:** `crates/geom-brep/src/curve_pair/on_surface.rs` whole, `direction`, `meet`, `under` and `place` above all; `crates/topo/src/region.rs` (`landings`, `offer`, how a path is grazed or blocked, how crossings are counted and the nearest taken); the torus region and its legs; `StopError` and `placement_band` in `crates/topo/src/cell_region.rs`, for the band the door is handed; `[one-way.readings]` and `[topology.tiers]` in `docs/DESIGN.md`; and the closed row `work/germ/the-region-reads-a-spiric-edge-by-the-leg-across-its-plane-not-by-the-spiric-plane-arm.md` with PR 7301, where Ev ratified the direction table.

**What must be true after it.** A region never names a side wrongly because an edge stands off its carrier, by any amount tier 3 takes, at any band the door is handed. Where it cannot tell, the path is set aside, as every other reading in band is. An edge at rounding from its torus reads as it does today, at the same cost to within a few percent, and no path answered today for such an edge is refused.

**Design first**, sent as `LEG OVER EDGE DESIGN`, half a page: what you decide, about which points, on which margin in metres, and why it covers
- a root that is on the section and off the edge;
- no root, where the edge's foot on the torus does cross the leg (the leg near the section's extreme);
- two roots for one crossing, or the reverse;
- the edge's ends, where the span is read by its parameter;
- a circle whose plane is tangent to the torus (Villarceau), and a parallel leg against an ellipse.

Say also whether the pair could be read the other way round, the edge across the leg's plane, wherever that plane is the steeper, and why the table was fixed as it is. The table is ratified: if the right answer changes it, stop there and tell me, since that goes to Ev. Then go on to build without waiting, unless that is so; I answer if I object.

**Rows.** The measured table as a row, both faces of the arc and both signs of the move, inside and past the band, `f64` and `Interval`; a leg near the section's extreme with no root; a Villarceau circle; an ellipse; the same bodies not moved, every cell decided as on main. Slow ones by the bar. Mutants: the decision dropped; the root's place alone decided; the margin without the angle.

**Compare the door before and after** over a sample of stations on torus faces of bodies the doors build: no side changes, and say how many paths are now set aside.

**Checks** by the common rules: `geom-brep` and `topo` and `sweep` at the `ci` profile; the slow rows whose names hold `torus`, `spiric` or `donut` in `topo` and `sweep`; the endpoint census.

**Marker:** `LEG OVER EDGE READY <head>`, then the common report.
