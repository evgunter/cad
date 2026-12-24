---
id: a-region-reads-an-edges-plane-for-its-trim-though-the-edge-stands-off-its-torus
kind: issue
title: A torus region reads the edge's plane for its trim, so a point is placed on the wrong side of an edge that stands off the torus where that plane grazes it
status: closed
opened: 2026-12-23
closed: 2026-12-23
pr: 10052
priority: P1
cost: M
branch: embed/leg-over-edge
---

Found by PR 9992's fix pass, while settling which curve each point-in-face door reads as the trim.

**What happens.** A region decides a station's side by the crossings of a leg, a curve on the face's carrier, with the face's edges. For most pairs the edge is read across the leg's plane, so a crossing is a point of the edge. For a leg against a spiric edge, and a torus's parallel against a circle or an ellipse, the leg is read across the EDGE's plane (`Read::LegOverEdge`, `crates/geom-brep/src/curve_pair/on_surface.rs`, `direction`). Its root is a point of the torus and of that plane. `OnSurface::place` calls it "a point of the edge's curve" and reads its parameter alone: nothing asks how far it stands from the edge.

An edge `m` off the torus is then read as a section about `m / sin θ` from it, `θ` the angle between the plane and the torus.

**Measured** (ε 1e-9, `f64`): a patch of the torus (3, 1) bounded by a spiric arc about the inner equator, two parallels and a meridian, the face's tube radius moved by ±0.9ε under its edges. Cells 2e-4 ε across beside the arc's middle:

| the plane's offset from the axis | wrong side at | right at |
|---|---|---|
| 1.0 | none seen | 1.7ε to 60ε |
| 1.9 | 2.2ε | |
| 1.98 | 6.1ε | 8ε |
| 1.995 | 11.9ε, past the band | |

With the face not moved, every cell is right at every offset. The table is PR 9992's branch. Main gives this body no wrong cell: its parallels and its meridian hold no certificate, so their stops read the band, and that puts the whole face there. By reading, not run, main does place cells wrongly on a face whose edges all hold certificates, since PR 9890.

**Why P1 and not P0.** Tier 3 takes an edge up to ε off its face, so such a body is legal. No door is known to build one: a section is at rounding, and rounding over `sin θ` is still far within ε. An imported or measured edge would do it.

**What a mend has to hold for.** It is not only the root's place. Where the leg runs near the section's own extreme, the section may miss a leg that the edge's foot on the torus crosses, or meet one that it does not. Then there is no root to check, and the walk counts a crossing too few or too many. A Villarceau circle's plane is tangent to the torus at two points, so it is the same case with no steep pose.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before any draw): a silent wrong side in a door every placement on a torus asks, on a short argument.

The code is CPAIR's and `topo`'s region door. EMBED carries it, because its own placement at the trim's error is what reads it closest (EMBED orchestrator, 2026-12-23).
