---
id: an-in-band-piece-of-an-edge-only-a-crossing-names-is-passed-over-by-the-parting
kind: issue
title: Where only a crossing names an edge and a face, a piece of the edge that reads in band is passed over and the edge ships whole
status: open
opened: 2026-12-26
priority: P3
cost: E
---


Found in PR 11386's fix pass (`parting/rim-on-a-seam`), by reading.

## What

`holding` in `crates/topo/src/boolean/slit.rs` asks whether a face holds a
piece of an edge. Where only a crossing names the two (no edge-on-face
record, and not both ends on the face), its closure `unplaced` answers "not
in the face" for three readings that decide nothing:

- whether the edge's carrier lies on the face's surface, in band;
- whether the face holds a piece's midpoint, in band;
- a midpoint that the containment door does not place.

The edge then ships whole, with nothing said, though both its faces go into
the face's material. The reason given there is that nothing else says that
the edge lies in the face. PR 11386 took a crossing that is not read, in band
or for a gap of the reader's, out of this rule: it refuses now.

## Measured

No row of the fast set of `topo` and `sweep` (default ε, 2026-12-26) reaches
the arm. So no wrong body is known, and no row would say what a change to it
costs. The slow set was not asked.

## Done when

A pose that reaches the arm says which it is: a sound body that a refusal
would lose, and the rule is pinned by it; or an edge that should have been
parted, and the arm refuses.
