---
id: a-closed-member-edges-stretch-is-read-before-it-is-seen-to-be-closed
kind: issue
title: The naming reads which way a closed edge's stretch runs and drops the answer, so a union beside a whole rim certifies over no box
status: open
opened: 2026-12-25
priority: P1
cost: E
---

**Measured** with a rod of radius 1 and a quarter turn of a bell, or of a ball, on its cap,
joined as a document, the rod's length 2 free within a half-width of 1e-6, 1e-4 and 1e-3, at
ε 1e-9. One reading of the naming is open at each: `NameRead::OnMemberEdge`, once, with the
enclosure `[-π, π]`. A leaf that leaves it open is not certified, however narrow it is.

**Who asks**, by trace: `Track::span_of`, under `stretches_as` and `cover_as`, for
`joined_along` (`crates/editor-core/src/names/emit_topo.rs`).

**Why it is open, by reading.** `span_of` reads which way an arc runs from the offsets of its
start, its middle and its end. A closed edge starts and ends at one point, so its length read
that way is 0 or a whole turn, over a box the hull of the two, and less the middle's half turn
that is `[-π, π]`. `Track::stretches_as` then drops the answer: a closed arc holds the whole
period, whichever way it runs. `Track::runs_beside_as` asks whether the arc is closed first.

**To do**: ask that first in `stretches_as` too, keeping the question whether the edge lies on
the carrier.

**Closes when** a quarter bell on a rod certifies a leaf of positive width as a document. The
quarter ball needs
`a-quarter-ball-on-a-rod-leaves-one-belly-open-where-its-faces-are-settled` as well.
