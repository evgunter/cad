---
id: check-4-reads-an-edges-wedge-at-stations-where-the-embedding-question-reads-the-same-margin-over-the-whole-edge
kind: issue
title: Check 4 reads an edge's wedge at stations, and the embedding question reads the same margin over the whole edge from a second call site: the two are one lever source and one number, not yet one reading
status: open
opened: 2026-11-22
priority: P2
cost: H
---



## Finding

From EMBED's lane `embed/remeter` (2026-11-22), filed on this slate
because the ground is check 4 (`crates/topo/src/validate.rs`,
`crates/topo/src/edge_wedge.rs`, `geom_brep::edge_wedge_over_as`).

`docs/DESIGN.md` `[topology.tiers]` says the embedding question
"reads tier 3's facts from its verdict, never re-deciding one over a
cell", and of its local reading: "That reading is the edge's wedge as
tier 3 reads it, one reading for both". **The engine does re-decide
the wedge, in every cell pair near the edge.** It did before
`embed/remeter` too, at a cell's own span; after it the two are one
lever source and, at first order, one number, read from two call
sites:

- **Check 4** reads `sin θ · arm` at the interior stations of the
  edge's certification schedule (`geom_brep::interior_stations`), the
  arm `folded_lever_arm`'s.
- **The embedding question** (`crates/topo/src/injective.rs`,
  `sign_on`) reads, in every cell pair near the edge, the sine at which
  a face leaves a separator, levered at the edge's reach
  (`wedge_reach::reach_over`). With the other face's carrier as the
  separator and the cell's zero side on the edge, that sine is check
  4's own `|n₁ × n₂| / (|n₁||n₂|)`, as an enclosure over the cell's
  stretch of the edge. The cells cover the whole edge.

They can disagree one way: check 4 definite at its stations, the
embedding question in band over a cell. That is a wedge that pinches
between stations, or an enclosure too wide to tell, and the question
refuses. So a body can pass tier 3 and then refuse to finish on the
margin tier 3 was asked for.

They also differ in the arm. They no longer differ in class: since PR
7666 (2 Dec 2026) the question reads the edge's class from tier 3's
verdict and decides none, so it cannot sign a crease where check 4
reads the smooth class. What is left is the margin within a class both
hold: check 4 levers the sine at the lesser of the reach and the faces'
curvature arms, the question at how far the narrower face runs
(EMBED's closed row
`work/embed/the-departure-is-levered-at-the-reach-alone-where-check-4-folds-the-faces-curvature-arms.md`
has the trace).

## What is needed

One reading. The state in which "decided twice" cannot be written is
check 4's first-order class folded from enclosures over pieces of the
edge, at a scalar that encloses, in place of its stations: the reading
the embedding question's carrier arm already takes per cell. What that
takes:
- a whole-edge fold beside `geom_brep::edge_wedge_over_as`'s station
  fold, over pieces of the edge's span, its escalation naming the piece;
- at `f64` a body is not an enclosure, and the embedding question lifts
  it; check 4 would read the lifted surfaces, or take the fact from the
  question, which today is asked after tier 3 passes;
- the arm's fold over a piece that ends at an apex, which reaches 0
  there (the EMBED row above).

`embed/remeter` changed nothing in `validate.rs` or in check 4.

## Beside a spline face, 2026-12-15

From EMBEDSMOOTH's `a-spline-faces-smooth-edge-walk-carries-no-drift-bound`
(branch `embedsmooth/drift-bound`). Beside a spline face check 4 no
longer reads its stations alone: the fold carries what they agree on
across each span between them by how far the faces' normals turn
(`WedgeWalk::covers`, `"wedge_chart_span"`), the dihedral's sine for a
crease, so a crease beside a spline face that pinches between stations
past the bound's room escalates at `WedgeRung::Span` and is left
unmarked. A seam or a wedge end beside a spline face is not carried at
all and is left unmarked
(`a-tangency-beside-a-spline-face-is-not-carried-across-its-spans`). That is a span bound on the class, not the enclosure fold
this row asks for: the margin it decides is the station's less the
span's turn, levered at the stations' arm, and an edge between two
analytic faces still reads its stations alone
(`embedsmooth/an-analytic-pairs-stations-stand-for-the-whole-edge-with-no-span-argument`).

