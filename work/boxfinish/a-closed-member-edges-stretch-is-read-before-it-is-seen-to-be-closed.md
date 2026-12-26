---
id: a-closed-member-edges-stretch-is-read-before-it-is-seen-to-be-closed
kind: issue
title: The naming reads which way a closed edge's stretch runs and drops the answer, so a union beside a whole rim certifies over no box
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: E
pr: 11108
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

**Done.** `stretches_as` asks first whether the arc is on the carrier, then whether it is closed,
and reads the way of an open arc only. With it, on the tree of
`a-junction-with-a-torus-or-on-part-of-a-rim-is-read-off-the-surface`, the reading is open in none
of the six drives. No document certifies by it alone: the quarter bell then stops where the whole
bell does (`which-conic-is-read-across-the-other-parts-a-box-from-its-members`), and the quarter
ball at a `BellyGraze`.
