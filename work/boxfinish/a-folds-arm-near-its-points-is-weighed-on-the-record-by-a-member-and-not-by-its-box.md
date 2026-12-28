---
id: a-folds-arm-near-its-points-is-weighed-on-the-record-by-a-member-and-not-by-its-box
kind: issue
title: A fillet no shorter in radius than its walls' reach does not certify at a millimetre, since a wedge keeps on its record what bounded its reach
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
refs: [a-touch-decided-by-its-identity-leaves-another-record-than-one-decided-by-its-bound, an-eight-fillet-blocks-validate-costs-a-quarter-more-for-cover-reads-its-wedges-never-ask, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node]
---

**Measured by the review of PR 11730**, on main and on its head. A 45° turn
filleted at 0.5 m ± h, extruded 0.2 m, its flat side short enough that the walls'
points reach `k` radii from the seam's middle (`near<k>` in `probe/11730/r11730_docs.rs`,
branch `review/a-touch-is-one-question`); ε 1e-9, one leaf. The box builds with
nothing open and the drive refuses the leaf as `Parted`, without splitting it.

| k | alike to | parts from | what parts |
|---|---|---|---|
| 1.1 | ± 1e-3 | | |
| 1.0 | not at ± 1e-9 | ± 1e-9 | `ReachRead::FoldBinds`: Zero at the nominal, open over the box |
| 0.9 | ± 1e-5 | ± 1e-3 | `CoverRead::HoldsPoint`: Zero at the nominal, open at 4 of a wedge's 8 over the box |
| 0.5 | ± 1e-6 | ± 1e-3 | the same |

So it is any fillet no shorter in radius than its walls' reach, and two causes:

1. **The weighing of the arm.** `ReachBounds::above` (`crates/geom-brep/src/reach.rs`)
   decides `FoldBinds`, whether a fold's curvature arm is short of the points' reach,
   to know if it can do without a cover.
2. **Whether the cover holds the points.** Where the arm does not bind, the cover is
   read, and `topo/src/cover.rs` `holds_points` decides `HoldsPoint` for each.

Each puts its verdict on the record and drops its escalation. So a member records
what its box leaves open in silence. Both are among the sites of the P1 row
`a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node`,
which has no document for them.

A touch of a contact is one question and leaves both off its record (`contact.rs`
`touch`). The other readings levered at a folded reach do not: a wedge's `sin θ` and
a tangent joint's second order (`dihedral.rs`).

**What does not cure it as it stands.** Without the weighing, every Zero reads a
cover. Of an eight-fillet block's 392 wedge Zeros, 196 have an arm that binds and
read none today. Reading at the arm first and at the cover only past it is cheap,
but then a box reads a cover where its member does not, and `HoldsPoint` parts them.
A wedge's reading asked as one question, as the touch's is, leaves both off.

**Done when** the document certifies whole at ± 1e-3 for `k` = 0.5, 0.9 and 1.0, with
a row.
