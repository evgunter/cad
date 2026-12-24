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

**Measured** on `651d908630`, 1 m chord, 1 m tall, as built. In the seven
turned poses tried, 0.2 µm did not finish (tier 3 refuses an edge's
certificate), so nothing was asked there.

| body | sagitta | rests not asked | asked |
|---|---|---|---|
| two arcs | 0.2 µm | `Embedded` | `BandGap`, the rest in [9.28e-9, 1.095e-8] m |
| arc and chord | 0.2 µm | `Embedded` | `BandGap`, the rest in [9.77e-9, 1.099e-8] m |
| either, in all eight poses | 0.5 µm | `Embedded` | `Embedded` |

**Where the rest stops.** At its own start. The high end is where its head
left off, about 10.95 ε, and the low end never clears 10 ε: the walls part at
about 1.6 µrad, so the edge gains the ε between the two over 0.6 mm, and the
pieces beside the head are read with more slack than that when the cuts stall
(`STALL_CUTS`).
