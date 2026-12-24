---
id: the-contact-reader-decides-a-crossing-at-the-folded-arm-where-the-stations-read-the-parting
kind: issue
title: Between its stations an edge's crossing is decided at the farther face's folded arm, where the stations read the faces' parting over the narrower run
status: open
opened: 2026-12-23
priority: P2
cost: H
---

## Finding

At its stations an edge's class is the faces' greatest parting,
max over 0 ≤ s ≤ R of (sin θ·s − ½|κ_rel|·s²), R the shorter of the
two faces' runs from it (`crates/geom-brep/src/face_parting.rs`, `crates/topo/README.md`
tier 3). Between the stations the contact reader
(`crates/geom-brep/src/contact.rs`) carries the class over the edge, and
its two answers are levered otherwise:

- a **touch** at the shorter face's run (`ContactArms::touching`,
  `ReachBounds::shorter_run`), which is the parting's first order from above;
- a **crossing** at the farther face's reach folded with the faces'
  curvature arms (`ContactArms::crossing`).

So a crossing it proves says that the angle keeps one sign off zero
between the stations, and not that the faces part past the band there. A
crease whose parting dips into the band between two stations and is past
it at both reads as a crease. No body is known to do it: along a line or
a conic the angle, the bend and the run change slowly beside the
schedule's step.

The other way round is refused, not missed: where every station's parting
is within the band and the reader proves a crossing, the edge is a sliver
(`edge_wedge.rs`'s `sliver_of`).

**There the crossing's arm is the longer, and the refusal is not the
wedge's own** (LEVER, read from the code, on `lever/line-hinge-wip`; no
row). A wall `0.05` wide on a cylinder of radius 20, its joint turned `19ε`
off tangent, revolved a full turn, at ε `1e-9`: the faces part by about
`0.95ε` over the `0.05`. The touch just misses its proof over the shorter
run, the reader asserts a crossing at the longer arm, and the sweep refuses
`SmoothJoinRefuted`, "the contact crosses", where `SliverJoin` is what the
stations read.

## What it needs

The parting from below over a piece: the relative curvature from above
over the piece (a principal-curvature bound is far looser than the
station's, and turns creases beside a doubly curved face undecided), and
the run straight across the edge from below over it (`crates/topo/src/section_run.rs`
reads it at a station; it falls to nothing at a corner, where the run from
the edge's carrier serves instead). Then the crossing is the parting's too
and the stations add nothing.

Its neighbour
`check-4-reads-an-edges-wedge-at-stations-where-the-embedding-question-reads-the-same-margin-over-the-whole-edge`
asks the same of check 4 and the embedding question.
