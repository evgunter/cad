---
id: a-lens-prism-under-a-micron-thick-refuses-in-some-poses-with-its-rests-asked
kind: issue
title: A lens prism less than a micron thick refuses at the band in some poses once its edges' rests are asked
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by the review of PR 10220, on the wiring of an edge's rest
(`ask`, `crates/topo/src/clearance/part_distance.rs`).

**The body.** A prism over two arcs on one chord of 1 m, or an arc and its
chord, whose sagitta is 0.2 to 0.6 µm, at ε 1e-9.

**What is read.** With the rests asked, one of its edges refuses `BandGap`
against the arc wall it runs beside, in some poses; with none asked every one
is embedded, and on main the two-arc ones were too. The arcs part from each other
so slowly that much of an edge stands within a few bands of the other wall.
The cut across the longer side in space, which mended the small turned parts,
does not mend it.

**What is not known.** Which pair of a piece and a cell holds the low end, and
whether the cuts stall (`STALL_CUTS`) on a length over gap that more cuts
would part.
