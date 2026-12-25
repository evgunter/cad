---
id: one-steep-surface-on-two-knots-within-the-band-is-given-no-class
kind: issue
title: Two walls of one surface, each with a knot of its own within ε of the other's up a climb tens of ε long, are given no class
status: closed
opened: 2026-12-23
closed: 2026-12-25
branch: boxfinish/an-arc-rim-is-read-on-its-edge
pr: 10925
priority: P3
cost: M
---

Two walls' breakpoints within ε of each other along the edge are read as one (`cuts_along`, `crates/geom-brep/src/contact.rs`), each wall up to its own. So up to that cut one wall is read behind the other by as much as the breakpoints are apart. Where the two walls really turn there, that is right: they turn together. Where a knot is only a refinement, and the surface goes on through it, it reads a lean that no point of the edge has.

**When it matters.** The lean is the offset times how fast the walls twist along the edge. At 45° a metre it is nothing. At 45° over 60 ε, with the knots half an ε apart, it is about 0.4°, past the band at any ordinary reach. The stretch is then no touch, and the edge gets no class. It refuses, and never passes a crease as smooth.

**Who meets it.** Nothing known: a wall that turns 45° in 60 nm, split at knots that differ by less than 1 nm. The row is `a_twisted_surface_cut_along_the_edge_touches_itself_on_knots_of_its_own`.

**A cure.** Read such a cut the open way too (`pairings`), and take the class either reading gives over the whole edge. It costs a second reading of every such cut.

**Built** (2026-12-25). Not that cure: a cut moves no wall any more. A stretch stops at the cut's first breakpoint and starts at its last, each wall at its own place there (`stretches`), so neither is read behind the other, and the surface reads its touch. Two walls that do turn from their knots on, tens of ε long and half an ε apart, are read where they are, and not as if they turned together. A run of several knots all within ε is read both ways, each wall where it lies and the walls' spans laid on each other, and stands where either reads as the edge on both sides of it does (`settle_open`).
